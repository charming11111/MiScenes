use super::*;
use std::cell::Cell;
use windows_sys::Win32::{System::Registry::*, UI::HiDpi::*};
thread_local! {
    static PANEL:Cell<HWND>=const{Cell::new(std::ptr::null_mut())};
    static SINCE:Cell<Option<Instant>>=const{Cell::new(None)};
    static SURFACE:RefCell<Option<Surface>>=const{RefCell::new(None)};
}
thread_local! {static DURATION:Cell<u128>=const{Cell::new(1500)};}
pub(crate) fn set_duration(index: usize) {
    DURATION.set([1500, 900, 2500][index]);
}
fn opacity(ms: u128) -> u8 {
    (DURATION.get().saturating_sub(ms).min(200) * 255 / 200) as u8
}
unsafe fn light_theme() -> bool {
    let mut light = 0u32;
    RegGetValueW(
        HKEY_CURRENT_USER,
        w(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize").as_ptr(),
        w("SystemUsesLightTheme").as_ptr(),
        RRF_RT_REG_DWORD,
        nil(),
        (&mut light as *mut u32).cast(),
        &mut 4,
    );
    light != 0
}
struct Surface {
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
    unsafe fn new(on: bool, notice: Option<&str>, dpi: u32, area: RECT, light: bool) -> Option<Self> {
        let scale = dpi as f32 / 120.;
        let px = |v: f32| (v * scale).round() as i32;
        let (width, height) = (px(240.), px(60.));
        let size = SIZE {
            cx: width,
            cy: height,
        };
        let pos = POINT {
            x: area.left + (area.right - area.left - width) / 2,
            y: area.bottom - height - px(16.),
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
        let surface = Self {
            dc,
            bmp,
            old,
            size,
            pos,
        };
        let bg = if light { 0xf3f3f3 } else { 0x2c2c2c };
        let bar = match (light, on) {
            (true, true) => 0x0067c0,
            (false, true) => 0x4cc2ff,
            (true, false) => 0x898989,
            _ => 0x9f9f9f,
        };
        let brush = CreateSolidBrush(color(bg));
        FillRect(
            dc,
            &RECT {
                left: 0,
                top: 0,
                right: width,
                bottom: height,
            },
            brush,
        );
        DeleteObject(brush);
        SetBkMode(dc, TRANSPARENT as i32);
        SetTextColor(dc, if light { 0x1a1a1a } else { 0xffffff });
        let parts = if let Some(message) = notice {
            [("Segoe Fluent Icons", "\u{e946}", 18., 14., 24.),
             ("Microsoft YaHei UI", message, 16., 39., 189.),
             ("", "", 0., 0., 0.)]
        } else { [
            ("Segoe Fluent Icons", "\u{e962}", 18., 14., 24.),
            ("Microsoft YaHei UI", "鼠标模式", 17., 43., 78.),
            (
                "Microsoft YaHei UI",
                if on { "开" } else { "关" },
                16.,
                132.,
                28.,
            ),
        ] };
        for (face, txt, sz, x, wide) in parts {
            if txt.is_empty() {continue}
            let font = CreateFontW(
                -px(sz),
                0,
                0,
                0,
                400,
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
            let mut rect = RECT {
                left: px(x),
                right: px(x + wide),
                top: 0,
                bottom: height,
            };
            DrawTextW(
                dc,
                w(txt).as_mut_ptr(),
                -1,
                &mut rect,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS,
            );
            SelectObject(dc, prev);
            DeleteObject(font);
        }
        GdiFlush();
        let pixels = std::slice::from_raw_parts_mut(bits as *mut u8, (width * height * 4) as usize);
        for (i, p) in pixels.chunks_exact_mut(4).enumerate() {
            let x = (i as i32 % width) as f32 + 0.5;
            let y = (i as i32 / width) as f32 + 0.5;
            let alpha = cover(
                x - width as f32 * 0.5,
                y - height as f32 * 0.5,
                width as f32 * 0.5,
                height as f32 * 0.5,
                10. * scale,
            );

            if notice.is_some(){
                for channel in &mut p[..3]{*channel=(*channel as f32*alpha).round() as u8;}
                p[3]=(alpha*255.).round() as u8;
                continue;
            }
            let (tx, ty) = (x - 196. * scale, y - 30. * scale);
            let track = cover(tx, ty, 26. * scale, 12.5 * scale, 12.5 * scale);
            let inside = if on {
                0.
            } else {
                cover(tx, ty, 24.75 * scale, 11.25 * scale, 11.25 * scale)
            };
            let knob = cover(
                tx - (if on { 13.5 } else { -13.5 }) * scale,
                ty,
                7.5 * scale,
                7.5 * scale,
                7.5 * scale,
            );
            let ink = match (light, on) {
                (false, true) => 0.,
                (true, true) => 255.,
                (false, false) => 210.,
                (true, false) => 82.,
            };
            for c in 0..3 {
                let v = ((bar >> (8 * c)) & 255) as f32;
                let fill = track - inside;
                let base = p[c] as f32 * (1. - fill) + v * fill;
                p[c] = ((base * (1. - knob) + ink * knob) * alpha).round() as u8;
            }
            p[3] = (alpha * 255.).round() as u8;
        }
        #[cfg(test)]
        if dpi == 120 && !light && notice.is_none() {
            std::fs::create_dir_all(".build").unwrap();
            std::fs::write(format!(".build/osd-{on}.bgra"), pixels).unwrap();
        }
        Some(surface)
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
            let alpha = opacity(SINCE.get().map_or(2500, |t| t.elapsed().as_millis()));
            if alpha == 0 {
                KillTimer(h, 1);
                ShowWindow(h, SW_HIDE);
                SURFACE.with_borrow_mut(|v| *v = None);
            } else if alpha < 255 {
                SURFACE.with_borrow(|v| {
                    if let Some(s) = v {
                        s.present(h, alpha);
                    }
                });
            }
            0
        }
        _ => DefWindowProcW(h, m, a, b),
    }
}
pub(crate) unsafe fn show(on: bool) { display(on,None); }
pub(crate) unsafe fn notice(text:&str) { display(false,Some(text)); }
unsafe fn display(on:bool, notice:Option<&str>) {
    let prev = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    show_at_scale(on,notice);
    if !prev.is_null() {
        SetThreadDpiAwarenessContext(prev);
    }
}
unsafe fn show_at_scale(on: bool, notice:Option<&str>) {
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
    let Some(s) = Surface::new(on, notice, dx.clamp(96, 768), mi.rcWork, light_theme()) else {
        return;
    };
    if !s.present(h, 255) {
        return;
    }
    SURFACE.with_borrow_mut(|v| *v = Some(s));
    SINCE.set(Some(Instant::now()));
    SetWindowLongPtrW(h, GWLP_USERDATA, on as isize);
    ShowWindow(h, SW_SHOWNOACTIVATE);
    if SetTimer(h, 1, 25, None) == 0 {
        ShowWindow(h, SW_HIDE);
    }
}
#[test]
fn render_osd() {
    assert_eq!(opacity(0), 255);
    assert_eq!(opacity(1400), 127);
    assert_eq!(opacity(1500), 0);
    for on in [false, true] {
        for dpi in [96, 120, 144, 192] {
            let s = unsafe { Surface::new(on, None, dpi, zeroed(), false) }.unwrap();
            assert_eq!(s.size.cx, dpi as i32 * 2);
        }
    }
}

#[test]
fn operation_notice(){
    for light in [true,false]{
        for dpi in [96,120,144,192]{
            let surface=unsafe{Surface::new(false,Some("请先打开 Codex"),dpi,zeroed(),light)}.unwrap();
            assert_eq!(surface.size.cx,dpi as i32*2);
        }
    }
}
#[test]
#[ignore]
fn preview_notice(){
    unsafe{
        let fg=GetForegroundWindow();
        notice("请先打开 Codex");
        assert_ne!(IsWindowVisible(PANEL.get()),0);
        assert_eq!(fg,GetForegroundWindow());
        let start=Instant::now();
        let mut m:MSG=zeroed();
        while start.elapsed().as_millis()<1800 {
            while PeekMessageW(&mut m,nil(),0,0,PM_REMOVE)!=0{DispatchMessageW(&m);}
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(IsWindowVisible(PANEL.get()),0);
        DestroyWindow(PANEL.get());
    }
}
