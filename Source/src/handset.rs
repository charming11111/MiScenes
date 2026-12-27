use super::*;
// Front elevation. Coordinates are in logical client pixels.
const X: i32 = 317;
const RING: i32 = 232;
// Mac layout scaled from a 134 x 454 logical-point handset. Keep Windows key IDs.
const KEYS: [(usize, i32, i32, i32, &str); 12] = [
    (0, 0, 192, 13, "@\u{e70e}"),
    (1, 0, 272, 13, "@\u{e70d}"),
    (2, -40, 232, 13, "@\u{e76b}"),
    (3, 40, 232, 13, "@\u{e76c}"),
    (4, 0, 232, 22, "OK"),
    (5, 0, 153, 16, "@\u{e720}"),
    (6, -39, 312, 15, "@\u{e80f}"),
    (7, 0, 312, 15, "@\u{e72b}"),
    (8, 39, 312, 15, "@\u{e700}"),
    (9, 0, 362, 15, "@\u{e710}"),
    (10, 0, 404, 15, "@\u{e738}"),
    (11, 0, 116, 14, "@\u{e7e8}"),
];
pub(super) fn hit(x: i32, y: i32) -> Option<usize> {
    let dx = x - X;
    let dy = y - RING;
    if dx.abs() > 65 || !(90..=430).contains(&y) {
        return None;
    }
    let d = dx * dx + dy * dy;
    if d <= 56 * 56 {
        return Some(if d <= 24 * 24 {
            4
        } else if dx.abs() > dy.abs() {
            if dx < 0 {
                2
            } else {
                3
            }
        } else if dy < 0 {
            0
        } else {
            1
        });
    }
    if dx.abs() <= 17 && (343..=423).contains(&y) {
        return Some(if y < 383 { 9 } else { 10 });
    }
    KEYS.iter().find_map(|&(key, x, y0, r, _)| {
        ((dx - x).pow(2) + (y - y0).pow(2) <= (r + 1).pow(2)).then_some(key)
    })
}
const W: i32 = 236;
const H: i32 = 476;
const TOP: i32 = 76;
fn shade(x: f32, y: f32, dark: bool) -> u32 {
    let dx = (x.abs() - 104.).max(0.);
    let dy = ((y - 314.).abs() - 224.).max(0.);
    if dx * dx + dy * dy > 196. {
        return if dark { 0x101420 } else { BG };
    }
    let t = ((y - 76.) / 476. + x / 1500.).clamp(0., 1.);
    let base = if dark {
        mix(0x1a2142, 0x103047, t)
    } else {
        mix(0xe4eaff, 0xcde8f2, t)
    };
    let radius = x.hypot(y - 252.);
    mix(
        base,
        0xffffff,
        if radius > 14. && radius < 238. && ((radius + 14.) % 28. - 14.).abs() < 0.5 {
            0.13
        } else {
            0.
        },
    )
}
const SCALE: i32 = 3;
fn make_face(dark: bool) -> Vec<u32> {
    (0..W * H * SCALE * SCALE)
        .map(|n| {
            let x = ((n % (W * SCALE)) as f32 + 0.5) / SCALE as f32 - W as f32 / 2.;
            let y = ((n / (W * SCALE)) as f32 + 0.5) / SCALE as f32 + TOP as f32;
            shade(x, y, dark)
        })
        .collect()
}
thread_local! {static FACE:Vec<u32>=make_face(false);static DARK_FACE:Vec<u32>=make_face(true);}
impl Canvas {
    pub(super) unsafe fn remote(&self, v: &mut View) {
        v.remote = true;
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = W * SCALE;
        info.bmiHeader.biHeight = -H * SCALE;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        (if DARK.get() { &DARK_FACE } else { &FACE }).with(|buf| {
            StretchDIBits(
                self.dc,
                X - W / 2,
                TOP,
                W,
                H,
                0,
                0,
                W * SCALE,
                H * SCALE,
                buf.as_ptr().cast(),
                &info,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
        });
        self.rect([X - 64, 91, 128, 426], 21, 0x181b23);
        for (r, col) in [(56, 0x0f1117), (54, 0x2c303b), (26, 0x12151b)] {
            self.rect([X - r, RING - r, r * 2, r * 2], r, col);
        }
        self.rect([X - 17, 343, 34, 80], 17, 0x303540);
        for (k, dx, y, r, s) in KEYS {
            let active = v.key == k;
            let col = if active {
                BLUE
            } else if v.hover == 200 + k {
                0x4b5677
            } else if v.test && v.seen & (1 << k) != 0 {
                0x108465
            } else if k < 4 {
                0x252933
            } else {
                0x353a45
            };
            self.rect([X + dx - r, y - r, 2 * r, 2 * r], r, col);
            self.label(
                [X + dx - r, y - r, 2 * r, 2 * r],
                s,
                if k == 4 {
                    12
                } else if k < 4 {
                    13
                } else {
                    15
                },
                k == 4,
                if k == 11 && !active { 0xff9360 } else { WHITE },
                true,
            );
        }
        self.label(
            [205, 522, 224, 25],
            if v.test {
                "请按遥控器按键"
            } else if v.learn {
                "请按下要学习的按键"
            } else if v.mouse {
                "鼠标模式"
            } else {
                "点击按键编辑映射"
            },
            12,
            false,
            INK,
            true,
        );
    }
}
#[test]
fn key_regions() {
    for (i, x, y, _, _) in KEYS {
        assert_eq!(hit(X + x, y), Some(i));
    }
    assert_eq!(hit(317, 232), Some(4));
    assert_eq!(hit(278, 312), Some(6));
    assert_eq!(hit(317, 312), Some(7));
    assert_eq!(hit(343, 461), None);
    assert_eq!(hit(100, 230), None);
}
