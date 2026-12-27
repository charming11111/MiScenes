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
fn message_point(width:i32,height:i32)->Option<POINT>{
    if width<400 || height<280{return None}
    Some(POINT{x:width*64/100,y:height*38/100})
}
#[test]
fn message_scroll_area(){
    for (w,h) in [(882,640),(1078,766),(1920,1080),(3440,1440)]{
        let p=message_point(w,h).unwrap();
        assert!(p.x>w/2 && p.x<w*3/4 && p.y>h/4 && p.y<h/2);
    }
    assert!(message_point(240,160).is_none());
}
unsafe fn target(fg: HWND, video: bool, messages:bool, page:bool) -> Option<POINT> {
    let mut rect = zeroed();
    if fg.is_null() || IsIconic(fg) != 0 || GetClientRect(fg, &mut rect) == 0 {
        return None;
    }
    // Keep repeated scrolls outside the central video frame and its volume controls.
    let mut pt = if page && rect.right>=400 && rect.bottom>=280 {
        POINT{x:rect.right/20,y:rect.bottom*2/3}
    } else if messages {message_point(rect.right,rect.bottom)?}else{point(rect.right, rect.bottom, video)?};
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
    target(fg, false,false,false)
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
        let messages=chat && matches!(self.ctx.exe.as_str(),"weixin.exe"|"wxwork.exe");
        let Some(at) = target(fg, !chat,messages,chat && self.ctx.kind==Some(4) && !self.ctx.fullscreen) else {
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
