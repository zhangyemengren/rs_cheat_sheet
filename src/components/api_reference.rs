//! A compact, locally available reference for a single standard library item.
use super::{editor::example, inline_action};
use crate::data::std_api::Api;
use nsh_base::theme;
use nsh_core::prelude::*;

pub fn api_reference(api: Api, read: impl Fn() + 'static, try_code: impl Fn() + 'static) -> View {
    let title = view()
        .flex_row()
        .items_center()
        .child(
            text(api.group)
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme().accent_foreground),
        )
        .child(view().flex_1())
        .child(inline_action("查看中文 API 文档", "book", read));
    view()
        .w_full()
        .max_w(px(900.))
        .self_center()
        .gap_5()
        .selectable(true)
        .child(title)
        .child(
            text(api.path)
                .font_family("monospace")
                .font_weight(FontWeight::BOLD)
                .text_size(move || px(if window().width >= px(980.) { 23. } else { 18. })),
        )
        .child(
            view()
                .rounded_lg()
                .bg(theme().background)
                .px_4()
                .py_3()
                .child(
                    text(api.signature)
                        .font_family("monospace")
                        .text_sm()
                        .line_height(px(23.))
                        .text_color(theme().secondary),
                ),
        )
        .child(
            text(api.summary)
                .text_size(px(16.))
                .line_height(px(28.))
                .text_color(theme().foreground),
        )
        .child(example(api.code, try_code))
}
