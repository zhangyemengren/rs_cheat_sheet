//! The installed stable standard library, plus a native index of runnable examples.
use crate::{
    components::{action, api_reference, empty_search, navigation_row, rustdoc, search},
    data::{
        examples::Example,
        std_api::{APIS, Api},
    },
};
use nsh_base::theme;
use nsh_core::prelude::*;
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy)]
pub struct Reader {
    // Keep the last rustdoc path and the quick reference selection across tab changes.
    location: Stored<Arc<Mutex<String>>>,
    quick: Signal<bool>,
    selected: Signal<usize>,
    query: Signal<String>,
    matches: Memo<Vec<usize>>,
    current: Memo<Option<usize>>,
}

fn matching(query: &str) -> Vec<usize> {
    let term = query.trim().to_ascii_lowercase();
    APIS.iter()
        .enumerate()
        .filter_map(|(i, a)| {
            let found = term.is_empty()
                || [a.path, a.keywords, a.group, a.signature, a.summary, a.code]
                    .iter()
                    .any(|s| s.to_ascii_lowercase().contains(&term));
            found.then_some(i)
        })
        .collect()
}

fn short_name(api: &Api) -> &'static str {
    let mut parts = api.path.rmatch_indices("::");
    parts
        .nth(1)
        .map_or(api.path, |(pos, _)| &api.path[pos + 2..])
}

impl Reader {
    pub fn new() -> Self {
        let selected = signal(0);
        let query = signal(String::new());
        let matches = computed(move || matching(&query.get()));
        let current = computed(move || {
            let selected = selected.get();
            matches.with(|items| {
                if items.contains(&selected) {
                    Some(selected)
                } else {
                    items.first().copied()
                }
            })
        });
        Self {
            location: stored(Arc::new(Mutex::new("std/index.html".into()))),
            quick: signal(false),
            selected,
            query,
            matches,
            current,
        }
    }

    fn open(self, relative: String) {
        // Replace the address as well, so a late request from the previous frame
        // cannot move the new page back.
        self.location.replace(Arc::new(Mutex::new(relative)));
        self.quick.update(|quick| *quick = false);
    }

    fn search_rustdoc(self) {
        let query = self.query.get_untracked();
        let encoded =
            percent_encoding::utf8_percent_encode(query.trim(), percent_encoding::NON_ALPHANUMERIC);
        self.open(format!("std/index.html?search={encoded}"));
    }
}

fn contents(reader: Reader) -> View {
    let rows = dynamic(move || {
        let mut rows = view().px_3().pb_5();
        let mut previous = None;
        for index in reader.matches.get() {
            let api = &APIS[index];
            if previous != Some(api.group) {
                rows = rows.child(
                    view().h_10().justify_end().pl_3().pb(px(6.)).child(
                        text(api.group)
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme().muted_foreground),
                    ),
                );
                previous = Some(api.group);
            }
            rows = rows.child(
                navigation_row(
                    short_name(api),
                    None,
                    theme().background,
                    move || reader.current.get() == Some(index),
                    move || reader.selected.set(index),
                )
                .test_id(&format!("api-{}", api.path))
                .h_9(),
            );
        }
        rows
    });
    view()
        .w(px(260.))
        .flex_shrink_0()
        .bg(theme().background)
        .border_r_1()
        .border_color(theme().border)
        .child(
            view()
                .px_4()
                .pt_5()
                .pb_1()
                .gap_3()
                .child(action("返回标准库文档", "left", move || {
                    reader.quick.set(false)
                }))
                .child(search(reader.query, "搜索 API、签名或中文说明"))
                .child(when(
                    move || reader.query.with(|s| !s.trim().is_empty()),
                    move || {
                        action("在全部文档中搜索", "search", move || {
                            reader.search_rustdoc()
                        })
                    },
                )),
        )
        .child(scroll().flex_1().child(rows))
}

fn quick_reference(reader: Reader, try_code: impl Fn(Example) + Copy + 'static) -> View {
    on_key("escape", move |_| reader.quick.set(false));
    let article = element_ref();
    effect(move || {
        reader.current.get();
        article.scroll_to(point(px(0.), px(0.)), false);
    });
    let body = dynamic(move || match reader.current.get() {
        Some(index) => {
            let api = APIS[index];
            api_reference(
                api,
                move || reader.open(format!("std/{}", api.href)),
                move || {
                    try_code(Example {
                        title: api.path,
                        code: api.code,
                    })
                },
            )
        }
        None => empty_search(reader.query),
    });
    view()
        .flex_1()
        .flex_row()
        .bg(theme().card)
        .child(contents(reader))
        .child(
            scroll().flex_1().element_ref(&article).child(
                view()
                    .px(|| Length::from(px(if window().width > px(920.) { 48. } else { 24. })))
                    .py_8()
                    .child(body),
            ),
        )
}

pub fn page(reader: Reader, try_code: impl Fn(Example) + Copy + 'static) -> impl IntoElement {
    dynamic(move || {
        if reader.quick.get() {
            quick_reference(reader, try_code)
        } else {
            rustdoc(
                reader.location.get(),
                move || reader.open("std/index.html".into()),
                move || reader.quick.set(true),
            )
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::element::{Runtime, create_root};

    #[test]
    fn lookup_uses_paths_names_and_chinese_descriptions() {
        let paths = |query| {
            matching(query)
                .into_iter()
                .map(|i| APIS[i].path)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            paths("  hashmap::ENTRY "),
            ["std::collections::HashMap::entry"]
        );
        assert!(paths("向量").contains(&"std::vec::Vec::push"));
        assert!(paths("Vec::from_fn").contains(&"std::vec::Vec::from_fn"));
        assert_eq!(paths("  ").len(), APIS.len());
        let names: std::collections::HashSet<_> = APIS.iter().map(short_name).collect();
        assert_eq!(names.len(), APIS.len());
    }

    #[test]
    fn links_to_search_and_methods_are_distinct_from_user_input() {
        let runtime = Runtime::default();
        let _guard = runtime.enter();
        let (owner, reader) = create_root(Reader::new);
        reader.quick.set(true);
        reader.query.set("Vec::push&x=#".into());
        reader.search_rustdoc();
        assert_eq!(
            *reader.location.get().lock().unwrap(),
            "std/index.html?search=Vec%3A%3Apush%26x%3D%23"
        );
        assert!(!reader.quick.get());
        owner.dispose();
    }
}
