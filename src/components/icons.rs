use nsh_base::theme;
use nsh_core::{
    canvas::{LineCap, LineJoin},
    prelude::*,
};
use std::f32::consts::{PI, TAU};

pub fn icon(name: &'static str, size: f32, tint: AdaptiveColor) -> CanvasView {
    let path = match name {
        "code" => "M7 7L2 12L7 17M17 7L22 12L17 17M14 4L10 20",
        "history" => "M3 4V10H9 M3.5 9A9 9 0 1 1 4.3 17 M12 7V12L15.5 14",
        "home" => "M3 10L12 2L21 10V21H15V14H9V21H3Z",
        "book" => "M12 6Q8 3 2 5V19Q8 17 12 20Q16 17 22 19V5Q16 3 12 6V20",
        "monitor" => "M4 4H20Q22 4 22 6V15Q22 17 20 17H4Q2 17 2 15V6Q2 4 4 4ZM12 17V21M8 21H16",
        "moon" => "M20.8 14.2A9 9 0 1 1 9.8 3.2A8 8 0 0 0 20.8 14.2Z",
        "sun" => {
            "M17 12A5 5 0 1 1 7 12A5 5 0 1 1 17 12M12 2V4M12 20V22M2 12H4M20 12H22M5 5L6.5 6.5M17.5 17.5L19 19M5 19L6.5 17.5M17.5 6.5L19 5"
        }
        "file" => {
            "M14 2H6Q4 2 4 4V20Q4 22 6 22H18Q20 22 20 20V8L14 2V8H20M10 12L7.5 14.5L10 17M14 12L16.5 14.5L14 17"
        }
        "notes" => {
            "M14 3H5Q3 3 3 5V19Q3 21 5 21H19Q21 21 21 19V11M17 3L9 11L8 16L13 15L21 7Q23 5 21 3Q19 1 17 3Z"
        }
        "terminal" => "M4 5L11 12L4 19M13 19H21",
        "play" => "M6 4Q6 2.5 7.5 3.3L21 11Q22.5 12 21 13L7.5 20.7Q6 21.5 6 20Z",
        "stop" => "M5 5H19V19H5Z",
        "braces" => {
            "M9 3C5 3 6 6 6 9Q6 12 3 12Q6 12 6 15C6 18 5 21 9 21M15 3C19 3 18 6 18 9Q18 12 21 12Q18 12 18 15C18 18 19 21 15 21"
        }
        "copy" => {
            "M10 8H19Q21 8 21 10V19Q21 21 19 21H10Q8 21 8 19V10Q8 8 10 8ZM15 5Q15 3 13 3H5Q3 3 3 5V13Q3 15 5 15"
        }
        "check" => "M4 12L9 17L20 6",
        "shield" => "M12 2L20 5V11C20 16 16 20 12 22C8 20 4 16 4 11V5ZM8.5 12L11 14.5L16 9.5",
        "reset" => "M3 4V10H9M3.6 9A9 9 0 1 1 4.2 16",
        "sync" => {
            "M3 4V10H9M3.5 9Q6 2.5 13 3Q18 3.5 20 8M21 20V14H15M20.5 15Q18 21.5 11 21Q6 20.5 4 16"
        }
        "trash" => "M3 6H21M9 6V3H15V6M5 6L6 19Q6 21 8 21H16Q18 21 18 19L19 6M10 10V17M14 10V17",
        "expand" => "M4 9V4H9M15 4H20V9M20 15V20H15M9 20H4V15",
        "shrink" => "M9 4V9H4M15 4V9H20M20 15H15V20M9 20V15H4",
        "down" => "M6 9L12 15L18 9",
        "up" => "M6 15L12 9L18 15",
        "left" => "M15 6L9 12L15 18",
        "right" => "M9 6L15 12L9 18",
        "close" => "M6 6L18 18M18 6L6 18",
        "search" => "M17 10.5A6.75 6.75 0 1 1 3.5 10.5A6.75 6.75 0 1 1 17 10.5M15.5 15.5L21 21",
        "external" => "M14 4H20V10M20 4L10 14M10 5H6Q4 5 4 7V18Q4 20 6 20H17Q19 20 19 18V14",
        "panel" => "M5 4H19Q21 4 21 6V18Q21 20 19 20H5Q3 20 3 18V6Q3 4 5 4ZM9 4V20",
        "bulb" => "M8 16Q8 14 6.5 12.5A7 7 0 1 1 17.5 12.5Q16 14 16 16ZM9 19H15M11 22H13",
        _ => unreachable!("unknown icon {name}"),
    };
    canvas(move || {
        let scale = size / 24.;
        let painter = Painter::new().scale(scale, scale);
        match name {
            "play" | "stop" => painter.fill_color(color(tint)).fill_svg(path),
            _ => painter
                .line_width(1.8)
                .line_cap(LineCap::Round)
                .line_join(LineJoin::Round)
                .stroke_color(color(tint))
                .stroke_svg(path),
        }
    })
    .size(px(size))
    .flex_shrink_0()
}

pub fn logo() -> CanvasView {
    canvas(|| {
        let tint = color(theme().foreground);
        let mut painter = Painter::new().scale(0.75, 0.75).translate(20.,20.)
            .fill_color(tint).stroke_color(tint).line_width(3.3)
            .begin_path().arc(0., 0., 15.6, 0., TAU).stroke();
        for _ in 0..24 {
            painter = painter.fill_svg("M-2.1 -16L0 -20L2.1 -16Z").rotate(PI/12.);
        }
        painter.fill_svg("M-10 -8H3C11 -8 11 -1 6 0Q9 0 9 4H12V8H5Q4 8 4 5Q4 2 1 2H-2V5H1V8H-10V5H-7V-5H-10ZM-2 -5V-1H2C5 -1 5 -5 2 -5Z")
    }).size(px(30.))
}
