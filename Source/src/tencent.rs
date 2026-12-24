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
    bookmark: Option<(usize, std::process::ChildStdin)>,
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
    // Keep the home selection separate from the player's episode navigator.
    pub(super) unsafe fn transition(&mut self, from: usize, to: usize) -> Self {
        let mut next = Self::default();
        // Menu can activate the player after its video surface received the key.
        if self.side && playback_root(from as HWND) as usize == to && player(to as HWND) {
            return std::mem::take(self);
        }
        if self.pipe.is_none() && self.bookmark.is_none() {
            return next;
        }
        let dest = to as HWND;
        if let Some((origin, pipe)) = self.bookmark.take() {
            if origin == to && home(dest) {
                next.pipe = Some(pipe);
            } else if !dest.is_null() && player_home(playback_root(dest)) as usize == origin {
                next.bookmark = Some((origin, pipe));
            }
        } else if home(from as HWND) && !dest.is_null()
            && player(playback_root(dest)) && player_home(playback_root(dest)) as usize == from
        {
            next.bookmark = self.pipe.take().map(|p| (from, p));
        }
        next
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
    !player_home(h).is_null()
}
unsafe fn player_home(h: HWND) -> HWND {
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
            return w;
        }
        w = GetWindow(w, GW_HWNDNEXT);
    }
    nil()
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
// QQLive may leave its large video surface foreground after opening a card.
unsafe fn playback_root(h: HWND) -> HWND {
    let owner = GetWindow(h, GW_OWNER);
    if owner.is_null() || !evo(h) || !player(owner) {
        return h;
    }
    let (mut a, mut b) = (0, 0);
    GetWindowThreadProcessId(h, &mut a);
    GetWindowThreadProcessId(owner, &mut b);
    let mut r: RECT = zeroed();
    if a == b
        && a != 0
        && GetWindowRect(h, &mut r) != 0
        && r.right - r.left >= 360
        && r.bottom - r.top >= 210
    {
        owner
    } else {
        h
    }
}
pub(super) unsafe fn same_player(a: usize, b: usize) -> bool {
    if a == 0 || b == 0 || a == b { return false; }
    let root = playback_root(a as HWND);
    root == playback_root(b as HWND) && player(root)
}
unsafe fn activate_playback(h: HWND) -> HWND {
    let root = playback_root(h);
    if root != h && GetForegroundWindow() == h {
        SetForegroundWindow(root);
    }
    root
}
// A topmost fullscreen renderer can obscure Task View even after focus leaves.
pub(super) unsafe fn task_view_from_player(surface: HWND) -> bool {
    let root = playback_root(surface);
    if !player(root) || !covers_monitor(root) { return false; }
    if GetForegroundWindow() != surface { return true; }
    activate_playback(surface);
    let (parent,child)=(root as usize,surface as usize);
    std::thread::spawn(move || unsafe {
        let root=parent as HWND;
        let mut escaped=false;
        let mut stable=0;
        for _ in 0..60 {
            std::thread::sleep(std::time::Duration::from_millis(25));
            let fg=GetForegroundWindow();
            if fg!=root {
                if fg as usize==child && !escaped {continue;}
                return;
            }
            if IsWindowVisible(root)==0 || IsIconic(root)!=0 {return;}
            if covers_monitor(root) {
                stable=0;
                if !escaped {
                    if !send_keys(&[27],root) {return;}
                    escaped=true;
                }
            } else if GetWindowLongW(root,GWL_EXSTYLE) & WS_EX_TOPMOST as i32 == 0 {
                stable+=1;
                if stable>=4 {
                    if player(root) && GetForegroundWindow()==root {send(flows::HOME);}
                    return;
                }
            } else {stable=0;}
        }
    });
    true
}
pub(super) unsafe fn fullscreen(h: HWND) -> bool {
    let root = activate_playback(h);
    if !player(root) {
        return false;
    }
    if root == h {
        return send_keys(&[13], h);
    }
    // Chromium's surface relinquishes focus asynchronously.
    let (parent, surface) = (root as usize, h as usize);
    std::thread::spawn(move || unsafe {
        for _ in 0..12 {
            std::thread::sleep(std::time::Duration::from_millis(20));
            let current = GetForegroundWindow();
            if current == parent as HWND {
                std::thread::sleep(std::time::Duration::from_millis(65));
                if player(current) {
                    send_keys(&[13], current);
                }
                return;
            }
            if current != surface as HWND {
                return;
            }
        }
    });
    true
}
// The application's own close control stops its renderer and hides the player.
// Sending WM_CLOSE destroys the player and can leave TMPThumbHD playing.
unsafe fn close_player(surface: HWND) {
    let h = activate_playback(surface);
    if h != surface {
        // As for fullscreen, wait off the input thread for the surface handoff.
        let (parent, child) = (h as usize, surface as usize);
        std::thread::spawn(move || unsafe {
            for _ in 0..12 {
                std::thread::sleep(std::time::Duration::from_millis(20));
                let fg = GetForegroundWindow();
                if fg == parent as HWND {
                    std::thread::sleep(std::time::Duration::from_millis(65));
                    close_active_player(fg);
                    break;
                }
                if fg != child as HWND {
                    break;
                }
            }
        });
    } else {
        close_active_player(h);
    }
}
unsafe fn close_active_player(h: HWND) {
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
        let dpi = GetDpiForWindow(h) as i32;
        let mut old: POINT = zeroed();
        if GetCursorPos(&mut old) == 0 {
            return;
        }
        let mut moved = None;
        let mut signaled = false;
        let mut clicked = false;
        for attempt in 0..20 {
            let mut r: RECT = zeroed();
            let mut cur: POINT = zeroed();
            let expected = moved.unwrap_or(old);
            if GetForegroundWindow() != h
                || GetWindowRect(h, &mut r) == 0
                || GetCursorPos(&mut cur) == 0
                || cur.x != expected.x
                || cur.y != expected.y
                || GetAsyncKeyState(1) < 0
            {
                return;
            }
            if !covers_monitor(h) && player(h) {
                if let Some(at) = title_button(h, &r, dpi) {
                    if !owns(h, at) {
                        break;
                    }
                    let mut client = at;
                    if ScreenToClient(h, &mut client) == 0 {
                        break;
                    }
                    let pos = ((client.y as isize) << 16) | (client.x as isize & 65535);
                    if GetForegroundWindow() != h {
                        break;
                    }
                    PostMessageW(h, WM_MOUSEMOVE, 0, pos);
                    PostMessageW(h, WM_LBUTTONDOWN, 1, pos);
                    PostMessageW(h, WM_LBUTTONUP, 0, pos);
                    clicked = true;
                    std::thread::sleep(std::time::Duration::from_millis(85));
                    if GetForegroundWindow() == h
                        && IsWindowVisible(h) != 0
                        && owns(h, at)
                        && GetCursorPos(&mut cur) != 0
                        && cur.x == expected.x
                        && cur.y == expected.y
                        && GetAsyncKeyState(1) >= 0
                        && title_button(h, &r, dpi).is_some()
                    {
                        if SetCursorPos(at.x, at.y) != 0 {
                            moved = Some(at);
                            if GetForegroundWindow() == h && owns(h, at) {
                                pointer::send_mouse(MOUSEEVENTF_LEFTDOWN, 0, 0);
                            }
                        }
                    }
                    break;
                }
                let p = POINT {
                    x: r.right - dpi * 2,
                    y: r.top + dpi / 4,
                };
                if !signaled {
                    PostMessageW(
                        h,
                        WM_MOUSEMOVE,
                        0,
                        ((dpi as isize / 4) << 16) | ((p.x - r.left) as isize & 65535),
                    );
                    signaled = true;
                } else if attempt >= 3
                    && moved.is_none()
                    && owns(h, p)
                    && SetCursorPos(p.x, p.y) != 0
                {
                    moved = Some(p);
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        if let Some(p) = moved {
            let mut cur: POINT = zeroed();
            if GetCursorPos(&mut cur) != 0 && cur.x == p.x && cur.y == p.y {
                SetCursorPos(old.x, old.y);
            }
        }
        if clicked {
            // QQLive can hide the renderer while leaving it foreground indefinitely.
            // Only repair that stale focus, never override a switch to another app.
            for _ in 0..20 {
                let fg = GetForegroundWindow();
                if fg != h && (fg.is_null() || GetWindow(fg, GW_OWNER) != h || !evo(fg)) {
                    break;
                }
                if IsWindowVisible(h) == 0 {
                    let main = player_home(h);
                    if main.is_null() || IsWindowVisible(main) == 0 || IsIconic(main) != 0
                        || IsWindowEnabled(main) == 0 || GetForegroundWindow() != fg
                    {
                        break;
                    }
                    SetForegroundWindow(main);
                    if GetForegroundWindow() == main {
                        break;
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(24));
            }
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
            if origin == h && k == 7 && self.qq_enabled(h, k) && player(playback_root(h as HWND)) {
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
        let w = playback_root(h as HWND);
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
        if !main && nav.side && k != 8 && covers_monitor(w) {
            nav.side = false;
            nav.pipe = None;
            nav.held = None;
        }
        if !main && k == 5 {
            return true;
        }
        if !main && k == 8 {
            if down {
                nav.side = covers_monitor(w) || !nav.side;
                nav.held = None;
                nav.pipe = None;
                if nav.side {
                    if covers_monitor(w) {
                        fullscreen(h as HWND);
                    } else {
                        activate_playback(h as HWND);
                    }
                    nav.key(&self.path, w as usize, 8);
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
                nav.key(&self.path, w as usize, k);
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
            } else if k == 7
                && start.elapsed().as_millis() >= 800
                && player(playback_root(h as HWND))
            {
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
