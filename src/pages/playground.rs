//! The editor, example selector and console of Rust Lab.
use crate::{
    components::{action, choice, coast, console, editor_panel, icon, icon_button, navigation_row},
    services::workspace::{Example, Job, SCRATCH, Workspace, examples},
};
use nsh_base::theme;
use nsh_core::{
    keymap::{OverFocused, When},
    prelude::*,
};

const SIDEBAR_WIDTH: f32 = 225.;

fn example_row(w: Workspace, example: Example) -> View {
    let glyph = if example == SCRATCH { "notes" } else { "file" };
    navigation_row(
        example.title,
        Some(glyph),
        theme().sidebar,
        move || w.selected.get() == example,
        move || w.select(example),
    )
    .h_10()
}

fn sidebar(w: Workspace, visible: Signal<bool>) -> View {
    let heading = view()
        .flex_row()
        .items_center()
        .justify_between()
        .pl_6()
        .pr_3()
        .pt_4()
        .pb_2()
        .child(text("代码示例").text_sm().font_weight(FontWeight::SEMIBOLD))
        .child(icon_button("收起示例栏", "panel", move || {
            visible.set(false)
        }));
    let list = view()
        .gap_1()
        .px_3()
        .pb_3()
        .children(examples().map(move |example| example_row(w, example)))
        .child(dynamic(move || w.extra.get().map(|e| example_row(w, e))))
        .child(view().h(px(1.)).mx_2().my_2().bg(theme().border))
        .child(example_row(w, SCRATCH));
    view()
        .w(px(SIDEBAR_WIDTH))
        .flex_shrink_0()
        .bg(theme().sidebar)
        .border_r_1()
        .border_color(theme().border)
        .child(heading)
        .child(scroll().flex_1().child(list))
        .child(when(|| window().height.0 >= 710., coast))
}

fn toolbar(w: Workspace, visible: Signal<bool>, focus: Signal<bool>, compact: Memo<bool>) -> View {
    view()
        .flex_row()
        .items_center()
        .gap(px(10.))
        .child(when(
            move || !visible.get() && !focus.get(),
            move || icon_button("展开示例栏", "panel", move || visible.set(true)),
        ))
        .child(choice(
            "语言版本",
            w.edition,
            &["2024", "2021", "2018", "2015"],
            "Rust ",
        ))
        .child(choice("编译模式", w.mode, &["Debug", "Release"], ""))
        .child(view().flex_1())
        .child(dynamic(move || {
            let format = move || w.start(Job::Format);
            let label = if w.job.get() == Some(Job::Format) {
                "格式化中"
            } else {
                "格式化"
            };
            let button = if compact.get() {
                icon_button(label, "braces", format)
            } else {
                action(label, "braces", format)
            };
            button.disabled(move || w.job.get().is_some())
        }))
        .child(dynamic(move || {
            let running = w.job.get() == Some(Job::Run);
            let (label, glyph) = if running {
                ("停止", "stop")
            } else {
                ("运行", "play")
            };
            view()
                .role(AccessibilityRole::Button)
                .label(label)
                .flex_row()
                .items_center()
                .justify_center()
                .rounded(px(8.))
                .h_9()
                .px_4()
                .gap_2()
                .bg(theme().primary)
                .cursor_pointer()
                .hover(|s| s.opacity(0.9))
                .active(|s| s.opacity(0.75))
                .disabled(move || w.job.get() == Some(Job::Format))
                .disabled_style(|s| s.opacity(0.5))
                .on_press(move || {
                    if running {
                        w.stop();
                    } else {
                        focus.set(false);
                        w.start(Job::Run);
                    }
                })
                .child(icon(glyph, 17., theme().primary_foreground))
                .child(
                    text(label)
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme().primary_foreground),
                )
                .when(!compact.get() && !running, |v| {
                    v.child(
                        text(if apple_keys() { "⌘ ↵" } else { "Ctrl ↵" })
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme().primary_foreground)
                            .opacity(0.85),
                    )
                })
        }))
}

pub fn page(w: Workspace) -> View {
    let visible = signal(true);
    let focus = signal(false);
    let compact = computed(move || {
        let sidebar_width = if visible.get() && !focus.get() {
            SIDEBAR_WIDTH
        } else {
            0.
        };
        window().width.0 - sidebar_width < 660.
    });
    let shortcut = KeyOptions {
        when: When::Always,
        over_focused: OverFocused::Always,
        ..Default::default()
    };
    on_key_with("mod+enter", shortcut, move |_| {
        focus.set(false);
        w.start(Job::Run);
    });
    on_key_with("mod+shift+f", shortcut, move |_| w.start(Job::Format));
    on_key("escape", move |_| focus.set(false));
    effect(move || {
        if w.output.with(Option::is_some) {
            focus.set(false);
        }
    });
    view()
        .flex_1()
        .flex_row()
        .child(when(
            move || visible.get() && !focus.get(),
            move || sidebar(w, visible),
        ))
        .child(
            view()
                .flex_1()
                .px(move || px(if compact.get() { 12. } else { 24. }))
                .py(move || px(if compact.get() { 12. } else { 20. }))
                .gap(move || px(if compact.get() { 12. } else { 16. }))
                .child(toolbar(w, visible, focus, compact))
                .child(editor_panel(w, focus))
                .child(when(
                    move || !focus.get(),
                    move || console(w.output, w.collapsed, move || w.job.get() == Some(Job::Run)),
                )),
        )
}
