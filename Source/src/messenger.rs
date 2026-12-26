use super::*;

pub(super) unsafe fn main_window(h: HWND) -> bool {
    let mut title = [0u16; 64];
    let n = GetWindowTextW(h, title.as_mut_ptr(), 64).max(0) as usize;
    h == GetForegroundWindow()
        && matches!(
            String::from_utf16_lossy(&title[..n]).as_str(),
            "\u{5fae}\u{4fe1}" | "Weixin" | "WeChat" | "\u{4f01}\u{4e1a}\u{5fae}\u{4fe1}" | "WeCom"
        )
}

unsafe fn aim(h: HWND, x: i32, y: i32) -> Option<POINT> {
    let mut p = POINT { x, y };
    if !main_window(h)
        || [1, 2, 4].iter().any(|&i| GetAsyncKeyState(i) < 0)
        || ClientToScreen(h, &mut p) == 0
        || GetAncestor(WindowFromPoint(p), GA_ROOT) != h
        || SetCursorPos(p.x, p.y) == 0
    {
        return None;
    }
    Some(p)
}
unsafe fn click(h: HWND, p: POINT) -> bool {
    let mut q = zeroed();
    if !main_window(h)
        || GetCursorPos(&mut q) == 0
        || p.x != q.x
        || p.y != q.y
        || GetAncestor(WindowFromPoint(p), GA_ROOT) != h
        || [1, 2, 4, 16, 17, 18, 91, 92]
            .iter()
            .any(|&i| GetAsyncKeyState(i) < 0)
    {
        return false;
    }
    let mut a: [INPUT; 2] = zeroed();
    for (event, flag) in a.iter_mut().zip([MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP]) {
        event.r#type = INPUT_MOUSE;
        event.Anonymous.mi.dwFlags = flag;
    }
    let count = SendInput(2, a.as_ptr(), size_of::<INPUT>() as i32);
    if count == 1 {
        SendInput(1, &a[1], size_of::<INPUT>() as i32);
    }
    count == 2
}

fn compose_point(width: i32, height: i32, dpi: i32) -> Option<(i32, i32)> {
    if !(72..=480).contains(&dpi) || width < dpi * 5 || height < dpi * 3 {
        return None;
    }
    Some((width * 65 / 100, height - dpi * 2 / 3))
}
pub(super) unsafe fn focus_input(h: HWND) -> bool {
    let mut r = zeroed();
    let mut old = zeroed();
    if !main_window(h) || GetClientRect(h, &mut r) == 0 || GetCursorPos(&mut old) == 0 {
        return false;
    }
    let dpi = windows_sys::Win32::UI::HiDpi::GetDpiForSystem() as i32;
    let Some((x, y)) = compose_point(r.right, r.bottom, dpi) else {
        return false;
    };
    let Some(p) = aim(h, x, y) else { return false };
    let mut c: CURSORINFO = zeroed();
    c.cbSize = size_of::<CURSORINFO>() as u32;
    for _ in 0..5 {
        std::thread::sleep(std::time::Duration::from_millis(18));
        if !main_window(h)
            || GetCursorInfo(&mut c) == 0
            || c.ptScreenPos.x != p.x
            || c.ptScreenPos.y != p.y
        {
            return false;
        }
        if c.hCursor == LoadCursorW(nil(), IDC_IBEAM) && click(h, p) {
            std::thread::sleep(std::time::Duration::from_millis(45));
            return main_window(h);
        }
    }
    if main_window(h)
        && GetCursorInfo(&mut c) != 0
        && c.ptScreenPos.x == p.x
        && c.ptScreenPos.y == p.y
    {
        SetCursorPos(old.x, old.y);
    }
    false
}
#[test]
fn focus_point_avoids_toolbar_and_send() {
    for (w, h, d) in [
        (882, 640, 96),
        (1078, 766, 96),
        (1100, 800, 120),
        (1347, 957, 120),
        (1920, 1080, 144),
    ] {
        let (x, y) = compose_point(w, h, d).unwrap();
        assert!(x > w / 2 && x < w * 3 / 4 && y > h - d && y < h - d / 2);
    }
    assert!(compose_point(375, 270, 120).is_none());
}
fn row_target(
    width: usize,
    height: usize,
    d: usize,
    k: usize,
    px: &[u32],
) -> Option<(usize, usize)> {
    let green = |x: usize, y: usize| {
        let c = px[y * width + x];
        let (r, g, b) = ((c >> 16) & 255, (c >> 8) & 255, c & 255);
        r < 45 && (135..=220).contains(&g) && b > 65 && b + 30 < g
    };
    let x = 65 * d / 96;
    let mut start = None;
    for y in 0..height {
        if green(x, y) {
            start.get_or_insert(y);
            continue;
        }
        if let Some(a) = start.take() {
            let n = y - a;
            if n < 59 * d / 96 || n > 71 * d / 96 || a < 70 * d / 96 {
                continue;
            }
            if ![a + 4, y - 5]
                .iter()
                .all(|&v| green(62 * d / 96, v) && green(200 * d / 96, v) && !green(55 * d / 96, v))
            {
                continue;
            }
            let target = if k == 0 {
                a.checked_sub(n / 2)?
            } else {
                y + n / 2
            };
            if target < 100 * d / 96 || target + 10 >= height {
                return None;
            }
            return Some((x, target));
        }
    }
    None
}
#[test]
fn green_rows() {
    for d in [96, 120, 144] {
        let w = 210 * d / 96;
        let h = 640 * d / 96;
        let mut px = vec![0; w * h];
        assert_eq!(row_target(w, h, d, 0, &px), None);
        for y in 275 * d / 96..340 * d / 96 {
            px[y * w + 60 * d / 96..(y + 1) * w].fill(0x10aa70)
        }
        for k in 0..2 {
            let (_, y) = row_target(w, h, d, k, &px).unwrap();
            assert!(y.abs_diff([243, 372][k] * d / 96) < 3)
        }
    }
}
pub(super) unsafe fn adjacent(h: HWND, k: usize) -> bool {
    let mut r = zeroed();
    let mut origin = POINT { x: 0, y: 0 };
    let mut old_cursor = zeroed();
    if !main_window(h)
        || GetClientRect(h, &mut r) == 0
        || ClientToScreen(h, &mut origin) == 0
        || GetCursorPos(&mut old_cursor) == 0
    {
        return false;
    }
    let dpi = windows_sys::Win32::UI::HiDpi::GetDpiForWindow(h) as i32;
    let width = 210 * dpi / 96;
    let height = r.bottom;
    if !(96..=384).contains(&dpi) || height < 3 * dpi || height > 9000 || r.right < 5 * dpi {
        return false;
    }
    let target = {
        let dc = GetDC(nil());
        if dc.is_null() {
            return false;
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
            if BitBlt(mem, 0, 0, width, height, dc, origin.x, origin.y, SRCCOPY) != 0 {
                GdiFlush();
                let px = std::slice::from_raw_parts(bits.cast::<u32>(), (width * height) as usize);
                result = row_target(width as usize, height as usize, dpi as usize, k, px);
            }
            SelectObject(mem, old);
        }
        DeleteObject(bmp);
        DeleteDC(mem);
        ReleaseDC(nil(), dc);
        result
    };
    let Some((x, y)) = target else { return false };
    let Some(p) = aim(h, x as i32, y as i32) else {
        return false;
    };
    let ok = click(h, p);
    let mut q = zeroed();
    if GetCursorPos(&mut q) != 0 && q.x == p.x && q.y == p.y {
        SetCursorPos(old_cursor.x, old_cursor.y);
    }
    ok
}
