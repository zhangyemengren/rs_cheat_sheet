use super::icon;
use nsh_base::{SelectItem, SelectValue, select, theme};
use nsh_core::prelude::*;

pub fn choice(
    label: &'static str,
    value: Signal<&'static str>,
    options: &'static [&'static str],
    prefix: &'static str,
) -> impl IntoElement {
    let items: Vec<_> = options
        .iter()
        .map(|&opt| SelectItem::new(opt, format!("{prefix}{opt}")))
        .collect();
    let trigger = view()
        .h_9()
        .px_3()
        .flex_row()
        .items_center()
        .gap_3()
        .rounded(px(8.))
        .border_1()
        .border_color(theme().input)
        .bg(theme().card)
        .hover(|s| s.bg(theme().muted))
        .cursor_pointer()
        .child(
            text(move || format!("{prefix}{}", value.get()))
                .text_sm()
                .font_weight(FontWeight::MEDIUM),
        )
        .child(icon("down", 14., theme().secondary));
    select()
        .items(items)
        .value(move || SelectValue::from(value.get()))
        .accessibility_label(label)
        .cover(false)
        .offset(px(5.))
        .popup_class("p-1.5 border border-border rounded-lg bg-card shadow-lg")
        .item_class(concat!(
            "px-3 h-8 text-sm text-foreground justify-center rounded-md ",
            "focus:bg-muted selected:bg-accent selected:text-accent-foreground"
        ))
        .trigger(trigger)
        .on_change(move |next: &Option<SharedString>| {
            if let Some(&v) = options.iter().find(|&&s| Some(s) == next.as_deref()) {
                value.set(v);
            }
        })
}
