use super::icon;
use nsh_base::theme;
use nsh_core::prelude::*;

/// Shared by the example list and the API index. Reveal the selection
/// when a search, keyboard action or a different page changes it.
pub fn navigation_row(
    title: &'static str,
    glyph: Option<&'static str>,
    background: AdaptiveColor,
    selected: impl Fn() -> bool + Copy + 'static,
    press: impl Fn() + 'static,
) -> View {
    let row = element_ref();
    effect(move || {
        if selected() {
            row.reveal(RevealOptions::default().vertical(ScrollAlignment::Nearest));
        }
    });
    view()
        .element_ref(&row)
        .role(AccessibilityRole::Button)
        .accessibility_state(move || AccessibilityState {
            selected: selected(),
            ..Default::default()
        })
        .flex_row()
        .items_center()
        .gap(px(10.))
        .px_3()
        .rounded(px(8.))
        .cursor_pointer()
        .on_press(press)
        .bg(move || {
            if selected() {
                theme().accent
            } else {
                background
            }
        })
        .hover(move |s| {
            s.bg(move || {
                if selected() {
                    theme().accent
                } else {
                    theme().muted
                }
            })
        })
        .when_some(glyph, |v, glyph| {
            v.child(dynamic(move || {
                icon(
                    glyph,
                    17.,
                    if selected() {
                        theme().accent_foreground
                    } else {
                        theme().muted_foreground
                    },
                )
            }))
        })
        .child(dynamic(move || {
            let label = text(title).text_sm().truncate();
            if selected() {
                label
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme().accent_foreground)
            } else {
                label.text_color(theme().secondary)
            }
        }))
}
