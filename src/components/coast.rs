use nsh_core::prelude::*;

// The shell, eyes, claws and feet mirror around the middle of this 44 × 25 sprite.
const CRAB: [&str; 25] = [
    "...###",
    "..#oo#",
    ".#oh#..#",
    ".#hw#.#o#",
    "#ohh#.#o#",
    "#oohh##o#.....####",
    "#ooohhoo#....#hhhh####",
    ".#ooooos#...#ohwwhohhh",
    "..#ssso#..##ohhhhhhooo",
    "...##oo#.#ohoooooooooo",
    "....#so##ohoooXXXooooo",
    "....#sso#ooooXWWXXoooo",
    ".....#osoooooXWWXXoooo",
    "......##oooooXXXXXoooo",
    "......#ohooooXXXWXoXoo",
    ".....#soooppooXXXooXoo",
    "....#ooo#opppoooooooXX",
    "....#s##sooooooooooooo",
    "...#s#.##sooooohhhhhhh",
    "...##.#oo#ssohhhhhhhhh",
    ".....#os##o#ssssssssss",
    ".....#s#.#oo###sssssss",
    ".....#s#..#so#.#######",
    "..........#os#",
    "...........##",
];

pub fn coast() -> CanvasView {
    canvas(move || draw(dark()))
        .w(px(224.))
        .h(px(140.))
        .flex_shrink_0()
}

fn draw(night: bool) -> Painter {
    let tone = |light, dark| if night { dark } else { light };
    // A 112 × 70 grid, drawn at twice its size for crisp pixel edges.
    let mut painter = Painter::new().scale(2., 2.);
    let mut bands = |color, rects: &[[usize; 4]]| {
        let mut brush = std::mem::take(&mut painter).fill_color(rgb(color));
        for &[x, y, w, h] in rects {
            brush = brush.fill_rect(x as f32, y as f32, w as f32, h as f32);
        }
        painter = brush;
    };

    let sky = tone(0xffffff, 0x1f222a);
    bands(sky, &[[0, 0, 112, 70]]);
    bands(
        tone(0xf0f5fa, 0x2f3544),
        &[
            [0, 19, 25, 2],
            [4, 17, 16, 2],
            [8, 15, 9, 2],
            [11, 14, 4, 1],
            [29, 19, 4, 1],
            [87, 12, 24, 2],
            [92, 10, 13, 2],
            [95, 8, 7, 2],
            [81, 13, 3, 1],
        ],
    );
    for [x, y] in [[39, 13], [47, 17]] {
        bands(
            tone(0xb2becc, 0x6d7487),
            &[[x, y, 2, 1], [x + 2, y + 1, 3, 1], [x + 5, y, 2, 1]],
        );
    }
    if night {
        bands(
            0xf3d9b6,
            &[
                [24, 9, 1, 1],
                [60, 25, 1, 1],
                [77, 9, 1, 1],
                [99, 21, 1, 1],
                [36, 24, 1, 1],
            ],
        );
    }
    for (i, r) in [3, 5, 6, 7, 8, 8, 9].into_iter().enumerate() {
        bands(tone(0xffd5b7, 0xffca92), &[[87 - r, 22 + i, 2 * r, 13 - i]]);
    }
    bands(sky, &[[77, 30, 9, 1], [91, 27, 6, 1]]);
    bands(
        tone(0xdceaf3, 0x3b4155),
        &[
            [0, 32, 29, 3],
            [0, 30, 22, 2],
            [0, 28, 17, 2],
            [6, 26, 8, 2],
            [93, 33, 19, 2],
            [98, 31, 14, 2],
            [103, 29, 9, 2],
        ],
    );

    let foam = tone(0xf9fdff, 0x748598);
    let sand = tone(0xffefcd, 0x59443c);
    bands(sand, &[[0, 35, 112, 35]]);
    bands(tone(0xb9e2ef, 0x30576f), &[[0, 35, 112, 15]]);
    bands(tone(0xcbeff0, 0x38697e), &[[0, 44, 112, 7]]);
    bands(
        tone(0xfff2ca, 0xce8963),
        &[
            [81, 35, 12, 1],
            [84, 37, 7, 1],
            [81, 39, 10, 1],
            [87, 41, 5, 1],
            [85, 44, 3, 1],
        ],
    );
    bands(
        foam,
        &[
            [4, 38, 9, 1],
            [19, 40, 4, 1],
            [28, 37, 5, 1],
            [56, 39, 5, 1],
            [100, 37, 6, 1],
            [8, 44, 12, 1],
            [23, 45, 3, 1],
            [93, 43, 8, 1],
            [105, 45, 4, 1],
        ],
    );
    for [x, y, w] in [
        [0, 47, 10],
        [10, 48, 8],
        [18, 49, 14],
        [32, 50, 29],
        [61, 49, 25],
        [86, 48, 13],
        [99, 47, 13],
    ] {
        bands(foam, &[[x, y, w, 2]]);
        bands(sand, &[[x, y + 2, w, 3]]);
    }
    bands(
        tone(0xf3cea0, 0x412e2b),
        &[
            [4, 58, 7, 1],
            [15, 63, 2, 1],
            [22, 55, 3, 1],
            [33, 65, 2, 1],
            [79, 64, 3, 1],
            [88, 57, 2, 1],
            [98, 62, 10, 1],
            [38, 58, 36, 2],
            [44, 60, 24, 1],
        ],
    );
    for [x, y] in [[7, 57], [103, 61]] {
        bands(
            tone(0x86b9a6, 0x529480),
            &[
                [x, y - 4, 2, 5],
                [x + 1, y - 6, 2, 2],
                [x - 2, y - 2, 2, 3],
                [x - 4, y - 3, 3, 2],
                [x + 2, y - 1, 2, 2],
                [x + 3, y - 2, 3, 1],
            ],
        );
        bands(
            tone(0xb7d589, 0x7ab583),
            &[
                [x - 1, y - 3, 2, 4],
                [x - 2, y - 4, 2, 1],
                [x + 2, y - 2, 2, 1],
            ],
        );
    }

    for (y, line) in CRAB.iter().enumerate() {
        let mut x = 0;
        for run in line.as_bytes().chunk_by(|a, b| a == b) {
            let left = 34 + x;
            x += run.len();
            let color = match run[0] {
                b'#' => 0xb74123,
                b's' => 0xe35728,
                b'o' => 0xff7a30,
                b'h' => 0xffb65c,
                b'w' => 0xfff1c3,
                b'X' => 0x40232a,
                b'W' => 0xffffff,
                b'p' => 0xff5344,
                _ => continue,
            };
            bands(
                color,
                &[[left, 34 + y, run.len(), 1], [78 - x, 34 + y, run.len(), 1]],
            );
        }
    }
    painter
}
