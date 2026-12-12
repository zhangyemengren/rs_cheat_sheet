//! Rust Lab native application root.
mod components;
mod data;
mod pages;
mod services;

use components::header;
use nsh_base::theme;
use nsh_core::{element::desktop::window as app_window, prelude::*, storage::Storage};
use pages::{changelog, playground, std_docs};
use services::workspace::Workspace;

#[native_module("rust-lab/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Playground,
    Changelog,
    StdDocs,
}

#[component]
pub fn App() -> impl IntoElement {
    app_window().id("main").content(content)
}

fn content() -> impl IntoElement {
    let appearance = signal(match Storage::get_item("appearance").as_deref() {
        Some("dark") => Appearance::Dark,
        Some("light") => Appearance::Light,
        _ => Appearance::System,
    });
    effect(move || set_color_scheme(appearance.get()));
    let page = signal(Page::Playground);
    let workspace = Workspace::new();
    let feed = changelog::Feed::new();
    let reader = std_docs::Reader::new();

    for (key, destination) in [
        ("mod+1", Page::Playground),
        ("mod+2", Page::Changelog),
        ("mod+3", Page::StdDocs),
    ] {
        on_key(key, move |_| page.set(destination));
    }

    view()
        .test_id("app-surface")
        .flex_1()
        .p_safe_area()
        .bg(theme().background)
        .text_color(theme().foreground)
        .child(header(page, appearance))
        .child(dynamic(move || match page.get() {
            Page::Playground => playground::page(workspace).into_element(),
            Page::Changelog => changelog::page(feed).into_element(),
            Page::StdDocs => std_docs::page(reader, move |example| {
                workspace.open_example(example);
                page.set(Page::Playground);
            })
            .into_element(),
        }))
}
