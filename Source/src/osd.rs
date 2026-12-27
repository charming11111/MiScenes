use super::*;
use std::cell::Cell;
use windows_sys::Win32::UI::HiDpi::*;
thread_local! {
    static BATTERY:Cell<Option<u8>>=const{Cell::new(None)};
    static WARNING: Cell<bool> = const { Cell::new(false) };
    static LAST_TEXT: RefCell<String> = const { RefCell::new(String::new()) };
    static PANEL:Cell<HWND>=const{Cell::new(std::ptr::null_mut())};
    static SINCE:Cell<Option<Instant>>=const{Cell::new(None)};
    static SURFACE:RefCell<Option<Surface>>=const{RefCell::new(None)};
}
thread_local! {static DURATION:Cell<u128>=const{Cell::new(1500)};}
pub(crate) fn set_duration(index: usize) {
    DURATION.set([1500, 900, 2500][index]);
}
pub(crate) fn set_battery(level: Option<u8>) {
    BATTERY.set(level.filter(|n| *n <= 100));
}
thread_local! {
 static STYLE:Cell<(usize,bool,usize)>=const{Cell::new((0,false,0))};
 static VOICE:Cell<bool>=const{Cell::new(false)};
}
pub(crate) fn style(position: usize, large: bool, alpha: usize) {
    STYLE.set((position.min(3), large, alpha.min(2)));
}
pub(crate) unsafe fn record(native: bool) {
    if !WARNING.get() {
        display(
            false,
            Some(if native {
                "Codex 听写"
            } else {
                "正在听写"
            }),
        );
    }
}
pub(crate) unsafe fn transcribe() {
    if VOICE.get() {
        display(false, Some("正在转写"));
    }
}
pub(crate) unsafe fn finish_voice() {
    if VOICE.replace(false) {
        let h = PANEL.get();
        if !h.is_null() {
            KillTimer(h, 1);
            ShowWindow(h, SW_HIDE);
        }
        SURFACE.with_borrow_mut(|s| *s = None);
    }
}
fn opacity(ms: u128) -> u8 {
    let duration = if VOICE.get() { 60000 } else { DURATION.get() };
    (duration.saturating_sub(ms).min(200) * 255 / 200) as u8
}
struct Wave {
    bits: *mut u32,
    base: Vec<u32>,
    scale: f32,
    tone: u32,
    end: u32,
}
struct Surface {
    wave: Option<Wave>,
    dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    size: SIZE,
    pos: POINT,
}
impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bmp);
            DeleteDC(self.dc);
        }
    }
}
fn cover(x: f32, y: f32, hx: f32, hy: f32, r: f32) -> f32 {
    let a = x.abs() - hx + r;
    let b = y.abs() - hy + r;
    (r + 0.5 - a.max(0.).hypot(b.max(0.)) - a.max(b).min(0.)).clamp(0., 1.)
}
impl Surface {
    unsafe fn new(on: bool, notice: Option<&str>, dpi: u32, area: RECT) -> Option<Self> {
        let (placement, large, alpha) = STYLE.get();
        let scale = dpi as f32 / 96.;
        let px = |n: f32| (n * scale).round() as i32;
        let title = notice.unwrap_or(if on {
            "鼠标模式 · 开"
        } else {
            "鼠标模式 · 关"
        });
        let detail = match title {
            "Codex 听写" => "松开结束听写",
            "正在听写" => "松开转写",
            "正在转写" => "等待识别结果",
            _ => "",
        };
        let wave = !detail.is_empty();
        let warning = WARNING.get()
            || [
                "失败",
                "未能",
                "未生成",
                "未开始",
                "错误",
                "异常",
                "超时",
                "请先",
                "无法",
            ]
            .iter()
            .any(|s| title.contains(s));
        let (tone, end) = if warning {
            (0xffc16f, 0xff8078)
        } else if wave && title != "正在转写" {
            (0x69f6d5, 0x73aaff)
        } else {
            (0x91daff, 0xbb91ff)
        };
        let icon = if warning {
            "\u{e7ba}"
        } else if wave {
            "\u{e720}"
        } else if notice.is_none() {
            "\u{e962}"
        } else {
            "\u{e946}"
        };
        let font_size = if large { 15. } else { 13. };
        let battery = BATTERY.get().filter(|_| !wave && !warning);
        let pad = if wave {
            110.
        } else if battery.is_some() {
            136.
        } else {
            64.
        };
        let metrics = CreateCompatibleDC(nil());
        if metrics.is_null() {
            return None;
        }
        let measure = |s: &str, size: f32, weight: i32| {
            let font = CreateFontW(
                -px(size),
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                1,
                0,
                0,
                4,
                0,
                w("Microsoft YaHei UI").as_ptr(),
            );
            let old = SelectObject(metrics, font);
            let mut bounds: RECT = zeroed();
            DrawTextW(
                metrics,
                w(s).as_mut_ptr(),
                -1,
                &mut bounds,
                DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX,
            );
            SelectObject(metrics, old);
            DeleteObject(font);
            bounds.right as f32 / scale
        };
        let measured = measure(title, font_size, if wave { 600 } else { 500 });
        let subtitle = measure(detail, font_size - 2., 400);
        DeleteDC(metrics);
        let logical = (pad + measured.max(subtitle) + 8.).max(144.);
        let width = px(logical).min((area.right - area.left - px(32.)).max(0));
        if width < px(pad + 20.) {
            return None;
        }
        let text_width = width - px(pad);
        let height = px(if wave {
            if large {
                56.
            } else {
                46.
            }
        } else if large {
            52.
        } else {
            40.
        });
        let size = SIZE {
            cx: width,
            cy: height,
        };
        let pos = POINT {
            x: match placement {
                1 => area.left + px(14.),
                2 => area.right - width - px(14.),
                _ => area.left + (area.right - area.left - width) / 2,
            },
            y: if placement == 3 {
                area.bottom - height - px(14.)
            } else {
                area.top + px(12.)
            },
        };
        let dc = CreateCompatibleDC(nil());
        if dc.is_null() {
            return None;
        }
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = width;
        info.bmiHeader.biHeight = -height;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biPlanes = 1;
        let mut bits = nil();
        let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, nil(), 0);
        if bmp.is_null() {
            DeleteDC(dc);
            return None;
        }
        let old = SelectObject(dc, bmp);
        let mut surface = Self {
            wave: None,
            dc,
            bmp,
            old,
            size,
            pos,
        };
        // Draw a grayscale coverage mask before compositing the translucent background.
        PatBlt(dc, 0, 0, width, height, BLACKNESS);
        SetBkMode(dc, TRANSPARENT as i32);
        SetTextColor(dc, 0xffffff);
        let label = |s: &str,
                     face: &str,
                     sz: f32,
                     x: i32,
                     right: i32,
                     top: i32,
                     bottom: i32,
                     bold: bool,
                     center: bool,
                     wrap: bool| {
            let font = CreateFontW(
                -px(sz),
                0,
                0,
                0,
                if bold {
                    600
                } else if !wave {
                    500
                } else {
                    400
                },
                0,
                0,
                0,
                1,
                0,
                0,
                4,
                0,
                w(face).as_ptr(),
            );
            let prev = SelectObject(dc, font);
            let mut r = RECT {
                left: x,
                right,
                top,
                bottom,
            };
            let flags = DT_NOPREFIX
                | DT_END_ELLIPSIS
                | if wrap {
                    DT_WORDBREAK
                } else {
                    DT_SINGLELINE | DT_VCENTER
                }
                | if center { DT_CENTER } else { DT_LEFT };
            DrawTextW(dc, w(s).as_mut_ptr(), -1, &mut r, flags);
            SelectObject(dc, prev);
            DeleteObject(font);
        };
        label(
            icon,
            "Segoe MDL2 Assets",
            14.,
            px(10.),
            px(36.),
            0,
            height,
            false,
            true,
            false,
        );
        label(
            title,
            "Microsoft YaHei UI",
            font_size,
            px(46.),
            px(46.) + text_width,
            if wave { px(4.) } else { 0 },
            if wave { height / 2 + px(1.) } else { height },
            wave,
            !wave,
            false,
        );
        if wave {
            label(
                detail,
                "Microsoft YaHei UI",
                font_size - 2.,
                px(46.),
                px(46.) + text_width,
                height / 2 + px(1.),
                height - px(4.),
                false,
                false,
                false,
            );
        }
        if let Some(n) = battery {
            label(
                &format!("{n}%"),
                "Segoe UI",
                12.,
                width - px(54.),
                width - px(10.),
                0,
                height,
                true,
                true,
                false,
            );
        }
        GdiFlush();
        let pixels = std::slice::from_raw_parts_mut(bits as *mut u32, (width * height) as usize);
        let hw = width as f32 / 2.;
        let hh = height as f32 / 2.;
        let opacity = [0.88, 0.74, 1.][alpha];
        for (i, p) in pixels.iter_mut().enumerate() {
            let x = (i as i32 % width) as f32 + 0.5;
            let y = (i as i32 / width) as f32 + 0.5;
            let mask = (*p & 255) as f32 / 255.;
            let shape = |inset: f32| {
                cover(
                    x - hw,
                    y - hh,
                    hw - inset,
                    hh - inset,
                    (hh.min(22. * scale) - inset).max(0.),
                )
            };
            let outer = shape(0.1 * scale);
            let edge = outer - shape(1.1 * scale);
            let t = x / (hw * 2.);
            let gradient = |a, b, c| {
                if t < 0.5 {
                    mix(a, b, t * 2.)
                } else {
                    mix(b, c, t * 2. - 1.)
                }
            };
            let mut rgb = gradient(0x162033, 0x090e1b, 0x161830);
            for (cx, col) in [(24. * scale, tone), (2. * hw - 10. * scale, end)] {
                rgb = mix(rgb, col, 0.23 * (1. - (x - cx).hypot(y) / (82. * scale)));
            }
            let d = (x - 23. * scale).hypot(y - hh);
            rgb = mix(
                rgb,
                tone,
                0.12 * (14. * scale - d).clamp(0., 1.)
                    + 0.4 * (1. - (d - 14. * scale).abs()).max(0.),
            );
            rgb = mix(
                rgb,
                gradient(tone, 0xffffff, end),
                edge * (0.16 + 1.28 * (t - 0.5).abs()),
            );
            if let Some(n) = battery {
                let bx = x - 2. * hw + 69. * scale;
                let by = y - hh;
                let hue = match n {
                    0..=20 => 0xff8078,
                    21..=79 => 0xffcb70,
                    _ => 0x69f6d5,
                };
                let shape =
                    |x: f32, w: f32, h: f32, r: f32| cover(x, by, w * scale, h * scale, r * scale);
                let rim = shape(bx, 12., 6.6, 3.) - shape(bx, 10.7, 5.3, 1.8);
                let tip = shape(bx - 14. * scale, 0.95, 2.7, 0.9);
                let width = 9.2 * scale * n as f32 / 100.;
                let fill = if n == 0 {
                    0.
                } else {
                    cover(
                        bx + 9.2 * scale - width,
                        by,
                        width,
                        3.9 * scale,
                        width.min(1.3 * scale),
                    )
                };
                rgb = mix(rgb, hue, rim.max(tip).max(fill));
            }
            let ink = if x < 40. * scale {
                tone
            } else if wave && y > hh {
                0xd4dfee
            } else if battery.is_some() && x > 2. * hw - 55. * scale {
                match battery.unwrap_or(100) {
                    0..=20 => 0xff8078,
                    21..=79 => 0xffcb70,
                    _ => 0x69f6d5,
                }
            } else {
                0xf4f7ff
            };
            let a = outer * (opacity + (1. - opacity) * mask);
            *p = ((a * 255.).round() as u32) << 24 | mix(0, mix(rgb, ink, mask), a);
        }
        if wave {
            surface.wave = Some(Wave {
                bits: bits.cast(),
                base: pixels.to_vec(),
                scale,
                tone,
                end,
            });
            surface.animate(0.);
        }
        #[cfg(test)]
        if dpi == 144 && placement == 0 && !large && alpha == 0 {
            let _ = std::fs::write(
                format!(".build/hud-{}-{}-{}.bgra", wave, width, height),
                std::slice::from_raw_parts(bits.cast::<u8>(), (width * height * 4) as usize),
            );
        }
        Some(surface)
    }
    unsafe fn animate(&self, phase: f32) {
        let Some(w) = &self.wave else { return };
        let width = self.size.cx as usize;
        GdiFlush();
        let pixels = std::slice::from_raw_parts_mut(w.bits, w.base.len());
        let s = w.scale;
        for i in 0..11 {
            let f = i as f32 / 10.;
            let amp = 4.
                + (f * std::f32::consts::PI).sin() * (8. + 7. * (phase + i as f32 * 1.4).sin())
                + 3. * (phase * 0.75 + i as f32).cos().abs();
            let cx = width as f32 - (54.85 - i as f32 * 4.) * s;
            let ink = mix(w.tone, w.end, f);
            let cy = self.size.cy as f32 / 2.;
            for y in (cy - 13. * s) as usize..(cy + 13. * s) as usize {
                for x in (cx - 1.9 * s).floor() as usize..(cx + 1.9 * s).ceil() as usize {
                    let k = y * width + x;
                    let a = cover(
                        x as f32 + 0.5 - cx,
                        y as f32 + 0.5 - cy,
                        1.15 * s,
                        amp * s / 2.,
                        1.15 * s,
                    );
                    let bg = w.base[k];
                    pixels[k] = mix(bg, ink, a)
                        | (((bg >> 24) as f32 + (255 - (bg >> 24)) as f32 * a).round() as u32)
                            << 24;
                }
            }
        }
    }
    unsafe fn present(&self, h: HWND, alpha: u8) -> bool {
        let blend = BLENDFUNCTION {
            BlendOp: 0,
            BlendFlags: 0,
            SourceConstantAlpha: alpha,
            AlphaFormat: 1,
        };
        UpdateLayeredWindow(
            h,
            nil(),
            &self.pos,
            &self.size,
            self.dc,
            &POINT { x: 0, y: 0 },
            0,
            &blend,
            ULW_ALPHA,
        ) != 0
    }
}
unsafe extern "system" fn panel_proc(h: HWND, m: u32, a: usize, b: isize) -> isize {
    match m {
        WM_NCHITTEST => HTTRANSPARENT as isize,
        WM_MOUSEACTIVATE => MA_NOACTIVATE as isize,
        WM_TIMER if a == 1 => {
            let elapsed = SINCE.get().map_or(2500, |t| t.elapsed().as_millis());
            if WARNING.get() && elapsed < 1250 {
                return 0;
            }
            WARNING.set(false);
            let alpha = opacity(elapsed);
            if alpha == 0 {
                VOICE.set(false);
                KillTimer(h, 1);
                ShowWindow(h, SW_HIDE);
                SURFACE.with_borrow_mut(|v| *v = None);
            } else if alpha < 255 || VOICE.get() {
                SURFACE.with_borrow(|v| {
                    if let Some(s) = v {
                        s.animate(elapsed as f32 * 0.00528);
                        s.present(h, alpha);
                    }
                });
            }
            0
        }
        _ => DefWindowProcW(h, m, a, b),
    }
}
pub(crate) unsafe fn show(on: bool) {
    if WARNING.get() {
        return;
    }
    LAST_TEXT.with_borrow_mut(String::clear);
    display(on, None);
}
pub(crate) unsafe fn notice(text: &str) {
    if WARNING.get() {
        return;
    }
    if LAST_TEXT.with_borrow(|s| s == text)
        && SINCE
            .get()
            .is_some_and(|t| t.elapsed().as_millis() < DURATION.get())
        && SURFACE.with_borrow(Option::is_some)
    {
        return;
    }
    LAST_TEXT.with_borrow_mut(|s| text.clone_into(s));
    display(false, Some(text));
}
pub(crate) unsafe fn lock_warning() {
    WARNING.set(true);
    LAST_TEXT.with_borrow_mut(String::clear);
    display(false, Some("即将锁屏，松开取消"));
}
pub(crate) unsafe fn clear_warning() {
    if !WARNING.replace(false) {
        return;
    }
    let h = PANEL.get();
    if !h.is_null() {
        KillTimer(h, 1);
        ShowWindow(h, SW_HIDE);
        SURFACE.with_borrow_mut(|v| *v = None);
    }
}
unsafe fn display(on: bool, notice: Option<&str>) {
    let prev = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    show_at_scale(on, notice);
    if !prev.is_null() {
        SetThreadDpiAwarenessContext(prev);
    }
}
unsafe fn show_at_scale(on: bool, notice: Option<&str>) {
    let mut h = PANEL.get();
    if h.is_null() {
        let cls = w("MiScenesModeOSD");
        let inst = GetModuleHandleW(nil());
        let wc = WNDCLASSW {
            lpfnWndProc: Some(panel_proc),
            hInstance: inst,
            lpszClassName: cls.as_ptr(),
            ..zeroed()
        };
        RegisterClassW(&wc);
        h = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT,
            cls.as_ptr(),
            nil(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            nil(),
            nil(),
            inst,
            nil(),
        );
        if h.is_null() {
            return;
        }
        PANEL.set(h);
    }
    let mon = MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTONEAREST);
    let mut mi: MONITORINFO = zeroed();
    mi.cbSize = size_of::<MONITORINFO>() as u32;
    if GetMonitorInfoW(mon, &mut mi) == 0 {
        return;
    }
    let (mut dx, mut dy) = (96, 96);
    GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
    let Some(s) = Surface::new(on, notice, dx.clamp(96, 768), mi.rcWork) else {
        return;
    };
    if !s.present(h, 255) {
        return;
    }
    VOICE.set(s.wave.is_some());
    SURFACE.with_borrow_mut(|v| *v = Some(s));
    SINCE.set(Some(Instant::now()));
    SetWindowLongPtrW(h, GWLP_USERDATA, on as isize);
    ShowWindow(h, SW_SHOWNOACTIVATE);
    if SetTimer(h, 1, if VOICE.get() { 42 } else { 25 }, None) == 0 {
        ShowWindow(h, SW_HIDE);
    }
}
#[test]
fn render_osd() {
    set_battery(Some(80));
    assert_eq!(opacity(0), 255);
    assert_eq!(opacity(1400), 127);
    assert_eq!(opacity(1500), 0);
    let area = RECT {
        left: -1920,
        top: 20,
        right: 0,
        bottom: 1080,
    };
    for pos in 0..4 {
        for large in [true, false] {
            for alpha in 0..3 {
                style(pos, large, alpha);
                for dpi in [96, 120, 144, 192] {
                    for text in [
                        None,
                        Some("场景 · 视频全屏"),
                        Some("正在听写"),
                        Some("未收到完整音频 · 请重新按住话筒"),
                        Some("请先聚焦可编辑文本框，并松开快捷键"),
                    ] {
                        let s = unsafe { Surface::new(true, text, dpi, area) }.unwrap();
                        if s.wave.is_none() {
                            assert_eq!(
                                s.size.cy,
                                ((if large { 52.0 } else { 40.0 }) * dpi as f32 / 96.).round()
                                    as i32
                            );
                        }
                        assert!(s.pos.x >= area.left && s.pos.x + s.size.cx <= area.right);
                        assert!(s.pos.y >= area.top && s.pos.y + s.size.cy <= area.bottom);
                        assert_eq!(
                            s.pos.y,
                            if pos == 3 {
                                area.bottom - s.size.cy - (14. * dpi as f32 / 96.).round() as i32
                            } else {
                                area.top + (12. * dpi as f32 / 96.).round() as i32
                            }
                        );
                        unsafe {
                            s.animate(1.5);
                        }
                    }
                }
            }
        }
    }
    for n in [None, Some(0), Some(20), Some(80), Some(100), Some(101)] {
        set_battery(n);
        assert_eq!(BATTERY.get(), n.filter(|n| *n <= 100));
    }
}
#[test]
#[ignore]
fn preview_notice() {
    unsafe {
        let fg = GetForegroundWindow();
        let binding = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap())
            .join("Programs/MiScenes/App/remote.json");
        set_battery(crate::battery::level(&binding));
        notice("操作提示预览");
        let shown = SINCE.get();
        notice("操作提示预览");
        assert_eq!(shown, SINCE.get());
        WARNING.set(true);
        notice("不应显示");
        show(true);
        assert_eq!(shown, SINCE.get());
        WARNING.set(false);
        assert_ne!(IsWindowVisible(PANEL.get()), 0);
        assert_eq!(fg, GetForegroundWindow());
        let start = Instant::now();
        let mut m: MSG = zeroed();
        while start.elapsed().as_millis() < 1800 {
            while PeekMessageW(&mut m, nil(), 0, 0, PM_REMOVE) != 0 {
                DispatchMessageW(&m);
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(IsWindowVisible(PANEL.get()), 0);
        record(false);
        assert!(VOICE.get());
        transcribe();
        assert!(VOICE.get());
        assert_eq!(fg, GetForegroundWindow());
        finish_voice();
        assert_eq!(IsWindowVisible(PANEL.get()), 0);
        DestroyWindow(PANEL.get());
    }
}
