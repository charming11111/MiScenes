use super::*;
pub const TIMER: usize = 54;
pub const DRAG_TIMEOUT: usize = 61;
pub const HOLD: usize = 55;
#[derive(Clone, Copy)]
struct Hold {
    key: usize,
    start: u64,
    next: u64,
    window: usize,
}
impl Hold {
    fn poll(&mut self, now: u64, released: bool) -> (bool, usize) {
        let elapsed = now.saturating_sub(self.start);
        if self.key == 8 {
            if elapsed >= hold_ms() {
                return (true, 45);
            }
            return if released { (true, 44) } else { (false, 0) };
        }
        if self.key == 5 {
            if elapsed >= hold_ms() {
                return (true, 10);
            }
            return if released { (true, 43) } else { (false, 0) };
        }
        if released || elapsed >= 4000 {
            return (true, 0);
        }
        if now >= self.next {
            self.next = now + model::staged_ms(elapsed,[125,95,70,45]);
            return (false, if self.key == 9 { 20 } else { 21 });
        }
        (false, 0)
    }
}
#[derive(Default)]
pub struct Pointer {
    pub active: bool,
    pub dragging: bool,
    pub speed: usize,
    accel:usize,
    held_button:Option<(usize,u32,u32,usize,Instant)>,
    motion: Option<(usize, u64)>,
    hold: Option<Hold>,
}
pub fn delta(i: usize, elapsed: u64, speed: usize) -> (i32, i32) {
    let d = match elapsed {
        0..=159 => [5, 2, 9],
        160..=499 => [8, 3, 14],
        500..=999 => [15, 5, 25],
        _ => [24, 8, 40],
    }[speed];
    match i {
        0 => (0, -d),
        1 => (0, d),
        2 => (-d, 0),
        3 => (d, 0),
        _ => (0, 0),
    }
}
impl Pointer {
    pub fn step(&mut self, t: u64) -> Option<(i32, i32)> {
        let (i, start) = self.motion?;
        let elapsed = t.saturating_sub(start);
        if elapsed >= 5000 {
            self.motion = None;
            return None;
        }
        if elapsed < 160 {
            return None;
        }
        Some(delta(i, match self.accel {1=>elapsed/2,2=>elapsed*2,_=>elapsed}, self.speed))
    }
}
pub(super) unsafe fn send_mouse(flags: u32, dx: i32, dy: i32) -> bool {
    let mut inp: [INPUT; 2] = zeroed();
    let up = match flags {
        MOUSEEVENTF_LEFTDOWN => MOUSEEVENTF_LEFTUP,
        MOUSEEVENTF_RIGHTDOWN => MOUSEEVENTF_RIGHTUP,
        MOUSEEVENTF_MIDDLEDOWN => MOUSEEVENTF_MIDDLEUP,
        _ => 0,
    };
    for (item, f) in inp.iter_mut().zip([flags, up]) {
        item.r#type = INPUT_MOUSE;
        item.Anonymous.mi.dwFlags = f;
        item.Anonymous.mi.dx = dx;
        item.Anonymous.mi.dy = dy;
    }
    let count = if up == 0 { 1 } else { 2 };
    let sent = SendInput(count, inp.as_ptr(), size_of::<INPUT>() as i32);
    if sent == 1 && count == 2 {
        SendInput(1, &inp[1], size_of::<INPUT>() as i32);
    }
    sent == count
}
impl App {
    pub(super) unsafe fn home_exit(&mut self, edge: Option<bool>) {
        let t = self.clock.elapsed().as_millis() as u64;
        match self.g[6].step(t, edge, [1, 0, 26]) {
            Some(26) => self.pointer_mode(false),
            Some(1) => {
                wheel::center();
            }
            _ => {}
        }
        if self.g[6].busy() {
            if edge == Some(true) {
                SetTimer(self.h, PULSE, 30, None);
            }
        } else {
            KillTimer(self.h, PULSE);
        }
    }

    pub(super) unsafe fn release_button(&mut self){
        if let Some((_,flag,data,_,_))=self.pointer.held_button.take(){
            let mut input:INPUT=zeroed();input.r#type=INPUT_MOUSE;input.Anonymous.mi.dwFlags=flag;input.Anonymous.mi.mouseData=data;
            if SendInput(1,&input,size_of::<INPUT>() as i32)==0{SendInput(1,&input,size_of::<INPUT>() as i32);}
            KillTimer(self.h,69);
        }
    }
    pub(super) unsafe fn watch_button(&mut self){
        if let Some((_,_,_,window,time))=self.pointer.held_button{
            if !self.direct||!self.pointer.active||self.paused||window!=GetForegroundWindow() as usize||time.elapsed().as_secs()>=12{self.release_button();}
        }
    }
    pub(super) unsafe fn end_drag(&mut self) {
        self.release_button();
        KillTimer(self.h, DRAG_TIMEOUT);
        if self.pointer.dragging {
            if !send_mouse(MOUSEEVENTF_LEFTUP, 0, 0) {
                send_mouse(MOUSEEVENTF_LEFTUP, 0, 0);
            }
            self.pointer.dragging = false;
            self.text(18, "已松开鼠标左键");
        }
    }
    pub(super) unsafe fn stop_motion(&mut self) {
        self.pointer.motion = None;
        self.pointer.hold = None;
        KillTimer(self.h, HOLD);
        KillTimer(self.h, TIMER);
    }
    pub(super) unsafe fn pointer_hold(&mut self, release: Option<usize>) {
        let Some(h) = self.pointer.hold.as_mut() else {
            return;
        };
        if !self.pointer.active
            || self.paused
            || !self.direct
            || h.window != GetForegroundWindow() as usize
        {
            self.stop_motion();
            return;
        }
        if release.is_some_and(|k| k != h.key) {
            return;
        }
        let (done, a) = h.poll(self.clock.elapsed().as_millis() as u64, release.is_some());
        if done {
            self.stop_motion();
        }
        if a == 44 {
            send_mouse(MOUSEEVENTF_RIGHTDOWN, 0, 0);
        } else if a == 45 {
            if GetAsyncKeyState(VK_LBUTTON as i32) >= 0
                && SetTimer(self.h, DRAG_TIMEOUT, 12000, None) != 0
            {
                let mut input:INPUT=zeroed();input.r#type=INPUT_MOUSE;input.Anonymous.mi.dwFlags=MOUSEEVENTF_LEFTDOWN;
                self.pointer.dragging=SendInput(1,&input,size_of::<INPUT>() as i32)==1;
                if self.pointer.dragging {
                    self.text(18, "拖动中 · 按确定松开，12 秒自动松开");
                }
            }
        } else if a == 43 {
            self.pointer.speed = (self.pointer.speed + 1) % 3;
            view::update(self);
        } else if a != 0
            && (![VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN]
                .iter()
                .all(|k| GetAsyncKeyState(*k as i32) >= 0)
                || !send(a))
        {
            self.stop_motion();
        }
    }
    pub(super) unsafe fn leave_pointer_silently(&mut self) {
        self.change_pointer_mode(false, false);
    }
    pub(super) unsafe fn pointer_mode(&mut self, on: bool) {
        self.change_pointer_mode(on, true);
    }
    unsafe fn change_pointer_mode(&mut self, on: bool, notify: bool) {
        self.end_drag();
        self.restore_cursor();
        self.stop_motion();
        if on
            && (!self.direct
                || self.paused
                || self.test
                || self.learn.is_some()
                || self.guard.is_some()
                || self.editing != 0)
        {
            self.text(18, "请确认已直连，并先恢复映射、结束检测或学习");
            return;
        }
        if notify && self.pointer.active != on && !self.prefs.quiet_mode && !self.prefs.hide_osd {
            view::osd::show(on);
        }
        self.pointer.accel=self.prefs.accel;
        self.pointer.active = on;
        self.ctx = Default::default();
        self.refresh();
        self.text(
            18,
            if on {
                "鼠标模式 · 长按主页或短按返回退出"
            } else {
                "已退出鼠标模式，恢复原场景"
            },
        );
    }
    pub(super) unsafe fn move_tick(&mut self) {
        if !self.pointer.active || self.paused || !self.direct {
            self.stop_motion();
            return;
        }
        if let Some((x, y)) = self.pointer.step(self.clock.elapsed().as_millis() as u64) {
            if !send_mouse(MOUSEEVENTF_MOVE, x, y) {
                self.stop_motion();
                self.text(18, "移动失败，请检查前台程序权限");
            }
        }
        if self.pointer.motion.is_none() {
            self.stop_motion()
        }
    }
    pub(super) unsafe fn pointer_key(&mut self, i: usize, down: bool) {
        if self.prefs.mouse_hold && matches!(i,4|5|8|9|10){
            if down{
                self.release_button();
                let (flag,up,data)=match i{
                    4=>(MOUSEEVENTF_LEFTDOWN,MOUSEEVENTF_LEFTUP,0),
                    8=>(MOUSEEVENTF_RIGHTDOWN,MOUSEEVENTF_RIGHTUP,0),
                    5=>(MOUSEEVENTF_MIDDLEDOWN,MOUSEEVENTF_MIDDLEUP,0),
                    _=>(MOUSEEVENTF_XDOWN,MOUSEEVENTF_XUP,if i==9{1}else{2})};
                let mut input:INPUT=zeroed();input.r#type=INPUT_MOUSE;input.Anonymous.mi.dwFlags=flag;input.Anonymous.mi.mouseData=data;
                let fg=GetForegroundWindow() as usize;
                if SendInput(1,&input,size_of::<INPUT>() as i32)==1{
                    self.pointer.held_button=Some((i,up,data,fg,Instant::now()));
                    if SetTimer(self.h,69,80,None)==0{self.release_button();}
                }
            }else if self.pointer.held_button.is_some_and(|v|v.0==i){self.release_button();}
            return
        }
        if self.pointer.dragging && down && !matches!(i, 0..=3) {
            self.end_drag();
            self.stop_motion();
            if i != 7 {
                return;
            }
        }
        if i == 6 {
            self.stop_motion();
            self.home_exit(Some(down));
            return;
        }
        if !down {
            self.pointer_hold(Some(i));
            if self.pointer.motion.is_some_and(|(k, _)| k == i) {
                if self.pointer.held_button.is_none(){self.snap_once();}self.stop_motion()
            }
            return;
        }
        self.stop_motion();
        self.key_id = i;
        view::update(self);
        let ok = match i {
            0..=3 => {
                let (x, y) = delta(i, 0, self.pointer.speed);
                self.pointer.motion = Some((i, self.clock.elapsed().as_millis() as u64));
                SetTimer(self.h, TIMER, 16, None);
                send_mouse(MOUSEEVENTF_MOVE, x, y)
            }
            4 => send_mouse(MOUSEEVENTF_LEFTDOWN, 0, 0),
            8 if !self.prefs.drag => send_mouse(MOUSEEVENTF_RIGHTDOWN, 0, 0),
            5 | 8 | 9 | 10 => {
                let now = self.clock.elapsed().as_millis() as u64;
                self.pointer.hold = Some(Hold {
                    key: i,
                    start: now,
                    next: now + 420,
                    window: GetForegroundWindow() as usize,
                });
                SetTimer(self.h, HOLD, 30, None);
                matches!(i, 5 | 8) || send(if i == 9 { 20 } else { 21 })
            }
            7 => {
                self.pointer_mode(false);
                true
            }

            _ => true,
        };
        if !ok {
            self.stop_motion();
            self.text(18, "鼠标操作未送达，请检查前台程序权限")
        }
    }
}
#[test]
fn movement() {
    let mut p = Pointer {
        active: true,
        dragging: false,
        speed: 0,
        accel:0,
        held_button:None,
        motion: Some((3, 100)),
        hold: None,
    };
    assert_eq!(delta(0, 0, 0), (0, -5));
    assert_eq!(delta(2, 0, 1), (-2, 0));
    assert_eq!(p.step(210), None);
    assert_eq!(p.step(300), Some((8, 0)));
    assert_eq!(p.step(1200), Some((24, 0)));
    assert_eq!(p.step(5100), None);
    assert!(p.motion.is_none());
}

#[test]
fn hold_home_once_per_press() {
    let mut g = Gesture::default();
    let mut active = false;
    for (t, edge, want) in [
        (0, Some(true), false),
        (200, Some(false), false),
        (300, Some(true), false),
        (899, None, false),
        (900, None, true),
        (1800, None, true),
        (1900, Some(false), true),
        (2000, Some(true), true),
        (2100, Some(false), true),
        (2300, Some(true), true),
        (2900, None, false),
        (3100, Some(false), false),
    ] {
        if g.step(t, edge, [0, 0, 26]) == Some(26) {
            active = !active;
            g = Gesture::default();
        }
        assert_eq!(active, want, "{t}");
    }
}

#[test]
fn hold_buttons() {
    let h = Hold {
        key: 5,
        start: 0,
        next: 420,
        window: 0,
    };
    assert_eq!(h.clone().poll(300, true), (true, 43));
    assert_eq!(h.clone().poll(600, false), (true, 10));
    let mut v = Hold { key: 10, ..h };
    assert_eq!(v.poll(419, false), (false, 0));
    assert_eq!(v.poll(420, false), (false, 21));
    assert_eq!(v.poll(490, false), (false, 0));
    assert_eq!(v.poll(510, true), (true, 0));
    assert_eq!(v.poll(4000, false), (true, 0));
    let mut home = Gesture::default();
    home.step(0, Some(true), [1, 0, 26]);
    assert_eq!(home.step(200, Some(false), [1, 0, 26]), Some(1));
    assert_eq!(home.step(300, Some(false), [1, 0, 26]), None);
}

#[test]
fn drag_disambiguates_right_click() {
    let mut h = Hold {
        key: 8,
        window: 1,
        start: 0,
        next: 0,
    };
    assert_eq!(h.poll(300, true), (true, 44));
    assert_eq!(h.poll(599, false), (false, 0));
    assert_eq!(h.poll(600, false), (true, 45));
}
