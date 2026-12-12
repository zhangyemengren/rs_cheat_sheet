use super::external_link;
use crate::data::releases::Release;
use nsh_base::theme;
use nsh_core::prelude::*;

fn timeline(latest: bool) -> View {
    let dot = view().size_3().rounded_full();
    let line = || view().w(px(1.)).bg(theme().border);
    view()
        .items_center()
        .w_4()
        .child(line().h_8())
        .child(if latest {
            dot.bg(theme().primary)
        } else {
            dot.border_2()
                .border_color(theme().input)
                .bg(theme().background)
        })
        .child(line().flex_1())
}

fn bullet(item: String) -> View {
    view()
        .flex_row()
        .gap_3()
        .child(
            view()
                .size_1p5()
                .mt(px(9.))
                .rounded_full()
                .bg(theme().muted_foreground),
        )
        .child(
            text(item)
                .flex_1()
                .text_size(px(15.))
                .line_height(px(24.))
                .text_color(theme().secondary),
        )
}

pub fn release_card(release: &Release, latest: bool) -> View {
    let url = release.url();
    let heading = view()
        .flex_row()
        .items_center()
        .gap_3()
        .child(
            text(format!("Rust {}", release.version))
                .text_xl()
                .font_weight(FontWeight::BOLD),
        )
        .children(latest.then(|| {
            view().rounded_md().bg(theme().accent).px_2().py_1().child(
                text("最新稳定版")
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme().accent_foreground),
            )
        }))
        .child(view().flex_1())
        .child(
            text(release.date.clone())
                .text_size(px(13.))
                .font_family("monospace")
                .text_color(theme().muted_foreground),
        );
    let summary = view()
        .gap_2()
        .selectable(true)
        .child(
            text(release.title)
                .text_size(px(16.))
                .font_weight(FontWeight::SEMIBOLD),
        )
        .children(release.items.iter().cloned().map(bullet));
    let card = view()
        .flex_1()
        .border_1()
        .border_color(theme().border)
        .bg(theme().card)
        .rounded_xl()
        .px_6()
        .py_5()
        .gap_3()
        .mb_5()
        .child(heading)
        .child(summary)
        .child(external_link("完整发布说明", move || url.clone()));
    view()
        .flex_row()
        .gap_6()
        .child(timeline(latest))
        .child(card)
}
