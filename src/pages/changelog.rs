//! Rust 发布记录，保留离线缓存和跨页搜索状态。

use crate::components::{action, empty_search, external_link, release_card, search};
use crate::services::releases::{self, Release};
use nsh_base::theme;
use nsh_core::{prelude::*, storage::Storage};

const CACHE_KEY: &str = "rust-releases";

#[derive(Clone, Copy)]
pub struct Feed {
    owner: Owner,
    entries: Signal<Vec<Release>>,
    query: Signal<String>,
    syncing: Signal<bool>,
    feedback: Signal<String>,
}

impl Feed {
    pub fn new() -> Self {
        let mut message = String::new();
        let entries = match Storage::get_item(CACHE_KEY) {
            Some(raw) => releases::merge(&raw).unwrap_or_else(|| {
                message = "缓存无法读取，已显示内置记录".into();
                releases::bundled()
            }),
            None => releases::bundled(),
        };
        Self {
            owner: Owner::current(),
            entries: signal(entries),
            query: signal(String::new()),
            syncing: signal(false),
            feedback: signal(message),
        }
    }

    fn refresh(self) {
        if self.syncing.get_untracked() {
            return;
        }
        self.syncing.set(true);
        self.feedback.set(String::new());
        // 任务属于 Feed，按钮重绘或切换页面不会取消正在进行的同步。
        self.owner.run(|| {
            spawn(async move {
                let message = match releases::download().await {
                    Some((entries, raw)) => {
                        let count = self.entries.with_untracked(|old| {
                            entries
                                .iter()
                                .filter(|r| !old.iter().any(|v| v.version == r.version))
                                .count()
                        });
                        self.entries.set(entries);
                        if Storage::set_item(CACHE_KEY, raw).is_err() {
                            "已同步，本地缓存写入失败".into()
                        } else if count == 0 {
                            "已是最新版本".into()
                        } else {
                            format!("新增 {count} 个版本")
                        }
                    }
                    None => "同步失败，仍可查看本地记录".into(),
                };
                self.feedback.set(message);
                self.syncing.set(false);
            });
        });
    }
}

fn column() -> View {
    view().w_full().max_w(px(1032.)).px_8().self_center()
}

fn toolbar(feed: Feed) -> View {
    let row = view()
        .flex_row()
        .items_center()
        .pt_7()
        .pb_5()
        .gap_3()
        .child(
            text("Rust 更新日志")
                .text_size(px(25.))
                .font_weight(FontWeight::BOLD),
        )
        .child(view().flex_1())
        .child(when(
            || window().width >= px(860.),
            move || {
                text(move || feed.feedback.get())
                    .text_size(px(13.))
                    .text_color(theme().muted_foreground)
            },
        ))
        .child(
            view()
                .w(px(230.))
                .child(search(feed.query, "搜索版本或关键字")),
        )
        .child(dynamic(move || {
            let syncing = feed.syncing.get();
            let label = if syncing {
                "同步中…"
            } else {
                "同步更新"
            };
            action(label, "sync", move || feed.refresh()).disabled(syncing)
        }));
    column().child(row).child(when(
        move || window().width < px(860.) && feed.feedback.with(|msg| !msg.is_empty()),
        move || {
            text(move || feed.feedback.get())
                .text_sm()
                .mb_3()
                .text_color(theme().secondary)
        },
    ))
}

pub fn page(feed: Feed) -> impl IntoElement {
    let list = element_ref();
    effect(move || {
        feed.query.get();
        list.scroll_to(point(px(0.), px(0.)), false);
    });
    let rows = dynamic(move || {
        let term = feed.query.with(|s| s.trim().to_lowercase());
        let matches = feed.entries.with(|entries| {
            entries
                .iter()
                .enumerate()
                .filter(|(_, r)| r.matches(&term))
                .map(|(i, r)| release_card(r, i == 0))
                .collect::<Vec<_>>()
        });
        if matches.is_empty() {
            vec![empty_search(feed.query)]
        } else {
            matches
        }
    });
    let history = view()
        .flex_row()
        .justify_center()
        .child(external_link("查看 Rust 历史发布记录", || {
            "https://doc.rust-lang.org/stable/releases.html".into()
        }));
    view()
        .flex_1()
        .text_color(theme().foreground)
        .child(toolbar(feed))
        .child(
            scroll()
                .flex_1()
                .element_ref(&list)
                .child(column().pb_6().child(rows).child(history)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::element::{Runtime, create_root};

    #[test]
    fn restores_cached_updates_and_falls_back_if_corrupt() {
        let runtime = Runtime::default();
        let _guard = runtime.enter();
        Storage::set_item(
            CACHE_KEY,
            r#"[{"tag_name":"2.0.0","published_at":"2030-01-10T00:00:00Z","body":"- Cached change"}]"#,
        )
        .unwrap();
        let (owner, feed) = create_root(Feed::new);
        assert_eq!(feed.entries.get()[0].items, ["Cached change"]);
        assert!(feed.feedback.get().is_empty());
        owner.dispose();

        Storage::set_item(CACHE_KEY, "{").unwrap();
        let (owner, feed) = create_root(Feed::new);
        assert_eq!(feed.entries.get(), releases::bundled());
        assert_eq!(feed.feedback.get(), "缓存无法读取，已显示内置记录");
        owner.dispose();
    }
}
