use super::icon;
use nsh_base::{input, theme};
use nsh_core::prelude::*;
use std::time::Duration;

fn button(label: &'static str, press: impl Fn() + 'static) -> View {
    view()
        .flex_row()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .role(AccessibilityRole::Button)
        .label(label)
        .on_press(press)
        .active(|s| s.opacity(0.72))
        .disabled_style(|s| s.opacity(0.45))
}

pub fn action(label: &'static str, glyph: &'static str, press: impl Fn() + 'static) -> View {
    button(label, press)
        .h(px(36.))
        .gap_2()
        .px_3()
        .rounded(px(8.))
        .bg(theme().card)
        .border_1()
        .border_color(theme().input)
        .hover(|s| s.bg(theme().muted))
        .child(icon(glyph, 17., theme().secondary))
        .child(text(label).text_sm().font_weight(FontWeight::MEDIUM))
}

pub fn icon_button(label: &'static str, glyph: &'static str, press: impl Fn() + 'static) -> View {
    button(label, press)
        .size(px(32.))
        .rounded(px(6.))
        .tooltip(
            view()
                .bg(theme().foreground)
                .rounded(px(6.))
                .px_2()
                .py_1()
                .child(text(label).text_xs().text_color(theme().card)),
        )
        .hover(|s| s.bg(theme().muted))
        .child(icon(glyph, 16., theme().secondary))
}

pub fn copy_button(label: &'static str, content: impl Fn() -> String + 'static) -> View {
    let status = signal("copy");
    let owner = Owner::current();
    let content = std::rc::Rc::new(content);
    view().child(dynamic(move || {
        let content = content.clone();
        let label = match status.get() {
            "check" => "已复制",
            "close" => "复制失败",
            _ => label,
        };
        icon_button(label, status.get(), move || {
            let ack = set_clipboard_text(content());
            owner.run(|| {
                spawn(async move {
                    status.set(if ack.await == ClipboardWrite::Failed {
                        "close"
                    } else {
                        "check"
                    });
                    timer(Duration::from_millis(1400)).await;
                    status.set("copy");
                })
            });
        })
    }))
}

pub fn external_link(label: &'static str, url: impl Fn() -> String + 'static) -> View {
    let failed = signal(false);
    let url = std::rc::Rc::new(url);
    let copy_url = url.clone();
    view()
        .flex_row()
        .items_center()
        .gap_1()
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(6.))
                .py(px(6.))
                .cursor_pointer()
                .role(AccessibilityRole::Link)
                .hover(|s| s.opacity(0.75))
                .on_press(move || {
                    let reply = open_url(url());
                    spawn(async move {
                        failed.set(!reply.await);
                    });
                })
                .child(
                    text(move || {
                        if failed.get() {
                            "打开失败，重试"
                        } else {
                            label
                        }
                    })
                    .text_size(px(13.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme().accent_foreground),
                )
                .child(icon("external", 14., theme().accent_foreground)),
        )
        .child(when(
            move || failed.get(),
            move || {
                let copy_url = copy_url.clone();
                copy_button("复制链接", move || copy_url())
            },
        ))
}

pub fn search(query: Signal<String>, placeholder: &'static str) -> View {
    view()
        .flex_row()
        .items_center()
        .gap_2()
        .pl_3()
        .pr_1()
        .h(px(36.))
        .rounded(px(8.))
        .border_1()
        .border_color(theme().input)
        .bg(theme().card)
        .focus_within(|s| s.border_color(theme().ring))
        .child(icon("search", 16., theme().muted_foreground))
        .child(
            input()
                .flex_1()
                .h(px(32.))
                .text_sm()
                .test_id("search")
                .placeholder_color(|| color(theme().muted_foreground))
                .auto_correct(false)
                .auto_capitalize(AutoCapitalize::None)
                .value(move || query.get())
                .label(placeholder)
                .placeholder(placeholder)
                .on_change(move |value: &str| query.set(value.to_owned())),
        )
        .child(when(
            move || query.with(|s| !s.is_empty()),
            move || icon_button("清空输入", "close", move || query.set(String::new())),
        ))
}

pub fn empty_search(query: Signal<String>) -> View {
    view()
        .items_center()
        .gap_3()
        .py(px(32.))
        .child(
            text("没有匹配的内容")
                .text_sm()
                .text_color(theme().muted_foreground),
        )
        .child(action("清空搜索", "reset", move || {
            query.set(String::new())
        }))
}

pub fn inline_action(label: &'static str, glyph: &'static str, press: impl Fn() + 'static) -> View {
    view()
        .flex_row()
        .items_center()
        .gap(px(6.))
        .py(px(6.))
        .role(AccessibilityRole::Button)
        .on_press(press)
        .cursor_pointer()
        .hover(|s| s.opacity(0.75))
        .child(icon(glyph, 16., theme().accent_foreground))
        .child(
            text(label)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(13.))
                .text_color(theme().accent_foreground),
        )
}
