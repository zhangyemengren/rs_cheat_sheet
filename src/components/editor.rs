use super::{copy_button, icon, icon_button, inline_action};
use crate::services::workspace::Workspace;
use nsh_base::{EditorClasses, EditorPosition, EditorScrollBeyond, EditorSelection, editor, theme};
use nsh_core::prelude::*;

fn code_editor(
    source: Signal<String>,
    position: Signal<EditorPosition>,
    edit: impl Fn(String) + 'static,
) -> impl IntoElement {
    let mut classes = EditorClasses::default();
    classes.gutter = Some("bg-card px-4".into());
    classes.line_number = Some("text-muted-foreground".into());
    classes.active_line_number = Some("text-foreground".into());
    classes.active_line = Some("bg-muted/60".into());
    classes.content = Some("py-4 pl-2 pr-4".into());
    editor()
        .test_id("editor")
        .accessibility_label("Rust 代码编辑器")
        .language("rust")
        .value(move || SharedString::from(source.get()))
        .on_change(move |value: &SharedString| edit(value.to_string()))
        .on_selection_change(move |selections: &Vec<EditorSelection>| {
            if let Some(selection) = selections.last() {
                position.set(selection.head);
            }
        })
        .font_size(px(15.))
        .line_height(px(25.))
        .auto_focus(true)
        .folding(false)
        .indent_guides(false)
        .soft_wrap(true)
        .scroll_beyond_last_line(EditorScrollBeyond::None)
        .classes(classes)
        .bg(theme().card)
        .text_color(theme().foreground)
        .flex_1()
}

pub fn example(code: &'static str, try_code: impl Fn() + 'static) -> View {
    let mut classes = EditorClasses::default();
    classes.content = Some("p-5".into());
    let toolbar = view()
        .flex_row()
        .px_4()
        .h_12()
        .items_center()
        .gap_2()
        .border_b_1()
        .border_color(theme().border)
        .child(icon("file", 18., theme().primary))
        .child(
            text("main.rs")
                .font_family("monospace")
                .text_size(px(13.))
                .text_color(theme().secondary),
        )
        .child(view().flex_1())
        .child(copy_button("复制代码", move || code.to_owned()))
        .child(view().h_4().w(px(1.)).mx_1().bg(theme().border))
        .child(inline_action("在 Playground 中打开", "play", try_code));
    view()
        .rounded_xl()
        .bg(theme().background)
        .border_1()
        .border_color(theme().border)
        .overflow_hidden()
        .child(toolbar)
        .child(
            editor()
                .read_only(true)
                .value(code)
                .language("rust")
                .min_rows(1u32)
                .font_size(px(14.))
                .line_height(px(23.))
                .line_numbers(false)
                .folding(false)
                .soft_wrap(true)
                .active_line(false)
                .indent_guides(false)
                .classes(classes)
                .bg(theme().background)
                .text_color(theme().foreground),
        )
}

pub fn editor_panel(w: Workspace, focus: Signal<bool>) -> View {
    let position = signal(EditorPosition::default());
    let header = view()
        .flex_row()
        .items_center()
        .h_12()
        .pl_5()
        .pr_3()
        .gap_2()
        .border_b_1()
        .border_color(theme().border)
        .child(icon("file", 17., theme().primary))
        .child(
            text("main.rs")
                .text_sm()
                .font_family("monospace")
                .font_weight(FontWeight::MEDIUM),
        )
        .child(when(
            move || w.modified(),
            || view().size(px(6.)).rounded_full().bg(theme().primary),
        ))
        .child(view().flex_1())
        .child(
            icon_button("恢复初始代码", "reset", move || w.reset())
                .disabled(move || !w.modified() || w.job.get().is_some()),
        )
        .child(copy_button("复制代码", move || w.source.get()))
        .child(view().h_4().w(px(1.)).bg(theme().border).mx_1())
        .child(dynamic(move || {
            let (label, glyph) = if focus.get() {
                ("退出专注模式", "shrink")
            } else {
                ("专注模式", "expand")
            };
            icon_button(label, glyph, move || focus.update(|v| *v = !*v))
        }));
    let footer = view()
        .h_8()
        .px_5()
        .flex_row()
        .items_center()
        .gap_4()
        .text_size(px(12.))
        .text_color(theme().muted_foreground)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_1()
                .child(icon("shield", 14., theme().muted_foreground))
                .child(text(if cfg!(target_os = "macos") {
                    "只读沙箱 · 禁用网络"
                } else {
                    "无只读沙箱 · 已禁用运行"
                })),
        )
        .child(when(w.save_failed, || {
            text("本地保存失败").text_color(theme().destructive)
        }))
        .child(view().flex_1())
        .child(text(move || {
            let p = position.get();
            format!("行 {}，列 {}", p.line + 1, p.column + 1)
        }))
        .child(text("UTF-8"));
    view()
        .flex_1()
        .rounded(px(12.))
        .overflow_hidden()
        .border_1()
        .border_color(theme().border)
        .bg(theme().card)
        .child(header)
        .child(dynamic(move || {
            // Recreate only on example changes, keeping the undo stack isolated.
            w.selected.get();
            position.set(EditorPosition::default());
            code_editor(w.source, position, move |s| w.edit(s))
        }))
        .child(footer)
}
