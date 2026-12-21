use super::*;
pub const DISPATCH: usize = 59;
pub const RESTORE: usize = 56;
#[derive(Default)]
pub struct Wheel {
    deferred: Option<(usize, usize, bool)>,
    pending: Option<(POINT, POINT)>,
}
fn point(width: i32, height: i32, video: bool) -> Option<POINT> {
    if width < 80 || height < 80 {
        return None;
    }
    Some(POINT {
        x: if video { width * 45 / 100 } else { width / 2 },
        y: if video { height * 54 / 100 } else { height / 2 },
    })
}
unsafe fn target(fg: HWND, video: bool) -> Option<POINT> {
    let mut rect = zeroed();
    if fg.is_null() || IsIconic(fg) != 0 || GetClientRect(fg, &mut rect) == 0 {
        return None;
    }
    let mut pt = point(rect.right, rect.bottom, video)?;
    if ClientToScreen(fg, &mut pt) == 0 || GetAncestor(WindowFromPoint(pt), GA_ROOT) != fg {
        return None;
    }
    Some(pt)
}
unsafe fn cursor() -> Option<POINT> {
    let mut pt = zeroed();
    (GetCursorPos(&mut pt) != 0).then_some(pt)
}
unsafe fn dragging() -> bool {
    [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON, VK_XBUTTON1, VK_XBUTTON2]
        .iter()
        .any(|k| GetAsyncKeyState(*k as i32) < 0)
}
fn same(p: POINT, q: POINT) -> bool {
    p.x == q.x && p.y == q.y
}
pub unsafe fn center() -> bool {
    let fg = GetForegroundWindow();
    target(fg, false)
        .is_some_and(|p| !dragging() && GetForegroundWindow() == fg && SetCursorPos(p.x, p.y) != 0)
}
impl App {
    pub(super) unsafe fn restore_cursor(&mut self) {
        KillTimer(self.h, DISPATCH);
        self.wheel.deferred = None;
        KillTimer(self.h, RESTORE);
        if let Some((origin, at)) = self.wheel.pending.take() {
            if !dragging() && cursor().is_some_and(|p| same(p, at)) {
                SetCursorPos(origin.x, origin.y);
            }
        }
    }
    pub(super) unsafe fn target_wheel(&mut self, fg: HWND, action: usize, chat: bool) -> bool {
        if self.wheel.deferred.is_some() && !self.flush_wheel() {
            return false;
        }
        if dragging() {
            return false;
        }
        let Some(at) = target(fg, !chat) else {
            return false;
        };
        let Some(here) = cursor() else { return false };
        if fg != GetForegroundWindow() {
            return false;
        }
        if chat
            && self
                .wheel
                .pending
                .is_some_and(|(_, prev)| !same(prev, here))
        {
            self.restore_cursor();
            return false;
        }
        let origin = self
            .wheel
            .pending
            .take()
            .filter(|(_, prev)| same(here, *prev))
            .map_or(here, |(p, _)| p);
        if !same(here, at) && SetCursorPos(at.x, at.y) == 0 {
            return false;
        }
        self.wheel.pending = Some((origin, at));
        KillTimer(self.h, RESTORE);
        self.wheel.deferred = Some((fg as usize, action, chat));
        if !same(here, at) && SetTimer(self.h, DISPATCH, 14, None) != 0 {
            return true;
        }
        self.flush_wheel()
    }
    pub(super) unsafe fn flush_wheel(&mut self) -> bool {
        KillTimer(self.h, DISPATCH);
        let Some((window, action, chat)) = self.wheel.deferred.take() else {
            return true;
        };
        let Some((_, at)) = self.wheel.pending else {
            return false;
        };
        let fg = window as HWND;
        let safe = GetForegroundWindow() == fg
            && !self.paused
            && self.direct
            && [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN]
                .iter()
                .all(|k| GetAsyncKeyState(*k as i32) >= 0)
            && !dragging()
            && cursor().is_some_and(|p| same(p, at))
            && GetAncestor(WindowFromPoint(at), GA_ROOT) == fg;
        let ok = safe && send(action);
        if !ok || SetTimer(self.h, RESTORE, if chat { 520 } else { 100 }, None) == 0 {
            self.restore_cursor();
        }
        ok
    }
}
#[test]
fn geometry() {
    let p = point(1000, 800, true).unwrap();
    assert_eq!((p.x, p.y), (450, 432));
    let q = point(1000, 800, false).unwrap();
    assert_eq!((q.x, q.y), (500, 400));
    assert!(!same(p, q));
    assert!(point(0, 500, true).is_none());
}
