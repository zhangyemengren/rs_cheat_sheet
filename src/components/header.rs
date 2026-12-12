use super::{icon, logo};
use crate::{Page, services::runner};
use nsh_base::{menu, menu_item, theme};
use nsh_core::{prelude::*, storage::Storage};

const MENU_STYLE: &str = "p-1.5 border border-border rounded-xl bg-card shadow-lg";

fn choice(
    name: &'static str,
    glyph: &'static str,
    shortcut: Option<&'static str>,
    selected: impl Fn() -> bool + Copy + 'static,
    select: impl Fn() + 'static,
) -> impl IntoElement {
    let tint = move || {
        if selected() {
            theme().accent_foreground
        } else {
            theme().secondary
        }
    };
    let trailing = if let Some(key) = shortcut {
        text(key).text_xs().text_color(tint).into_element()
    } else {
        when(selected, || icon("check", 15., theme().accent_foreground)).into_element()
    };
    menu_item()
        .accessibility_label(name)
        .role(AccessibilityRole::MenuItemRadio)
        .checked(move || Some(selected()))
        .flex_row()
        .items_center()
        .gap(px(10.))
        .w(px(if shortcut.is_some() { 198. } else { 146. }))
        .px_3()
        .h_9()
        .rounded(px(7.))
        .cursor_pointer()
        .hover(|s| s.bg(theme().muted))
        .focus(|s| s.bg(theme().muted))
        .checked_style(|s| s.bg(theme().accent))
        .on_select(select)
        .child(dynamic(move || icon(glyph, 17., tint())))
        .child(
            text(name)
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .text_color(tint),
        )
        .child(view().flex_1())
        .child(trailing)
}

fn page_menu(page: Signal<Page>) -> impl IntoElement {
    let trigger = view()
        .test_id("page-menu")
        .label("Rust Lab")
        .flex_row()
        .items_center()
        .h_11()
        .px_2()
        .gap_2()
        .rounded_lg()
        .cursor_pointer()
        .hover(|s| s.bg(theme().muted))
        .child(logo())
        .child(
            text("Rust Lab")
                .text_size(px(19.))
                .font_weight(FontWeight::BOLD),
        )
        .child(icon("down", 16., theme().secondary));
    let item = move |target, name, glyph, mac, other| {
        choice(
            name,
            glyph,
            Some(if apple_keys() { mac } else { other }),
            move || page.get() == target,
            move || page.set(target),
        )
    };
    menu()
        .trigger(trigger)
        .popup_class(MENU_STYLE)
        .offset(px(6.))
        .child(item(
            Page::Playground,
            "Playground",
            "code",
            "⌘ 1",
            "Ctrl 1",
        ))
        .child(item(
            Page::Changelog,
            "更新日志",
            "history",
            "⌘ 2",
            "Ctrl 2",
        ))
        .child(item(
            Page::StdDocs,
            "标准库中文文档",
            "book",
            "⌘ 3",
            "Ctrl 3",
        ))
}

fn theme_menu(appearance: Signal<Appearance>) -> impl IntoElement {
    let trigger = view()
        .test_id("theme-menu")
        .label("主题设置")
        .size(px(34.))
        .items_center()
        .justify_center()
        .cursor_pointer()
        .rounded_lg()
        .hover(|s| s.bg(theme().muted))
        .child(dynamic(move || {
            let glyph = match appearance.get() {
                Appearance::System => "monitor",
                Appearance::Light => "sun",
                Appearance::Dark => "moon",
            };
            icon(glyph, 18., theme().secondary)
        }));
    let item = move |mode, name, glyph| {
        choice(
            name,
            glyph,
            None,
            move || appearance.get() == mode,
            move || {
                appearance.set(mode);
                match mode {
                    Appearance::System => Storage::remove_item("appearance"),
                    Appearance::Light => {
                        let _ = Storage::set_item("appearance", "light");
                    }
                    Appearance::Dark => {
                        let _ = Storage::set_item("appearance", "dark");
                    }
                }
            },
        )
    };
    menu()
        .trigger(trigger)
        .align(Align::End)
        .popup_class(MENU_STYLE)
        .offset(px(8.))
        .child(item(Appearance::System, "跟随系统", "monitor"))
        .child(item(Appearance::Light, "浅色模式", "sun"))
        .child(item(Appearance::Dark, "深色模式", "moon"))
}

fn compiler() -> View {
    let version = signal(None::<String>);
    spawn(async move {
        let value = blocking(runner::rust_version)
            .await
            .ok()
            .and_then(Result::ok);
        version.set(Some(value.unwrap_or_default()));
    });
    view()
        .flex_row()
        .gap_2()
        .items_center()
        .child(view().size(px(7.)).rounded_full().bg(move || {
            if version.get().is_some_and(|s| !s.is_empty()) {
                color(rgb(0x2eaf77))
            } else {
                color(theme().muted_foreground)
            }
        }))
        .child(
            text(move || match version.get() {
                None => "检测工具链…".to_owned(),
                Some(s) if s.is_empty() => "未检测到 rustc".to_owned(),
                Some(s) => format!("rustc {s}"),
            })
            .text_color(theme().secondary)
            .text_size(px(13.))
            .font_family("monospace"),
        )
        .child(view().h(px(20.)).w(px(1.)).bg(theme().border).ml_3().mr_2())
}

pub fn header(page: Signal<Page>, appearance: Signal<Appearance>) -> View {
    view()
        .h(px(56.))
        .flex_row()
        .items_center()
        .bg(theme().card)
        .border_b_1()
        .border_color(theme().border)
        .pl_4()
        .pr_5()
        .child(page_menu(page))
        .child(view().flex_1())
        .child(compiler())
        .child(theme_menu(appearance))
}
