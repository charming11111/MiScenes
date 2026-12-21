use super::*;
// Front elevation. Coordinates are in logical client pixels.
const X: i32 = 343;
const RING: i32 = 230;
const KEYS: [(i32, i32, i32, &str); 8] = [
    (5, 0, 166, "@\u{e720}"),
    (6, -36, 291, "@\u{e80f}"),
    (7, 0, 291, "@\u{e72b}"),
    (8, 36, 291, "@\u{e700}"),
    (9, 0, 328, "@\u{e710}"),
    (10, 0, 361, "@\u{e738}"),
    (11, 0, 136, "@\u{e7e8}"),
    (4, 0, RING, ""),
];
pub(super) fn hit(x: i32, y: i32) -> Option<usize> {
    let dx = x - X;
    let dy = y - RING;
    if dx.abs() > 65 || !(109..=392).contains(&y) {
        return None;
    }
    let d = dx * dx + dy * dy;
    if d <= 49 * 49 {
        return Some(if d <= 20 * 20 {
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
    if dx.abs() <= 17 && (311..=379).contains(&y) {
        return Some(if y < 345 { 9 } else { 10 });
    }
    KEYS.iter().find_map(|&(k, cx, cy, _)| {
        ((dx - cx).pow(2) + (y - cy).pow(2) <= 15 * 15).then_some(k as usize)
    })
}
const W: i32 = 226;
const H: i32 = 422;
const TOP: i32 = 86;
fn rounded(x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 {
    let a = x.abs() - w + r;
    let b = y.abs() - h + r;
    a.max(0.).hypot(b.max(0.)) + a.max(b).min(0.) - r
}
fn shade(x: f32, y: f32, dark: bool) -> u32 {
    let dy = y - 299.;
    let body = rounded(x, dy, 61., 196., 16.);
    let grad = |value: f32| {
        let a = value.clamp(0., 241.) as u32;
        (a << 16) | ((a + 2) << 8) | (a + 5)
    };
    if body > 0. {
        let edge = rounded(x, y - 297., 113., 211., 20.);
        if edge > 0. {
            return if dark { 0x0c101c } else { BG };
        }
        let shadow = rounded(x - 2., dy - 6., 61., 196., 16.).max(0.);
        let glow = (-(x / 103.).powi(2) - ((y - 230.) / 144.).powi(2)).exp();
        let mut c = if dark {
            mix(0x10172d, 0x334eb4, glow)
        } else {
            mix(0xe1e9ff, 0x95b5ff, glow)
        };
        let top = (-(x + 80.).powi(2) / 10700. - (y - 87.).powi(2) / 24000.).exp();
        c = mix(c, if dark { 0x394699 } else { 0xbdaaff }, 0.6 * top);
        let cyan = (-(x - 112.).powi(2) / 9300. - (y - 348.).powi(2) / 17400.).exp();
        c = mix(c, if dark { 0x075688 } else { 0x86e6f9 }, 0.7 * cyan);
        let dy = y - 230.;
        let radius = x.hypot(dy);
        let arc = (radius - 81.)
            .abs()
            .min((radius - 104.).abs())
            .min((radius - 130.).abs());
        if arc < 0.5 {
            c = mix(c, if dark { 0xa2c7ff } else { 0xffffff }, 0.24);
        }
        let gx = (x + 7.).rem_euclid(14.) - 7.;
        let gy = (dy + 7.).rem_euclid(14.) - 7.;
        if gx * gx + gy * gy < 0.75 {
            c = mix(c, if dark { 0x82b4ff } else { 0x506eca }, 0.34);
        }
        // Fine wave lines sweep around the device.
        let t = (y - 406. + (x * 0.019).sin() * 40.) / (4. + 1.8 * (x * 0.025).sin());
        if t.abs() < 14. && (t - t.round()).abs() < 0.09 {
            c = mix(
                c,
                if dark { 0x6fabff } else { 0xffffff },
                0.35 * (1. - t.abs() / 14.),
            );
        }
        c = mix(c, 0x04091a, (-shadow * 0.127).exp() * 0.72);
        if edge > -1.0 {
            c = mix(c, 0x94bfff, 0.22);
        }
        return c;
    }
    if body > -1.4 {
        return mix(0x3a4563, 0x93b9ff, 0.62 * ((y - 220.) / 85.).cos().max(0.));
    }
    let light = 1. - (x + 61.) / 122.;
    let mut v = 23. + light * 13. + (1. - (dy / 196.).abs()) * 2.;
    if body > -0.8 {
        v = 11.
    } else if body > -2.4 {
        v += light * 19. + if dy < -180. { 13. } else { 0. }
    } else if body > -3.5 {
        v -= 5.
    }
    let r = x.hypot(y - RING as f32);
    if r < 47. {
        let b = (47. - r).min((r - 19.).abs());
        v = if b < 0.9 {
            9.
        } else if b < 1.7 {
            if y < 230. {
                62.
            } else {
                22.
            }
        } else {
            32. + light * 11. + (230. - y) * 0.07
        };
        if r < 18. {
            v = 32. + light * 10. + (230. - y) * 0.16;
        }
    }
    let mut d = rounded(x, y - 344.5, 14., 32., 14.);
    for &(k, cx, cy, _) in &KEYS {
        if matches!(k, 4 | 9 | 10) {
            continue;
        }
        let a = x - cx as f32;
        let b = y - cy as f32;
        if a.abs() < 15. && b.abs() < 15. {
            d = d.min(a.hypot(b) - 13.2);
        }
    }
    if d <= 0. {
        v = if d > -0.95 {
            9.
        } else if d > -1.7 {
            if x < 0. {
                57.
            } else {
                36.
            }
        } else {
            37. + light * 10. - d * 0.18
        }
    }
    grad(v)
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
        for k in 0..4 {
            let selected = v.key == k;
            let hover = v.hover == 200 + k;
            if !selected && !hover && !(v.test && v.seen & (1 << k) != 0) {
                continue;
            }
            let col = if selected {
                BLUE
            } else if hover {
                0x49679d
            } else {
                0x108465
            };
            let brush = CreateSolidBrush(color(col));
            let old = SelectObject(self.dc, brush);
            let mut points = [POINT { x: 0, y: 0 }; 66];
            for (i, p) in points.iter_mut().enumerate() {
                let a =
                    [-90., 90., 180., 0.][k] + (if i < 33 { i } else { 65 - i }) as f32 * 2.5 - 40.;
                let len = if i < 33 { 45. } else { 21. };
                p.x = X + (a.to_radians().cos() * len).round() as i32;
                p.y = RING + (a.to_radians().sin() * len).round() as i32;
            }
            Polygon(self.dc, points.as_ptr(), 66);
            SelectObject(self.dc, old);
            DeleteObject(brush);
        }
        for &(i, dx, y, s) in &KEYS {
            let k = i as usize;
            let active = v.key == k;
            let hover = v.hover == 200 + k;
            let seen = v.test && v.seen & (1 << k) != 0;
            let r = if i == 4 { 17 } else { 12 };
            if i == 4 && active {
                self.rect([X - 20, y - 20, 40, 40], 20, 0x223782);
                self.rect([X - 18, y - 18, 36, 36], 18, 0x8fb6ff);
            }
            if active || hover || seen {
                self.rect(
                    [X + dx - r, y - r, r * 2, r * 2],
                    r,
                    if active {
                        BLUE
                    } else if hover {
                        0x49679d
                    } else {
                        0x108465
                    },
                );
            }
            if !s.is_empty() {
                self.label(
                    [X + dx - 12, y - 12, 24, 24],
                    s,
                    if i == 5 { 15 } else { 14 },
                    false,
                    if active {
                        WHITE
                    } else if i == 11 {
                        0xe67954
                    } else {
                        0xcbcfd4
                    },
                    true,
                );
            }
        }
        // Recessed lower wordmark.
        let ink = 0x101214;
        self.rect([X - 11, 454, 16, 12], 3, ink);
        self.rect([X - 11, 458, 16, 8], 0, ink);
        self.rect([X - 8, 457, 10, 10], 1, 0x1e2124);
        self.rect([X - 5, 459, 3, 7], 0, ink);
        self.rect([X + 7, 454, 4, 12], 0, ink);
    }
}
#[test]
fn key_regions() {
    for (i, x, y) in [
        (0, 343, 196),
        (1, 343, 263),
        (2, 309, 230),
        (3, 378, 230),
        (4, 343, 230),
        (5, 343, 166),
        (6, 307, 291),
        (7, 343, 291),
        (8, 379, 291),
        (9, 343, 328),
        (10, 343, 361),
        (11, 343, 136),
    ] {
        assert_eq!(hit(x, y), Some(i));
    }
    assert_eq!(hit(343, 461), None);
    assert_eq!(hit(100, 230), None);
}
