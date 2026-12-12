//! Render the installed rustdoc without exposing a filesystem URL or network server.
use super::{action, external_link, icon_button};
use crate::services::rustdoc::{self, ORIGIN};
use nsh_base::theme;
use nsh_core::{prelude::*, webview::WebDownloadPending};
use std::sync::{Arc, Mutex};

fn shell(path: &str) -> String {
    let path = path
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        r#"<!doctype html><html lang="zh-CN"><head><meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; frame-src rustdoc:; style-src 'unsafe-inline'">
<style>html,body,iframe{{margin:0;width:100%;height:100%;border:0;display:block;color-scheme:light dark}}</style>
</head><body><iframe title="Rust 标准库中文文档" sandbox="allow-scripts allow-same-origin allow-forms" src="{ORIGIN}{path}"></iframe></body></html>"#
    )
}

type Location = Arc<Mutex<String>>;

fn document(location: Location, browser: ElementRef) -> impl IntoElement {
    let path = location.lock().unwrap().clone();
    web_view_html(shell(&path), None)
        .url_scheme("rustdoc", move |request| {
            if let Some(path) = rustdoc::page_path(request.url()) {
                // WebKit omits URL fragments when it requests a resource.
                // Preserve the method anchor selected in the quick reference.
                let mut current = location.lock().unwrap();
                if current.split('#').next() != Some(path) {
                    *current = path.to_owned();
                }
            }
            rustdoc::serve(request);
        })
        .test_id("std-rustdoc")
        .incognito(true)
        .allow_navigation(Vec::<String>::new())
        .on_download_pending(|request: &WebDownloadPending| drop(request.cancel()))
        .flex_1()
        .element_ref(&browser)
}

pub fn rustdoc(
    location: Location,
    home: impl Fn() + 'static,
    quick: impl Fn() + Copy + 'static,
) -> View {
    let browser = element_ref();
    let version = signal(None::<Result<String, String>>);
    spawn(async move {
        let result = blocking(rustdoc::version)
            .await
            .unwrap_or_else(|e| Err(e.to_string()));
        version.set(Some(result));
    });
    let official = location.clone();
    let toolbar = view()
        .flex_row()
        .items_center()
        .h(px(52.))
        .px_4()
        .gap_1()
        .border_b_1()
        .border_color(theme().border)
        // WebKit's main-frame navigation events omit the iframe history.
        .child(icon_button("后退", "left", move || browser.go_back()))
        .child(icon_button("前进", "right", move || browser.go_forward()))
        .child(icon_button("标准库首页", "home", home))
        .child(view().w(px(1.)).h_5().mx_2().bg(theme().border))
        .child(
            text("Rust 标准库")
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD),
        )
        .child(
            text(move || match version.get() {
                Some(Ok(v)) => format!("{v}  ·  中英对照（含机译）"),
                Some(Err(_)) => "本地文档不可用".into(),
                None => "正在加载…".into(),
            })
            .ml_2()
            .text_xs()
            .text_color(theme().muted_foreground),
        )
        .child(view().flex_1())
        .child(view().mx_3().child(external_link("官方原文", move || {
            format!(
                "https://doc.rust-lang.org/stable/{}",
                official.lock().unwrap()
            )
        })))
        .child(action("API 速查", "notes", quick));

    view()
        .flex_1()
        .bg(theme().card)
        .child(toolbar)
        .child(dynamic(move || match version.get() {
            Some(Ok(_)) => document(location.clone(), browser).into_element(),
            Some(Err(reason)) => view()
                .flex_1()
                .items_center()
                .justify_center()
                .gap_4()
                .child(text(reason).text_sm().text_color(theme().secondary))
                .child(action("查看本地 API 速查", "book", quick))
                .into_element(),
            None => view().flex_1().into_element(),
        }))
}
