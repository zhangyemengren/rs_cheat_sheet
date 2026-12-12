use super::{copy_button, icon, icon_button};
use crate::services::workspace::Report;
use nsh_base::theme;
use nsh_core::prelude::*;

fn output_line(message: &str, tint: AdaptiveColor) -> Text {
    text(message.trim_end().to_owned())
        .text_color(tint)
        .font_family("monospace")
        .text_sm()
        .line_height(px(22.))
}

fn output_text(report: Report) -> View {
    let stderr = if report.success || report.stopped {
        theme().secondary
    } else {
        theme().destructive
    };
    view()
        .gap_2()
        .selectable(true)
        .when(!report.stdout.is_empty(), |v| {
            v.child(output_line(&report.stdout, theme().foreground))
        })
        .when(!report.stderr.is_empty(), |v| {
            v.child(output_line(&report.stderr, stderr))
        })
        .when(report.stdout.is_empty() && report.stderr.is_empty(), |v| {
            v.child(
                text("程序已结束，没有输出。")
                    .text_sm()
                    .text_color(theme().muted_foreground),
            )
        })
}

pub fn console(
    output: Signal<Option<Report>>,
    collapsed: Signal<bool>,
    running: impl Fn() -> bool + Copy + 'static,
) -> View {
    let status = dynamic(move || {
        output.get().filter(|r| !r.stopped).map(|r| {
            let (label, tint) = if r.success {
                (
                    "运行成功",
                    theme().color("success").unwrap_or(theme().primary),
                )
            } else {
                ("执行失败", theme().destructive)
            };
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .ml_2()
                .child(text(label).text_xs().text_color(tint))
                .when_some(r.elapsed_ms, |v, ms| {
                    v.child(
                        text(format!("{ms} ms"))
                            .text_xs()
                            .font_family("monospace")
                            .text_color(theme().muted_foreground),
                    )
                })
        })
    });
    let header = view()
        .flex_row()
        .items_center()
        .px_4()
        .gap_2()
        .h(px(45.))
        .border_b_1()
        .border_color(theme().border)
        .child(icon("terminal", 18., theme().foreground))
        .child(text("控制台").text_sm().font_weight(FontWeight::SEMIBOLD))
        .child(status)
        .child(view().flex_1())
        .child(when(
            move || output.with(Option::is_some),
            move || {
                copy_button("复制输出", move || {
                    let r = output.get().unwrap_or_default();
                    [r.stdout, r.stderr]
                        .into_iter()
                        .filter(|s| !s.is_empty())
                        .collect::<Vec<_>>()
                        .join("\n")
                })
            },
        ))
        .child(
            icon_button("清空控制台", "trash", move || output.set(None))
                .disabled(move || output.with(Option::is_none)),
        )
        .child(dynamic(move || {
            let (label, name) = if collapsed.get() {
                ("展开控制台", "up")
            } else {
                ("收起控制台", "down")
            };
            icon_button(label, name, move || collapsed.update(|v| *v = !*v))
        }));
    view()
        .test_id("console")
        .rounded(px(12.))
        .overflow_hidden()
        .border_1()
        .border_color(theme().border)
        .bg(theme().card)
        .h(move || {
            px(if collapsed.get() {
                46.
            } else {
                (window().height.0 * 0.27).floor().max(156.)
            })
        })
        .child(header)
        .child(when(
            move || !collapsed.get(),
            move || {
                scroll().flex_1().child(view().p_5().child(dynamic(move || {
                    match output.get() {
                        Some(report) => output_text(report),
                        None => view()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(icon("right", 16., theme().primary))
                            .child(
                                text(move || {
                                    if running() {
                                        "正在编译并运行…"
                                    } else {
                                        "运行代码后，结果会显示在这里。"
                                    }
                                })
                                .text_sm()
                                .text_color(theme().muted_foreground),
                            ),
                    }
                })))
            },
        ))
}
