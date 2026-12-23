use super::*;
use windows_sys::Win32::UI::HiDpi::*;
struct Physical(DPI_AWARENESS_CONTEXT);
impl Physical {
    unsafe fn enter() -> Self {
        Self(SetThreadDpiAwarenessContext(
            DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
        ))
    }
}
impl Drop for Physical {
    fn drop(&mut self) {
        unsafe {
            if !self.0.is_null() {
                SetThreadDpiAwarenessContext(self.0);
            }
        }
    }
}
#[derive(Default)]
pub(super) struct Nav {
    side: bool,
    closing: bool,
    pipe: Option<std::process::ChildStdin>,

    held: Option<(usize, usize, Instant, Instant)>,
}
impl Nav {
    fn key(&mut self, path: &std::path::Path, h: usize, k: usize) {
        use std::io::Write;
        use std::os::windows::process::CommandExt;
        if let Some(p) = self.pipe.as_mut() {
            if writeln!(p, "{k}").is_ok() {
                return;
            }
            self.pipe = None;
        }
        if k >= 4 && k != 8 {
            return;
        }
        if let Ok(mut child) = std::process::Command::new(path.with_file_name("MiVoice.exe"))
            .args(["--qq-nav", &h.to_string()])
            .creation_flags(0x08000000)
            .stdin(std::process::Stdio::piped())
            .spawn()
        {
            self.pipe = child.stdin.take();
            if let Some(p) = self.pipe.as_mut() {
                let _ = writeln!(p, "{k}");
            }
        }
    }
    pub fn busy(&self) -> bool {
        self.held.is_some()
    }
}
unsafe fn evo(h: HWND) -> bool {
    let mut buf = [0u16; 80];
    let n = GetClassNameW(h, buf.as_mut_ptr(), 80).max(0) as usize;
    String::from_utf16_lossy(&buf[..n]) == "EVO_WidgetWin_0"
}
pub(super) unsafe fn home(h: HWND) -> bool {
    evo(h) && !GetWindow(h, GW_OWNER).is_null() && GetWindowLongW(h, GWL_EXSTYLE) & 0x40000 != 0
}
unsafe fn player(h: HWND) -> bool {
    let mut r: RECT = zeroed();
    if GetWindowRect(h, &mut r) == 0
        || r.right - r.left < 600
        || r.bottom - r.top < 280
        || smart::window_title(h) != "腾讯视频"
    {
        return false;
    }
    if !evo(h) || !GetWindow(h, GW_OWNER).is_null() || GetWindowLongW(h, GWL_EXSTYLE) & 0x40000 != 0
    {
        return false;
    }
    let mut pid = 0;
    GetWindowThreadProcessId(h, &mut pid);
    let mut w = GetTopWindow(nil());
    for _ in 0..600 {
        if w.is_null() {
            break;
        }
        let mut other = 0;
        GetWindowThreadProcessId(w, &mut other);
        if other == pid && home(w) {
            return true;
        }
        w = GetWindow(w, GW_HWNDNEXT);
    }
    false
}
unsafe fn owns(h: HWND, p: POINT) -> bool {
    let root = GetAncestor(WindowFromPoint(p), GA_ROOT);
    if root == h {
        return true;
    }
    if root.is_null() || GetWindow(root, GW_OWNER) != h || !evo(root) {
        return false;
    }
    let (mut a, mut b) = (0, 0);
    GetWindowThreadProcessId(root, &mut a);
    GetWindowThreadProcessId(h, &mut b);
    a == b && a != 0
}
pub(super) unsafe fn fullscreen(h: HWND) -> bool {
    if !player(h) || GetForegroundWindow() != h {
        return false;
    }
    send_keys(&[13], h);
    true
}
// The application's own close control stops its renderer and hides the player.
// Sending WM_CLOSE destroys the player and can leave TMPThumbHD playing.
unsafe fn close_player(h: HWND) {
    if !player(h) || GetForegroundWindow() != h {
        return;
    }
    let _dpi = Physical::enter();
    let full = covers_monitor(h);
    if full {
        send_keys(&[27], h);
    }
    let handle = h as usize;
    std::thread::spawn(move || unsafe {
        let _dpi = Physical::enter();
        let h = handle as HWND;
        if full {
            std::thread::sleep(std::time::Duration::from_millis(480));
        }
        if GetForegroundWindow() != h || !player(h) || covers_monitor(h) || GetAsyncKeyState(1) < 0
        {
            return;
        }
        let mut r: RECT = zeroed();
        let mut old: POINT = zeroed();
        if GetWindowRect(h, &mut r) == 0 || GetCursorPos(&mut old) == 0 {
            return;
        }
        let dpi = GetDpiForWindow(h) as i32;
        let p = POINT {
            x: r.right - dpi * 2,
            y: r.top + dpi / 4,
        };
        if !owns(h, p) || SetCursorPos(p.x, p.y) == 0 {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(310));
        let mut cur: POINT = zeroed();
        if GetForegroundWindow() != h || GetCursorPos(&mut cur) == 0 || cur.x != p.x || cur.y != p.y
        {
            return;
        }
        if GetWindowRect(h, &mut r) == 0 || !player(h) || covers_monitor(h) {
            return;
        }
        let hit = title_button(h, &r, dpi);
        if let Some(at) = hit {
            let mut now: RECT = zeroed();
            if GetForegroundWindow() == h
                && GetWindowRect(h, &mut now) != 0
                && now.top == r.top
                && now.right == r.right
                && owns(h, at)
                && GetAsyncKeyState(1) >= 0
                && GetCursorPos(&mut cur) != 0
                && cur.x == p.x
                && cur.y == p.y
            {
                // Briefly mark the verified close control, without activating another window.
                let dc = GetWindowDC(h);
                if !dc.is_null() {
                    let brush = CreateSolidBrush(0x00ff9f28);
                    if !brush.is_null() {
                        let x = at.x - r.left;
                        let y = at.y - r.top;
                        for d in dpi / 6..dpi / 6 + 3 {
                            FrameRect(
                                dc,
                                &RECT {
                                    left: x - d,
                                    top: y - d,
                                    right: x + d,
                                    bottom: y + d,
                                },
                                brush,
                            );
                        }
                        DeleteObject(brush);
                        GdiFlush();
                    }
                    ReleaseDC(h, dc);
                    std::thread::sleep(std::time::Duration::from_millis(140));
                    InvalidateRect(h, std::ptr::null(), 0);
                }
                if GetForegroundWindow() != h
                    || GetCursorPos(&mut cur) == 0
                    || cur.x != p.x
                    || cur.y != p.y
                    || !owns(h, at)
                {
                    return;
                }
                SetCursorPos(at.x, at.y);
                std::thread::sleep(std::time::Duration::from_millis(45));
                if GetForegroundWindow() == h
                    && GetCursorPos(&mut cur) != 0
                    && cur.x == at.x
                    && cur.y == at.y
                    && owns(h, at)
                {
                    pointer::send_mouse(MOUSEEVENTF_LEFTDOWN, 0, 0);
                    SetCursorPos(old.x, old.y);
                }
            }
        } else {
            if GetForegroundWindow() == h
                && GetCursorPos(&mut cur) != 0
                && cur.x == p.x
                && cur.y == p.y
            {
                SetCursorPos(old.x, old.y);
            }
            voice_event("qq_close_not_found", 0);
        }
    });
}
fn find_cross(w: i32, h: i32, dpi: i32, bright: impl Fn(i32, i32) -> bool) -> Option<(i32, i32)> {
    let radius = (dpi * 6 / 120).max(4);
    let mut best = None;
    for y in radius + 1..h - radius - 1 {
        for x in w / 2..w - radius - 1 {
            if !bright(x, y) {
                continue;
            }
            let mut n = 0;
            for d in 2..=radius {
                for sx in [-1, 1] {
                    for sy in [-1, 1] {
                        if (-1..=1).any(|dx| bright(x + sx * d + dx, y + sy * d)) {
                            n += 1
                        }
                    }
                }
            }
            if n < 3 * (radius - 1)
                || bright(x - radius, y)
                || bright(x + radius, y)
                || bright(x, y - radius)
                || bright(x, y + radius)
            {
                continue;
            }
            // Require the neighbouring maximize/restore icon, never text alone.
            if ![46, 36].iter().any(|spacing| {
                let mid = x - dpi * spacing / 96;
                mid >= radius * 2
                    && (-radius * 2..=-radius).any(|d| bright(mid + d, y))
                    && (radius..=radius * 2).any(|d| bright(mid + d, y))
            }) {
                continue;
            }
            if best.is_none_or(|(_, _, score)| score < n) {
                best = Some((x, y, n))
            }
        }
    }
    best.map(|(x, y, _)| (x, y))
}
unsafe fn title_button(h: HWND, r: &RECT, dpi: i32) -> Option<POINT> {
    if !(72..=384).contains(&dpi) || GetForegroundWindow() != h {
        return None;
    }
    let width = dpi;
    let height = dpi / 2;
    let dc = GetDC(nil());
    if dc.is_null() {
        return None;
    }
    let mem = CreateCompatibleDC(dc);
    let mut bi: BITMAPINFO = zeroed();
    bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    bi.bmiHeader.biWidth = width;
    bi.bmiHeader.biHeight = -height;
    bi.bmiHeader.biPlanes = 1;
    bi.bmiHeader.biBitCount = 32;
    let mut bits = nil();
    let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, nil(), 0);
    let mut result = None;
    if !mem.is_null() && !bmp.is_null() && !bits.is_null() {
        let old = SelectObject(mem, bmp);
        if BitBlt(
            mem,
            0,
            0,
            width,
            height,
            dc,
            r.right - width,
            r.top,
            SRCCOPY,
        ) != 0
        {
            GdiFlush();
            let px = std::slice::from_raw_parts(bits.cast::<u32>(), (width * height) as usize);
            result = find_cross(width, height, dpi, |x, y| {
                ((px[(y * width + x) as usize] >> 8) & 255) > 140
            })
            .map(|(x, y)| POINT {
                x: r.right - width + x,
                y: r.top + y,
            });
        }
        SelectObject(mem, old);
    }
    DeleteObject(bmp);
    DeleteDC(mem);
    ReleaseDC(nil(), dc);
    result
}
impl App {
    unsafe fn qq_enabled(&self, h: usize, k: usize) -> bool {
        let s = &self.c.scenes[self.c.selected];
        self.ctx.window == h
            && self.ctx.exe == "qqlive.exe"
            && self.direct
            && !self.c.uniform
            && !self.pointer.active
            && self.guard.is_none()
            && self.desk.is_none()
            && !self.paused
            && !self.test
            && self.learn.is_none()
            && !self.c.universal.restricted("qqlive.exe")
            && s.apps.iter().any(|x| x == "qqlive.exe")
            && s.keys[5] == [0; 3]
            && s.policy[k] == [0; 3]
            && self.c.global[k] == [0; 3]
            && GetForegroundWindow() as usize == h
    }
    pub(super) unsafe fn tencent_edge(&mut self, k: usize, down: bool, h: usize) -> bool {
        if k == 7 && self.field.qq.closing {
            if !down {
                self.field.qq.closing = false;
            }
            return true;
        }
        if !down && self.field.qq.held.is_some_and(|v| v.1 == k) {
            let (origin, _, start, _) = self.field.qq.held.take().unwrap();
            if origin == h && k == 7 && self.qq_enabled(h, k) && player(h as HWND) {
                if start.elapsed().as_millis() >= 800 {
                    self.field.qq.pipe = None;
                    self.field.qq.side = false;
                    close_player(h as HWND);
                } else if self.field.qq.side {
                    self.field.qq.pipe = None;
                    self.field.qq.side = false;
                } else {
                    send_keys(&[27], h as HWND);
                }
            }
            return true;
        }
        if !self.qq_enabled(h, k) {
            return false;
        }
        let w = h as HWND;
        let main = home(w);
        if !main && !player(w) {
            return false;
        }
        if main && self.qq_editing(h) {
            if matches!(k, 2 | 3 | 7) {
                return false;
            }
            if k == 4 {
                if down
                    && !self.field.running
                    && !self.author_busy
                    && [16, 17, 18, 91, 92]
                        .iter()
                        .all(|&v| GetAsyncKeyState(v) >= 0)
                {
                    self.field_on_switch();
                    send_keys(&[13], w);
                }
                return true;
            }
            if k == 8 && down {
                self.field_on_switch();
                if !self.prefs.hide_osd {
                    view::osd::notice("首页导航");
                }
                return true;
            }
            if matches!(k, 0 | 1) && down {
                self.field_on_switch();
            }
        }
        let nav = &mut self.field.qq;
        if main && nav.side {
            nav.pipe = None;
            nav.side = false;
        }
        if main && k == 5 && down {
            nav.pipe = None;
            nav.held = None;
        }
        if main && k == 8 {
            if down {
                nav.held = None;
                nav.key(&self.path, h, 8);
            }
            return true;
        }
        if main && k == 7 && nav.pipe.is_some() {
            if down {
                nav.key(&self.path, h, 7);
                nav.held = None;
            }
            return true;
        }
        if main && k <= 4 {
            if down {
                nav.key(&self.path, h, k);
                if k < 4 {
                    nav.held = Some((
                        h,
                        k,
                        Instant::now(),
                        Instant::now() + std::time::Duration::from_millis(270),
                    ));
                    SetTimer(self.h, PULSE, 25, None);
                }
            }
            return true;
        }
        if !main && (nav.side || k == 8) && covers_monitor(w) {
            nav.side = false;
            nav.pipe = None;
            nav.held = None;
            if k == 8 {
                return true;
            }
        }
        if !main && k == 5 {
            return true;
        }
        if !main && k == 8 {
            if down {
                nav.side = !nav.side;
                nav.held = None;
                nav.pipe = None;
                if nav.side {
                    nav.key(&self.path, h, 8);
                }
                if !self.prefs.hide_osd {
                    view::osd::notice(if nav.side {
                        "选集 · 方向键选择，OK 确认"
                    } else {
                        "播放控制"
                    });
                }
            }
            return true;
        }
        if !main && nav.side && k <= 4 {
            if down {
                nav.key(&self.path, h, k);
                if k < 4 {
                    nav.held = Some((
                        h,
                        k,
                        Instant::now(),
                        Instant::now() + std::time::Duration::from_millis(300),
                    ));
                    SetTimer(self.h, PULSE, 25, None);
                }
            }
            return true;
        }
        if !main && k == 7 {
            if down && !nav.held.is_some_and(|v| v.1 == 7) {
                nav.held = Some((h, k, Instant::now(), Instant::now()));
                SetTimer(self.h, PULSE, 25, None);
            }
            return true;
        }
        false
    }
    pub(super) unsafe fn tencent_tick(&mut self, h: usize) {
        if let Some((origin, k, start, next)) = self.field.qq.held {
            if origin != h
                || !self.qq_enabled(h, k)
                || start.elapsed().as_secs() > 7
                || !self.pressed.contains(&self.c.codes[k])
            {
                self.field.qq.held = None;
            } else if k == 7 && start.elapsed().as_millis() >= 800 && player(h as HWND) {
                self.field.qq.held = None;
                self.field.qq.pipe = None;
                self.field.qq.side = false;
                self.field.qq.closing = true;
                close_player(h as HWND);
            } else if k < 4 && Instant::now() >= next && self.field.qq.pipe.is_some() {
                self.field.qq.key(&self.path, h, k + 10);
                self.field.qq.held = Some((
                    h,
                    k,
                    start,
                    Instant::now() + std::time::Duration::from_millis(45),
                ));
            }
        }
    }
}
#[test]
fn tencent_preserves_existing_binding() {
    let mut c = Config::default();
    c.add_tencent();
    let n = c.scenes.len();
    c.add_tencent();
    assert_eq!(n, c.scenes.len());
    assert!(model::is_seek(c.scenes.last().unwrap().keys[2]));
}

fn covers(r: &RECT, m: &RECT) -> bool {
    r.left <= m.left && r.right >= m.right && r.top <= m.top && r.bottom >= m.bottom
}
unsafe fn covers_monitor(h: HWND) -> bool {
    let _dpi = Physical::enter();
    let mut m: MONITORINFO = zeroed();
    m.cbSize = size_of::<MONITORINFO>() as u32;
    let mut r: RECT = zeroed();
    GetWindowRect(h, &mut r) == 0
        || GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut m) == 0
        || covers(&r, &m.rcMonitor)
}
#[test]
fn multi_screen() {
    for (x, y, w, h) in [
        (0, 0, 3440, 1440),
        (-1920, 0, 1920, 1080),
        (1920, -2160, 3840, 2160),
        (0, 0, 1366, 768),
    ] {
        let m = RECT {
            left: x,
            top: y,
            right: x + w,
            bottom: y + h,
        };
        assert!(covers(&m, &m));
        assert!(covers(
            &RECT {
                left: x - 1,
                top: y - 1,
                right: x + w + 1,
                bottom: y + h + 1
            },
            &m
        ));
        assert!(!covers(
            &RECT {
                bottom: y + h - 40,
                ..m
            },
            &m
        ));
    }
}
#[test]
fn cross_needs_neighbour() {
    for dpi in [96, 120, 144, 192, 240] {
        let (x, y) = (dpi * 72 / 100, dpi / 4);
        let a = dpi * 46 / 96;
        let radius = (dpi * 6 / 120).max(4);
        let cross = |i: i32, j: i32| (i - x).abs() == (j - y).abs() && (i - x).abs() <= radius;
        assert!(find_cross(dpi, dpi / 2, dpi, cross).is_none());
        assert_eq!(
            find_cross(dpi, dpi / 2, dpi, |i, j| cross(i, j)
                || ((i - x + a).abs() == radius + 1 && (j - y).abs() < radius)),
            Some((x, y))
        );
    }
}

#[test]
fn cross_between_pixels() {
    let b = |x: i32, y: i32| {
        ((x - 86).abs() - (y - 28).abs()).abs() <= 1
            && (x - 86).abs() < 8
            && (x - 86).abs() + (y - 28).abs() > 0
            || ((x - 28).abs() == 8 && (y - 28).abs() <= 8)
    };
    assert!(find_cross(120, 60, 120, b).is_some());
    let live = |i: i32, j: i32| {
        ((i - 86).abs() == (j - 28).abs() && (i - 86).abs() < 8)
            || ((i - 41).abs() == 7 && (j - 28).abs() <= 7)
    };
    assert_eq!(find_cross(120, 60, 120, live), Some((86, 28)));
}
