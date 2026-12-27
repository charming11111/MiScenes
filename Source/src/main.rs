#![windows_subsystem = "windows"]
mod battery;
mod desktop;
mod center;
mod input_guard;
mod field;
mod messenger;

mod tencent;
mod playback;
mod share;
mod flows;
mod updates;
mod history;
mod model;
mod pointer;
mod quarbor;
mod runtime;
mod settings;
mod wheel;
const AUTHOR: u32 = WM_APP + 43;
const REMOTE: u32 = WM_APP + 42;
mod smart;
mod universal;
mod view;
use model::*;
use std::{
    fs,
    mem::{size_of, zeroed},
    path::PathBuf,
    ptr::null_mut as nil,
    time::Instant,
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::{LibraryLoader::GetModuleHandleW, Threading::CreateMutexW},
    UI::{
        Input::{KeyboardAndMouse::*, *},
        Shell::*,
        WindowsAndMessaging::*,
    },
};
const TRAY: u32 = WM_APP + 1;
const CMD: u32 = WM_APP + 2;
const REMOTE_SCAN: usize = 0x4D53;
const PULSE: usize = 51;
fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
unsafe fn alert(h: HWND, s: &str) {
    MessageBoxW(h, w(s).as_ptr(), w("MiScenes").as_ptr(), MB_ICONINFORMATION);
}
unsafe extern "system" fn proc(h: HWND, m: u32, a: usize, b: isize) -> isize {
    if m >= 0xc000 && m == RegisterWindowMessageW(w("TaskbarCreated").as_ptr()) {
        PostMessageW(h, WM_APP + 3, 0, 0);
        return 0;
    }
    match m {
        WM_PAINT => {
            view::paint(h);
            0
        }
        WM_SETTINGCHANGE => {
            PostMessageW(h, WM_APP + 46, 0, 0);
            0
        }
        WM_ERASEBKGND => 1,
        WM_ACTIVATE => {
            InvalidateRect(h, nil(), 0);
            DefWindowProcW(h, m, a, b)
        }
        WM_CONTEXTMENU if a == h as usize && b == -1 => 0,
        WM_MOUSEMOVE => {
            view::hover(h, view::logical(b));
            0
        }
        WM_LBUTTONUP => {
            let id = view::hit(view::logical(b));
            if id != 0 {
                PostMessageW(h, CMD, id, 0);
            }
            0
        }
        WM_CLOSE => {
            PostMessageW(h, CMD, 81, 0);
            0
        }
        TRAY | WM_INPUT_DEVICE_CHANGE => {
            PostMessageW(h, m + 4096, a, b);
            0
        }
        WM_COMMAND => {
            PostMessageW(h, CMD, a, b);
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(h, m, a, b),
    }
}
unsafe fn is_remote(dev: HANDLE) -> bool {
    let mut n = 0;
    GetRawInputDeviceInfoW(dev, RIDI_DEVICENAME, nil(), &mut n);
    if n == 0 || n > 8192 {
        return false;
    }
    let mut buf = vec![0u16; n as usize + 1];
    GetRawInputDeviceInfoW(dev, RIDI_DEVICENAME, buf.as_mut_ptr().cast(), &mut n) != u32::MAX
        && remote(&String::from_utf16_lossy(&buf))
}
unsafe fn devices() -> Vec<usize> {
    let mut n = 0;
    let sz = size_of::<RAWINPUTDEVICELIST>() as u32;
    GetRawInputDeviceList(nil(), &mut n, sz);
    if n == 0 || n > 8192 {
        return vec![];
    }
    let mut list = vec![zeroed::<RAWINPUTDEVICELIST>(); n as usize];
    let got = GetRawInputDeviceList(list.as_mut_ptr(), &mut n, sz);
    if got == u32::MAX {
        return vec![];
    }
    list.iter()
        .take(got as usize)
        .filter(|d| d.dwType == RIM_TYPEKEYBOARD && is_remote(d.hDevice))
        .map(|d| d.hDevice as usize)
        .collect()
}

fn player_scan(action: usize) -> u16 {
    match action {
        4 => 0x4b,
        5 => 0x4d,
        10 => 0x01,
        _ => 0,
    }
}
unsafe fn player_press(action: usize) -> bool {
    let mut key: INPUT = zeroed();
    key.r#type = INPUT_KEYBOARD;
    key.Anonymous.ki.wScan = player_scan(action);
    key.Anonymous.ki.dwFlags = KEYEVENTF_SCANCODE
        | if action == 10 {
            0
        } else {
            KEYEVENTF_EXTENDEDKEY
        };
    if SendInput(1, &key, size_of::<INPUT>() as i32) != 1 {
        return false;
    }
    // A short, bounded press gives the player time to observe key-down.
    std::thread::sleep(std::time::Duration::from_millis(65));
    key.Anonymous.ki.dwFlags |= KEYEVENTF_KEYUP;
    SendInput(1, &key, size_of::<INPUT>() as i32) == 1
        || SendInput(1, &key, size_of::<INPUT>() as i32) == 1
}
#[test]
fn douyin_seek_codes() {
    unsafe {
        assert_eq!(
            MapVirtualKeyW(player_scan(10) as u32, MAPVK_VSC_TO_VK_EX),
            VK_ESCAPE as u32
        );
        for (a, vk) in [(4, VK_LEFT), (5, VK_RIGHT)] {
            assert_eq!(
                MapVirtualKeyW(0xe000 | player_scan(a) as u32, MAPVK_VSC_TO_VK_EX),
                vk as u32
            );
        }
    }
    let mut c = Config::default();
    c.upgrade();
    c.direct_upgrade();
    assert_eq!(c.scenes[0].keys[0], [20, 0, 0]);
    assert_eq!(c.scenes[0].keys[1], [21, 0, 0]);
    for (code, i, a) in [(0x50, 2, 4), (0x4f, 3, 5)] {
        let key = quarbor::key(&[1, 0, 0, code, 0, 0, 0, 0, 0]).unwrap();
        assert_eq!(c.codes[i], key);
        assert_eq!(c.scenes[0].keys[i][0], a);
    }
}
fn chat_keys(action: usize) -> &'static [u16] {
    match action {
        30 => &[VK_CONTROL, VK_PRIOR],
        31 => &[VK_CONTROL, VK_NEXT],
        32 => &[VK_CONTROL, 0x42],
        33 => &[VK_CONTROL, VK_MENU, 0x41],
        _ => &[],
    }
}
unsafe fn chat_shortcut(action: usize, fg: HWND) -> bool {
    send_keys(chat_keys(action), fg)
}
unsafe fn send_keys(keys: &[u16], fg: HWND) -> bool {
    let n = keys.len();
    if n == 0 || n > 4 || keys.iter().any(|k| GetAsyncKeyState(*k as i32) < 0) {
        return false;
    }
    let mut sequence: [INPUT; 8] = zeroed();
    for (i, &key) in keys.iter().chain(keys.iter().rev()).enumerate() {
        sequence[i].r#type = INPUT_KEYBOARD;
        sequence[i].Anonymous.ki.wVk = key;
        sequence[i].Anonymous.ki.dwFlags = if i >= n { KEYEVENTF_KEYUP } else { 0 }
            | if matches!(key, 33..=40 | 45 | 46 | 111) {
                KEYEVENTF_EXTENDEDKEY
            } else {
                0
            };
    }
    if GetForegroundWindow() != fg {
        return false;
    }
    let sent = SendInput((2 * n) as _, sequence.as_ptr(), size_of::<INPUT>() as _) as usize;
    if sent > 0 && sent < 2 * n {
        let rest = sent.min(2 * n - sent);
        SendInput(
            rest as _,
            sequence[2 * n - rest..].as_ptr(),
            size_of::<INPUT>() as _,
        );
    }
    sent == 2 * n
}
fn profile_mode(list:&str,exe:&str)->Option<String>{
    let native=matches!(exe,"codex.exe"|"chatgpt.exe");
    let mut fields=list.lines().find(|s|s.split('\t').next().is_some_and(|v|v.eq_ignore_ascii_case(exe)))?.split('\t');
    fields.next();
    match fields.next(){
        None=>Some(if native {"native"}else{"bridge"}.into()),
        Some(m @ ("keys"|"native"|"bridge"))=>Some(m.into()),
        _=>None,
    }
}
#[test]
fn old_and_new_voice_profiles(){
    let p="Codex.exe\nweixin.exe\ndoubao.exe\tkeys\t微信输入法\t165\tauto\n";
    assert_eq!(profile_mode(p,"codex.exe").as_deref(),Some("native"));
    assert_eq!(profile_mode(p,"weixin.exe").as_deref(),Some("bridge"));
    assert_eq!(profile_mode(p,"doubao.exe").as_deref(),Some("keys"));
    assert_eq!(profile_mode(p,"other.exe"),None);
    assert_eq!(profile_mode("codex.exe\tinvalid","codex.exe"),None);
}
fn task_action(idx:usize)->Option<usize>{
    match idx {0..=3=>Some(idx+2),4=>Some(22),6|7=>Some(10),_=>None}
}
const TAB_BACK:usize=0x3101;
const TAB_NEXT:usize=0x3102;
const TYPE_START:usize=0x3103;
const TYPE_CLOSE:usize=0x3104;
fn shell_hold(exe:&str,key:usize)->Option<[usize;3]> {
    match (exe,key) {
        ("startmenuexperiencehost.exe",0)=>Some([2,0,TAB_BACK]),
        ("startmenuexperiencehost.exe",1)=>Some([3,0,TAB_NEXT]),
        ("searchhost.exe"|"searchapp.exe",5)=>Some([TYPE_CLOSE,0,TYPE_START]),
        _=>None,
    }
}
#[test]
fn shell_hold_separates_short_and_long(){
    for (exe,k,short,long) in [("startmenuexperiencehost.exe",1,3,TAB_NEXT),("startmenuexperiencehost.exe",0,2,TAB_BACK),("searchhost.exe",5,TYPE_CLOSE,TYPE_START)] {
        let mut g=Gesture::default();let keys=shell_hold(exe,k).unwrap();
        assert_eq!(g.input(0,Some(true),keys,false),None);
        assert_eq!(g.input(60,Some(false),keys,false),Some(short));
        assert_eq!(g.input(100,Some(true),keys,false),None);
        assert_eq!(g.input(1500,None,keys,false),Some(long));
        assert_eq!(g.input(1510,Some(false),keys,false),None);
    }
    assert_eq!(shell_hold("chatgpt.exe",5),None);
}
fn shell_menu_key(exe:&str,idx:usize)->Option<u16>{
    if !matches!(exe,"startmenuexperiencehost.exe"|"searchhost.exe"|"searchapp.exe"){return None;}
    match idx {0=>Some(38),1=>Some(40),2=>Some(37),3=>Some(39),4=>Some(13),7|8=>Some(27),_=>None}
}
#[test]
fn start_menu_navigation(){
    for exe in ["startmenuexperiencehost.exe","searchhost.exe"]{
        assert_eq!([0,1,2,3,4,7,8].map(|i|shell_menu_key(exe,i).unwrap()),[38,40,37,39,13,27,27]);
        assert_eq!(shell_menu_key(exe,9),None);
    }
    assert_eq!(shell_menu_key("explorer.exe",8),None);
    assert_eq!(shell_menu_key("chatgpt.exe",8),None);
}
unsafe fn in_task_view(hwnd:HWND)->bool{
    let mut buf=[0u16;96];
    let n=GetClassNameW(hwnd,buf.as_mut_ptr(),96).max(0) as usize;
    let class=String::from_utf16_lossy(&buf[..n]);
    if class=="MultitaskingViewFrame" {return true}
    if class!="XamlExplorerHostIslandWindow"{return false}
    let n=GetWindowTextW(hwnd,buf.as_mut_ptr(),96).max(0) as usize;
    matches!(String::from_utf16_lossy(&buf[..n]).as_str(),"任务视图"|"工作檢視"|"Task View"|"Task view")
}
#[test]
fn task_controls(){
    assert_eq!([0,1,2,3,4,6,7].map(|i|VK[task_action(i).unwrap()]),[38,40,37,39,13,27,27]);
    assert_eq!(task_action(5),None);
}
#[test]
#[ignore = "Opens Windows Task View on an interactive desktop"]
fn task_view_live(){
    unsafe {
        assert!(!in_task_view(GetForegroundWindow()));
        assert!(send(flows::HOME));
        std::thread::sleep(std::time::Duration::from_millis(650));
        let target=GetForegroundWindow();
        assert!(in_task_view(target));
        for i in [3,2,7] {
            assert_eq!(target,GetForegroundWindow());
            assert!(send(task_action(i).unwrap()));
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        std::thread::sleep(std::time::Duration::from_millis(400));
        assert!(!in_task_view(GetForegroundWindow()));
    }
}
unsafe fn send(action: usize) -> bool {
    if action == 24 || action == flows::HOME {
        let (modifier,key)=if action==24 {(VK_MENU,VK_RETURN)}else{(VK_LWIN,VK_TAB)};
        let mut chord: [INPUT; 4] = zeroed();
        for (i, vk) in [modifier,key,key,modifier]
            .into_iter()
            .enumerate()
        {
            chord[i].r#type = INPUT_KEYBOARD;
            chord[i].Anonymous.ki.wVk = vk;
            chord[i].Anonymous.ki.dwFlags = if i >= 2 { KEYEVENTF_KEYUP } else { 0 }
                | if vk==VK_LWIN {KEYEVENTF_EXTENDEDKEY} else {0};
        }
        if GetAsyncKeyState(modifier as i32) < 0 || (action==flows::HOME &&
            [VK_CONTROL,VK_SHIFT,VK_MENU,VK_RWIN,VK_TAB].iter().any(|&v|GetAsyncKeyState(v as i32)<0)) {
            return false;
        }
        let sent = SendInput(4, chord.as_ptr(), size_of::<INPUT>() as i32);
        if sent > 0 && sent < 4 {
            SendInput(2, chord[2..].as_ptr(), size_of::<INPUT>() as i32);
        }
        return sent == 4;
    }
    let mut inp: [INPUT; 2] = zeroed();
    let count = if matches!(action, 20 | 21) {
        inp[0].r#type = INPUT_MOUSE;
        inp[0].Anonymous.mi.dwFlags = MOUSEEVENTF_WHEEL;
        inp[0].Anonymous.mi.mouseData = if action == 20 { 120 } else { (-120i32) as u32 };
        1
    } else {
        let vk = VK[action];
        if vk == 0 {
            return true;
        }
        for (i, x) in inp.iter_mut().enumerate() {
            x.r#type = INPUT_KEYBOARD;
            x.Anonymous.ki.wVk = vk;
            x.Anonymous.ki.dwFlags = if i == 1 { KEYEVENTF_KEYUP } else { 0 }
                | if matches!(vk,33..=40|166..=179) {
                    KEYEVENTF_EXTENDEDKEY
                } else {
                    0
                };
        }
        2
    };
    SendInput(count, inp.as_ptr(), size_of::<INPUT>() as i32) == count
}
struct App {
    home_session:usize,
    recall_target:Option<(usize,bool,Instant,usize,bool)>,
    scene_menu: Option<usize>,
    picker: Option<view::Picker>,
    player: runtime::Player,
    updates: updates::Checker,
    page_settings: usize,
    remote_ids:Vec<String>,
    remote_slot:usize,
    low_warned: bool,
    recent: std::collections::VecDeque<String>,
    panel_voice: bool,
    confirm: Option<(usize, Instant)>,
    stopping_voice: Option<usize>,
    mic_down_at: Option<(Instant,Option<usize>)>,
    last_submit: Option<(usize,Instant)>,
    pending_send: bool,
    erase_pipe: Option<std::process::ChildStdin>,
    voice_pipe: Option<std::process::ChildStdin>,
    power_start: Option<(Instant, bool)>,
    chat_scroll: Option<(usize, usize)>,
    author_busy: bool,
    waiting_erase: Option<(Instant,usize)>,
    waiting_hold: Option<(Instant,usize,bool)>,
    field: field::State,
    stream_pending: Option<(Instant, usize)>,
    battery: Option<u8>,
    settings: bool,
    prefs: settings::Prefs,
    autostart: Option<bool>,
    h: HWND,
    path: PathBuf,
    history: history::History,
    scene_top: usize,
    scene_wheel: i32,
    reconnecting: bool,
    seen: u16,
    key_id: usize,
    ctx: smart::Context,
    temporary_scene: Option<usize>,
    last_app: String,
    last_kind: Option<usize>,
    blocked: bool,
    test: bool,
    guard: Option<RECT>,
    raw_count: u64,
    started_for: usize,
    origin: [u16; 12],
    editing: usize,
    c: Config,
    paused: bool,
    learn: Option<Instant>,
    dev: Vec<usize>,
    direct: bool,
    desk: Option<desktop::Desk>,
    pointer: pointer::Pointer,
    wheel: wheel::Wheel,
    overview: bool,
    pressed: std::collections::HashSet<u16>,
    g: [Gesture; 12],
    clock: Instant,
    tip: NOTIFYICONDATAW,
}
impl App {
    fn remote_busy(&self,held_remote_key:bool)->bool{
        held_remote_key||self.power_start.is_some()||!self.pressed.is_empty()||self.g.iter().any(|g|g.busy())
                                ||self.author_busy||self.field.running||self.stream_pending.is_some()
                                ||self.voice_pipe.is_some()||self.waiting_hold.is_some()||self.pending_send
    }
    unsafe fn text(&self, id: i32, s: &str) {
        if id == 18 {
            view::status(self.h, s)
        }
        if id == 5 {
            SetDlgItemTextW(self.h, 5, w(s).as_ptr());
        }
    }
    unsafe fn key(&self) -> usize {
        self.key_id
    }
    unsafe fn showkey(&mut self) {
        self.learn = None;
        view::update(self);
    }
    unsafe fn refresh(&mut self) {
        self.erase_pipe.take();
        self.waiting_erase=None;
        self.waiting_hold=None;
        // The recording worker owns this binding until AUTHOR completes. A
        // transient foreground switch invalidates a queued send, not the worker.
        if self.stopping_voice.is_some(){voice_event("capture_refresh",self.pending_send as u128);}
        self.stopping_voice=active_capture(self.stopping_voice,self.author_busy,self.direct,self.paused,self.test);
        if self.stopping_voice.is_none(){self.mic_down_at=None;}
        self.pending_send = false;
        self.confirm = None;
        if !self.direct || self.paused || self.test {
            quarbor::remote_audio::finish(false);
            view::osd::finish_voice();
            self.voice_pipe.take();
        }
        self.cancel_power();
        self.player.cancel();
        self.restore_cursor();
        self.g = Default::default();
        self.showkey();
        let title = format!(
            "MiScenes · {}{}{}",
            if self.reconnecting {
                "等待重连 · "
            } else if self.pointer.active {
                "鼠标 · "
            } else if self.guard.is_some() {
                "防误触 · "
            } else if self.test {
                "检测 · "
            } else if !self.c.auto {
                "固定 · "
            } else if self.c.uniform { "全局 · " } else if self.blocked {
                "未匹配 · "
            } else {
                "自动 · "
            },
            self.c.scenes[self.c.selected].name,
            if self.paused {
                "（暂停）"
            } else if self.direct {
                " · 直连"
            } else {
                ""
            }
        );
        SetWindowTextW(self.h, w(&title).as_ptr());
        self.update_tip();
    }
    unsafe fn update_tip(&mut self) {
        let mut buf = [0u16; 96];
        let n = GetWindowTextW(self.h, buf.as_mut_ptr(), 96);
        let mut title = String::from_utf16_lossy(&buf[..n as usize]);
        if let Some(v) = self.battery {
            title.push_str(&format!(" · 电量 {v}%"));
        }
        self.tip.szTip = [0; 128];
        let title = w(&title);
        self.tip.szTip[..title.len()].copy_from_slice(&title);
        Shell_NotifyIconW(NIM_MODIFY, &self.tip);
    }
    unsafe fn commit(&mut self, mut new: Config) {
        new.prune();
        if self.c != new && self.c.valid() {
            if let Err(e) = self
                .c
                .save(&self.path.with_file_name("scenes.previous.json"))
            {
                alert(self.h, &format!("无法备份上次配置，未更改。{e}"));
                return;
            }
        }
        match new.save(&self.path) {
            Ok(()) => {
                self.history.record(&self.c, &new);
                self.scene_top = scene_top(self.scene_top, new.scenes.len(), new.selected);
                self.c = new;
                self.blocked = false;
                self.ctx = Default::default();
                self.text(18, "已保存 · Ctrl+Z 撤销，Ctrl+Y 重做");
            }
            Err(e) => alert(self.h, &format!("保存失败，已保留原配置。\n{e}")),
        }
        self.refresh()
    }
    unsafe fn toggle_guard(&mut self) {
        if let Some(r) = self.guard.take() {
            SetWindowPos(
                self.h,
                nil(),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOZORDER,
            );
            self.text(18, "已退出防误触，恢复正常映射");
        } else {
            let mut rect: RECT = zeroed();
            if GetWindowRect(self.h, &mut rect) == 0 {
                return;
            }
            let mut size = RECT {
                left: 0,
                top: 0,
                right: view::px(414),
                bottom: view::px(194),
            };
            AdjustWindowRect(&mut size, WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX, 0);
            let mut mi: MONITORINFO = zeroed();
            mi.cbSize = size_of::<MONITORINFO>() as u32;
            if GetMonitorInfoW(MonitorFromWindow(self.h, MONITOR_DEFAULTTONEAREST), &mut mi) == 0 {
                return;
            }
            let (width, height) = (size.right - size.left, size.bottom - size.top);
            self.guard = Some(rect);
            self.test = false;
            self.paused = false;
            ShowWindow(self.h, SW_RESTORE);
            SetWindowPos(
                self.h,
                nil(),
                mi.rcWork.right - width - 20,
                mi.rcWork.bottom - height - 20,
                width,
                height,
                SWP_NOZORDER,
            );
            SetForegroundWindow(self.h);
            SetFocus(self.h);
            self.text(18, "仅在小窗处于前台时发送媒体指令");
        }
        self.ctx = Default::default();
        self.refresh();
    }
    unsafe fn cmd(&mut self, id: usize, _notify: usize) {
        if flows::editing(){return}
        if !matches!(id, 400..=438 | 450..=460 | 46 | 47 | 83) {
            self.picker = None;
        }
        if id == 83 {
            self.battery_update();
            return;
        }
        if id == 81 {
            self.cmd(if self.prefs.exit { 63 } else { 17 }, 0);
            return;
        }
        let menu = self.scene_menu.take();
        if id == 580 { return; }
        if self.settings && matches!(id, 2 | 3 | 4 | 35 | 461 | 462 | 36 | 39 | 40 | 42 | 100..=139 | 600..=602 | 141) {
            self.settings = false;
        }
        let mut c = self.c.clone();
        let i = c.selected;
        if self.editing != 0 && !matches!(id, 30 | 31 | 5 | 21 | 22) {
            self.cmd(30, 0);
        }
        if self.guard.is_some() && !matches!(id, 0 | 5 | 21 | 22 | 39 | 63) {
            self.toggle_guard();
        }
        if self.pointer.active && matches!(id, 2 | 3 | 4 | 16 | 35 | 461 | 462 | 36 | 39 | 40 | 70 | 100..=139 | 600..=602 | 141) {
            self.leave_pointer_silently();
        }
        match id {
            70..=80 | 84..=99 | 300..=332 => self.preference(id),
            44 | 45
                if !self.pointer.active
                    && self.guard.is_none()
                    && !self.test
                    && self.learn.is_none() =>
            {
                let redo = id == 45;
                match self.history.restore(redo, &self.path, &mut self.c) {
                    Ok(true) => {
                        self.scene_top = scene_top(self.scene_top, self.c.scenes.len(), self.c.selected);
                        self.blocked = false;
                        self.ctx = Default::default();
                        self.refresh();
                        self.text(
                            18,
                            if redo {
                                "已重做并保存"
                            } else {
                                "已撤销并保存 · Ctrl+Y 可重做"
                            },
                        );
                    }
                    Ok(false) => self.text(
                        18,
                        if redo {
                            "没有可重做的操作"
                        } else {
                            "没有可撤销的操作"
                        },
                    ),
                    Err(e) => alert(self.h, &format!("未能保存更改，原设置已保留。\n{e}")),
                }
            }
            46 | 47 => {
                self.scene_top = self.scene_top.saturating_add_signed(if id == 46 { -1 } else { 1 })
                    .min(c.scenes.len().saturating_sub(10));
                view::update(self);
            }
            42 => self.pointer_mode(!self.pointer.active),
            43 if self.pointer.active => {
                self.pointer.speed = (self.pointer.speed + 1) % 3;
                view::update(self);
            }
            41 if c.scenes[i].kind == Some(0) => {
                let keys = &mut c.scenes[i].keys;
                let pair = [keys[0][0], keys[1][0]];
                if !matches!(pair, [2, 3] | [20, 21]) {
                    self.text(18, "上下键已有自定义设置，请在动作列表中修改");
                    return;
                }
                let (pair, manual, hint) = match (pair, c.manual_wheel) {
                    ([20, 21], false) => ([20, 21], true, "普通滚轮 · 将指针停在视频内"),
                    ([20, 21], true) => ([2, 3], false, "方向键 · 按下立即切换"),
                    _ => ([20, 21], false, "智能滚轮 · 自动定位视频区，再还原指针"),
                };
                keys[0][0] = pair[0];
                keys[1][0] = pair[1];
                c.manual_wheel = manual;
                self.commit(c);
                self.text(18, hint);
            }
            40 => {
                self.overview = !self.overview;
                self.showkey();
            }
            39 => self.toggle_guard(),
            142 | 500..=542 => {
                if id == 142 || id - 500 < c.scenes.len() {
                    self.scene_menu = Some(id);
                }
            }
            2 | 3 | 141 => {
                if id != 3 && c.scenes.len() >= 43 {
                    alert(self.h, "最多保存 43 个场景，请先删除不用的场景。");
                    return;
                }
                let target = menu.and_then(|m| m.checked_sub(500)).unwrap_or(i);
                if target >= c.scenes.len() { return; }
                self.editing = if id == 3 { 540 + target } else { id };
                self.text(5, if id == 3 { &c.scenes[target].name } else { "" });
                let edit = GetDlgItem(self.h, 5);
                ShowWindow(edit, SW_SHOW);
                SetFocus(edit);
                SendMessageW(edit, 0x00b1, 0, -1);
            }
            30 => {
                self.editing = 0;
                ShowWindow(GetDlgItem(self.h, 5), SW_HIDE);
                SetFocus(self.h);
            }
            31 if self.editing != 0 => {
                let id = self.editing;
                let mut b = [0; 128];
                let n = GetDlgItemTextW(self.h, 5, b.as_mut_ptr(), 128);
                let name = String::from_utf16_lossy(&b[..n as usize])
                    .trim()
                    .to_string();
                if name.is_empty() {
                    alert(self.h, "请先在名称框输入新名称。");
                    return;
                }
                if id >= 540 {
                    let Some(scene) = c.scenes.get_mut(id - 540) else { return; };
                    scene.name = name;
                } else {
                    c.add_scene(name, id == 2);
                }
                if !c.valid() {
                    alert(self.h, "请输入不重复的名称，最多 24 个字。");
                    return;
                }
                self.cmd(30, 0);
                self.commit(c);
            }
            4 => {
                let i = menu.and_then(|m| m.checked_sub(500)).unwrap_or(i);
                if i >= c.scenes.len() { return; }
                if c.scenes[i].kind.is_some() {
                    alert(self.h, "内置场景不能删除。");
                    return;
                }
                if !c.can_delete(i) {
                    alert(self.h, "至少保留一个场景。");
                    return;
                }
                if MessageBoxW(
                    self.h,
                    w(&format!("删除场景「{}」？", c.scenes[i].name)).as_ptr(),
                    w("确认删除").as_ptr(),
                    MB_YESNO | MB_DEFBUTTON2,
                ) == IDYES
                {
                    c.remove_custom(i);
                    self.commit(c)
                }
            }
            200..=211 if self.pointer.active => match id {
                205 => self.cmd(43, 0),
                206 | 207 => self.pointer_mode(false),
                _ => {
                    self.key_id = id - 200;
                    view::update(self)
                }
            },
            200..=211 => {
                self.overview = false;
                self.key_id = id - 200;
                self.showkey();
                self.text(18, "选择右侧动作即可修改，设置自动保存");
            }
            10..=12 => {
                self.learn = None;
                self.test = false;
                self.refresh();
                self.picker = Some(view::Picker::new(
                    id - 10,
                    c.scenes[i].keys[self.key()][id - 10],
                ));
                self.g = Default::default();
            }
            458..=460 => {
                if let Some(p)=self.picker.take().filter(|p|!p.global) {
                    c.scenes[i].policy[self.key()][p.slot]=(id-458) as u8;
                    self.commit(c);
                }
            }
            455|456 => self.edit_flow(id==455),
            457 => {
                let key=self.key();
                if let Some(p)=self.picker.as_mut(){
                    let global=!p.global;
                    *p=view::Picker::new(p.slot,if global{c.global[key][p.slot]}else{c.scenes[i].keys[key][p.slot]});
                    p.global=global;
                }
            }
            454 => {
                if let Some(p) = self.picker.as_mut() {
                    p.preview(36);
                }
            }
            453 => {
                if let Some(p) = self.picker.filter(|p| p.pending.is_some()) {
                    self.picker = None;
                    if p.global{c.global[self.key()][p.slot]=p.pending.unwrap();}else{c.scenes[i].policy[self.key()][p.slot]=1;c.scenes[i].keys[self.key()][p.slot] = p.pending.unwrap();}
                    self.commit(c);
                }
            }
            451 => {
                if let Some(pick) = self.picker.as_mut() {
                    pick.pending = None;
                    pick.recording = true;
                    SetFocus(self.h);
                }
            }
            400..=438 => {
                if let Some(pick) = self.picker.take() {
                    if (id == 435 && (self.key() != 7 || pick.slot != 0))
                        || (id == 429 && (self.key() != 5 || pick.slot != 0))
                        || id == 428 && (self.key() != 5 || pick.slot != 2)
                    {
                        return;
                    }
                    if pick.global{
                        if !matches!(id-400,0..=17|20..=26|36..=38){self.text(18,"此动作只适用于特定场景");return}
                        c.global[self.key()][pick.slot]=id-400;
                    }else{c.scenes[i].policy[self.key()][pick.slot]=1;c.scenes[i].keys[self.key()][pick.slot] = id - 400;}
                    if c != self.c {
                        self.commit(c)
                    } else {
                        self.refresh()
                    }
                }
            }
            450 => {
                if let Some(p) = self.picker.as_mut().filter(|p| p.capturing()) {
                    p.pending = None;
                    p.recording = false;
                } else {
                    self.picker = None;
                    self.refresh()
                }
            }
            32 => self.menu(),
            35 | 461 | 462 => {
                c.auto = id!=462;
                c.uniform = id==461;
                self.temporary_scene=None;
                self.g=Default::default();
                if c.uniform {if let Some(i)=c.scenes.iter().position(|s|s.kind==Some(10)){c.selected=i;}}
                self.blocked = false;
                self.ctx = Default::default();
                self.commit(c);
                self.text(
                    18,
                    if self.c.uniform {"全局模式 · 统一使用通用控制"} else if self.c.auto {
                        "智能模式已开 · 根据前台应用自动切换"
                    } else {
                        "智能模式已关 · 点击左侧场景固定按键"
                    },
                );
            }
            36 => {
                self.test = !self.test;
                self.raw_count = 0;
                self.seen = 0;
                self.ctx = Default::default();
                self.refresh();
                self.text(
                    18,
                    if self.test {
                        "检测中 · 请逐个按键，检测期间暂停映射"
                    } else {
                        "检测结束"
                    },
                );
            }
            37 => {
                let mut name = self.last_app.clone();
                if name.is_empty() {
                    alert(self.h, "先切换到目标应用停留一秒，再回到这里。");
                    return;
                }
                if let Some(scoped) = smart::browser_rule(&name, self.last_kind) {
                    let choice=MessageBoxW(self.h,w(&format!("只关联「{scoped}」这一类页面吗？\n选“是”仅匹配这一类，选“否”匹配整个浏览器。已有分类规则优先。")).as_ptr(),w("选择关联范围").as_ptr(),MB_YESNOCANCEL);
                    match choice {
                        IDYES => name = scoped,
                        IDNO => {}
                        _ => return,
                    }
                }
                let remove = c.scenes[i].apps.contains(&name);
                if MessageBoxW(
                    self.h,
                    w(&format!(
                        "{} {} 与「{}」的关联？",
                        if remove { "解除" } else { "建立" },
                        name,
                        c.scenes[i].name
                    ))
                    .as_ptr(),
                    w("应用规则").as_ptr(),
                    MB_YESNO,
                ) == IDYES
                {
                    c.bind(&name);
                    self.ctx = Default::default();
                    self.commit(c);
                }
            }
            38 => {
                let mut lines = Vec::new();
                for (j, s) in c.scenes.iter().enumerate() {
                    for e in &s.apps {
                        lines.push((j, e.clone()))
                    }
                }
                if lines.is_empty() {
                    alert(self.h, "还没有自定义规则。先打开目标程序，再返回这里关联。");
                    return;
                }
                let menu = CreatePopupMenu();
                for (n, (j, e)) in lines.iter().enumerate() {
                    AppendMenuW(
                        menu,
                        0,
                        n + 1,
                        w(&format!("解除   {}   →   {}", e, c.scenes[*j].name)).as_ptr(),
                    );
                }
                let mut pt = zeroed();
                GetCursorPos(&mut pt);
                let n = TrackPopupMenu(
                    menu,
                    TPM_RETURNCMD | TPM_RIGHTBUTTON,
                    pt.x,
                    pt.y,
                    0,
                    self.h,
                    nil(),
                );
                DestroyMenu(menu);
                if n > 0 {
                    let (j, e) = &lines[n as usize - 1];
                    c.scenes[*j].apps.retain(|x| x != e);
                    self.ctx = Default::default();
                    self.commit(c);
                }
            }

            33 => {
                c.scenes[i].keys[self.key()] = [0; 3];
                c.scenes[i].policy[self.key()] = [0; 3];
                self.commit(c);
            }
            14 => {
                if self.learn.is_some() {
                    self.showkey();
                    self.text(18, "已取消学习")
                } else {
                    self.learn = Some(Instant::now());
                    self.g = Default::default();
                    self.text(14, "取消学习");
                    self.text(18, "请在 10 秒内按一下对应遥控器按键 · 所有场景共享键值");
                    SetTimer(self.h, PULSE, 40, None);
                }
            }
            16 => {
                self.paused = !self.paused;
                self.ctx = Default::default();
                self.refresh();
                self.mode_notice(if self.paused {"映射已暂停"} else {"映射已恢复"});
            }
            17 => {
                ShowWindow(self.h, SW_HIDE);
            }
            82 => {
                self.cmd(21, 0);
                if !self.settings {
                    self.cmd(70, 0);
                }
            }
            21 => {
                ShowWindow(self.h, SW_RESTORE);
                SetForegroundWindow(self.h);
            }
            22 | 63 => {
                DestroyWindow(self.h);
            }
            100..=139 | 600..=602 => {
                let index=if id>=600{id-560}else{id-100};
                if index>=c.scenes.len(){return}
                c.choose_scene(index);
                if c.auto {
                    self.c.selected = c.selected;
                    self.scene_top = scene_top(self.scene_top, c.scenes.len(), c.selected);
                    self.blocked = false;
                    self.ctx = Default::default();
                    self.temporary_scene = None;
                    self.g = Default::default();
                    self.refresh();
                    self.text(18, "正在编辑场景 · 切回应用后自动匹配，关闭智能模式可固定");
                } else {
                    self.commit(c)
                }
            }
            _ => {}
        }
    }
}
impl App {
    unsafe fn menu(&mut self) {
        let m = CreatePopupMenu();
        AppendMenuW(
            m,
            if self.c.auto && !self.c.uniform { MF_CHECKED } else { 0 },
            35,
            w("智能模式 · 自动匹配前台应用").as_ptr(),
        );
        AppendMenuW(m,if self.c.uniform {MF_CHECKED}else{0},461,w("全局 · 通用控制").as_ptr());
        AppendMenuW(m,if !self.c.auto {MF_CHECKED}else{0},462,w("关闭 · 固定所选场景").as_ptr());
        AppendMenuW(m, MF_SEPARATOR, 0, nil());
        for (i, s) in self.c.scenes.iter().enumerate() {
            AppendMenuW(
                m,
                if i == self.c.selected { MF_CHECKED } else { 0 },
                if i<40{100+i}else{560+i},
                w(&s.name.replace("&", "&&")).as_ptr(),
            );
        }
        AppendMenuW(m, MF_SEPARATOR, 0, nil());
        for (id, name) in [
            (21, "打开窗口"),
            (82, "软件设置"),
            (
                307,
                if self.prefs.disable_voice {"语音已停用"} else if self.prefs.computer_mic {
                    "Codex 话筒 · 电脑默认"
                } else {
                    "Codex 话筒 · 遥控器内置"
                },
            ),
            (
                42,
                if self.pointer.active {
                    "退出鼠标模式"
                } else {
                    "鼠标模式"
                },
            ),
            (
                39,
                if self.guard.is_some() {
                    "退出防误触"
                } else {
                    "前台防误触"
                },
            ),
            (
                36,
                if self.test {
                    "结束检测"
                } else {
                    "按键检测"
                },
            ),
            (38, "管理应用关联"),
            (
                16,
                if self.paused {
                    "恢复映射"
                } else {
                    "暂停映射"
                },
            ),
            (22, "退出"),
        ] {
            AppendMenuW(m, MF_STRING, id, w(name).as_ptr());
        }
        let mut pt = zeroed();
        GetCursorPos(&mut pt);
        SetForegroundWindow(self.h);
        let id = TrackPopupMenu(
            m,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            pt.x,
            pt.y,
            0,
            self.h,
            nil(),
        );
        DestroyMenu(m);
        PostMessageW(self.h, WM_NULL, 0, 0);
        self.cmd(id as usize, 0);
    }
    unsafe fn sync(&mut self) {
        let fg=GetForegroundWindow() as usize;
        // Preserve only the stock OK gesture during an internal QQLive focus change.
        let keep_ok = self.ctx.exe=="qqlive.exe" && self.started_for==self.ctx.window
            && self.g[4].busy() && self.c.global[4]==[0;3]
            && self.c.scenes[self.c.selected].keys[4]==[1,22,0]
            && tencent::same_player(self.ctx.window,fg);
        let previous_ok=self.g[4];
        if self.ctx.window!=0 && fg!=self.ctx.window {
            let navigation=self.field.qq.transition(self.ctx.window,fg);
            self.field_on_switch();
            self.field.qq=navigation;
            self.waiting_hold=None;
            self.cancel_power();
            self.g=Default::default();
            self.stream_pending=None;
            self.erase_pipe.take();
            self.chat_scroll=None;
            self.confirm=None;
            if self.pending_send{voice_event("cancel_focus",1);}
            self.pending_send=false;
            // MiVoice checks the destination and tolerates transient focus changes
            // for 320 ms. Do not tear down the audio feed on a single focus event.
        }
        if self.pointer.active && (!self.c.universal.exclude.is_empty()||!self.c.universal.volume_only.is_empty())
            && smart::foreground(self.h).is_some_and(|c|self.c.universal.restricted(&c.exe)){
            self.leave_pointer_silently();
        }
        if self.pointer.active || flows::editing() {
            return;
        }
        if self.guard.is_some()
            || self.learn.is_some()
            || self.editing != 0
            || self.test
            || self.paused
        {
            return;
        }
        if self.scene_menu.is_some() {
            if GetForegroundWindow() == self.h { return; }
            self.scene_menu = None;
            view::update(self);
        }
        if self.picker.is_some() && GetForegroundWindow() != self.h {
            self.picker = None;
            view::update(self);
        }
        if self.picker.is_some_and(|p| p.capturing()) { return; }
        let Some(mut ctx) = smart::foreground(self.h) else {
            return;
        };
        if self.c.auto && ctx.fullscreen && matches!(ctx.site,Some("抖音"|"哔哩哔哩")) && !self.h.is_null() {
            SetTimer(self.h,playback::RECHECK,750,None);
        }
        if self.c.auto && !ctx.fullscreen && matches!(ctx.kind,Some(0|4)) {
            if let Some(site)=ctx.site {
                let key=center::playing_key(site);
                let check_play=self.c.scenes.iter().any(|s|s.apps.contains(&key));
                let geometry=site=="哔哩哔哩";
                if geometry || check_play {
                    let state=playback::active(self.h,&ctx,geometry,check_play);
                    playback::apply_state(&mut ctx,state);

                }
            }
        }
        if !ctx.exe.is_empty()
            && !matches!(
                ctx.exe.as_str(),
                "explorer.exe"
                    | "shellexperiencehost.exe"
                    | "searchhost.exe"
                    | "startmenuexperiencehost.exe"
                    | "applicationframehost.exe"
            )
        {
            self.last_app = ctx.exe.clone();
            self.last_kind = ctx.kind;
        }
        if self.temporary_scene == Some(ctx.window) && self.c.auto && ctx==self.ctx {return;}
        self.temporary_scene=None;
        let target = self.c.target(&ctx);
        let changed = ctx != self.ctx
            || target != Some(self.c.selected) && !self.blocked
            || target.is_none() != self.blocked;
        if !changed {
            return;
        }
        if self.home_session!=ctx.window{self.home_session=0;}
        let reset = self.ctx.window != ctx.window || self.ctx.exe != ctx.exe
            || self.ctx.site != ctx.site || target != Some(self.c.selected)
            || self.blocked != target.is_none();
        let restore_ok=keep_ok && ctx.window==fg && ctx.exe=="qqlive.exe"
            && target==Some(self.c.selected) && !self.blocked;
        self.ctx = ctx;
        self.blocked = target.is_none();
        if reset {
            self.g = Default::default();
            if restore_ok { self.g[4]=previous_ok; self.started_for=fg; }
            self.chat_scroll=None;
            self.erase_pipe.take();
            self.stream_pending=None;
            self.cancel_power();
        }
        if let Some(i) = target {
            if self.c.selected != i {
                self.scene_top = scene_top(self.scene_top, self.c.scenes.len(), i);
            }
            self.c.selected = i;
        }
        // A status-only change must not invalidate an in-flight Codex release.
        if !reset && matches!(self.ctx.exe.as_str(),"codex.exe"|"chatgpt.exe"){
            view::update(self);
            return;
        }
        self.refresh();
        if self.blocked {
            self.text(18, "未匹配应用 · 音量键调音量，菜单键播放暂停")
        } else if self.c.auto {
            self.text(
                18,
                &format!(
                    "自动匹配  ·  {}{}   →   {}",
                    self.ctx.site.unwrap_or(&self.ctx.exe),
                    if self.ctx.fullscreen {" · 全屏"} else if self.ctx.playing {" · 播放中"} else {""},
                    self.c.scenes[self.c.selected].name
                ),
            )
        }
    }
    fn voice_mode(&self) -> Option<String> {
        if self.prefs.computer_mic || !self.direct {return None;}
        let exe=self.ctx.exe.as_str();
        if exe=="mivoice.exe" {
            let mut buf=[0u16;96];
            let n=unsafe{GetWindowTextW(self.ctx.window as HWND,buf.as_mut_ptr(),96)}.max(0) as usize;
            return (String::from_utf16_lossy(&buf[..n])=="MiScenes · 5 秒收音测试").then(||"sample".into())
        }
        let path=self.path.with_file_name("mic-apps.txt");
        match fs::read_to_string(path) {
            Ok(list)=>profile_mode(&list,exe),
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>profile_mode("codex.exe\nchatgpt.exe",exe),
            _=>None,
        }
    }
    fn voice_authorized(&mut self)->bool {
        use std::os::windows::process::CommandExt;
        if self.prefs.disable_voice {return false}
        let Ok(local)=std::env::var("LOCALAPPDATA") else{return false};
        let file=std::path::Path::new(&local).join("MiScenes").join("voice-consent-v1.txt");
        match fs::read_to_string(file) {
            Ok(value) if value=="allow" => true,
            Ok(value) if value=="deny" => {
                unsafe{self.text(18,"语音授权已关闭 · 请在语音中心的隐私页开启");}
                false
            }
            _ => {
                // Never arm the audio pipe for the gesture that opened the prompt.
                let _=std::process::Command::new(self.path.with_file_name("MiVoice.exe"))
                    .arg("--consent").creation_flags(0x08000000).spawn();
                false
            }
        }
    }
    fn remote_allowed(&self)->bool{self.voice_mode().is_some()}
    fn use_stream(&self)->bool{
        if self.c.uniform{return false}
        match self.voice_mode().as_deref(){
            Some("sample")=>true,
            Some("native")=>!matches!(self.ctx.exe.as_str(),"codex.exe"|"chatgpt.exe"),
            Some("bridge"|"keys")=>true,
            _=>false,
        }
    }
    unsafe fn act(&mut self, a: usize, idx: usize) {
        let fg = GetForegroundWindow();
        if fg.is_null() || fg as usize != self.started_for || self.test || self.paused {
            return;
        }
        if self.guard.is_some() {
            if fg == self.h && matches!(a,6..=8|15..=17) {
                let ok = send(a);
                self.text(
                    18,
                    &format!(
                        "{}  ·  {}",
                        if ok { "已发送" } else { "发送失败" },
                        &action_name(a)
                    ),
                );
            }
            return;
        }
        if matches!(a,9|22) && idx==4 && self.ctx.exe=="qqlive.exe" && self.ctx.window==fg as usize && self.c.scenes[self.c.selected].apps.iter().any(|a|a=="qqlive.exe") && self.c.global[idx]==[0;3] {
            tencent::fullscreen(fg);return
        }
        if self.blocked && self.direct && self.c.auto && self.c.universal.enabled && self.ctx.window==fg as usize
            && self.c.global[idx]==[0;3] && shell_hold(&self.ctx.exe,idx).is_some_and(|keys|keys.contains(&a)){
            if [16,17,18,91,92].iter().any(|&key|GetAsyncKeyState(key)<0){return}
            match a{
                TAB_BACK|TAB_NEXT=>{
                    use std::os::windows::process::CommandExt;
                    let _=std::process::Command::new(self.path.with_file_name("MiVoice.exe"))
                        .arg((fg as usize).to_string()).arg(if a==TAB_NEXT{"--start-all"}else{"--start-pinned"})
                        .creation_flags(0x08000000).spawn();
                }
                TYPE_START=>{
                    if self.pressed.contains(&self.c.codes[5]){
                        if !self.author_busy {
                            self.stream_pending=Some((Instant::now()-std::time::Duration::from_millis(220),fg as usize));
                            SetTimer(self.h,PULSE,20,None);
                        }else{self.operation_notice("正在收尾 · 请稍候");}
                    }
                }
                TYPE_CLOSE=>{send_keys(&[27],fg);}
                2|3=>{send_keys(&[VK[a]],fg);}
                _=>{}
            }
            return
        }
        if self.c.system_scene() && fg!=self.h && matches!(a,2..=5|22|0x1209|0x1225|0x1226|0x1479|0x111b|0x1853|0x1332)
            && [16,17,18,91,92].iter().any(|&key|GetAsyncKeyState(key)<0) { self.g[idx]=Default::default();return; }
        if a==field::CHAT_TOGGLE {self.toggle_reading(fg);return}
        if a==desktop::OPEN {self.launch_desk(fg);return}
        if a==flows::HOME && self.prefs.home_task {
            if self.ctx.exe=="qqlive.exe" && self.ctx.window==fg as usize
                && tencent::task_view_from_player(fg) {return}
            if !send(a){self.operation_notice("无法打开任务视图");}
            return
        }
        if a==flows::HOME||a==flows::WAKE{
            if a==flows::HOME||self.pressed.contains(&self.c.codes[5]){self.recall(a==flows::WAKE);}
            return
        }
        if a>=flows::BASE {
            if fg!=self.h && (!self.blocked||!self.c.auto||self.c.global[idx].contains(&a)){self.run_flow(a,fg);}
            return
        }
        if a == 26 {
            self.pointer_mode(true);
            return;
        }
        let a = smart::resolve(a, &self.ctx.exe);
        if a < VK.len() && a != 24 && VK[a] != 0 && VK[a] == self.origin[idx] {
            self.text(18, "该按键已有相同的系统动作，已跳过重复发送");
            return;
        }
        if fg == self.h && !(self.direct && matches!(a, 6..=8)) {
            self.text(
                18,
                &format!("预览 · {}（切到目标应用后生效）", &action_name(a)),
            );
            return;
        }
        if self.blocked
            && !self.c.global[idx].contains(&a)
            && self.c.auto
            && !(self.direct && matches!(idx, 8..=10) && matches!(a, 6..=8|15))
        {
            return;
        }

        if self.direct && self.notepad_page(idx,self.effective(idx)) && self.ctx.window==fg as usize
            && (a==2+idx || a==11+idx) {
            let page=a==11+idx;
            for _ in 0..if page {1} else {2} {
                if !runtime::scroll_notepad(fg,idx==1,page) { self.g[idx]=Default::default(); break; }
            }
            return;
        }
        if self.direct
            && self.c.auto
            && !self.prefs.allow_edit
            && input_guard::sensitive(a, self.ctx.site.is_some() && matches!(self.ctx.kind,Some(0|1|4)))
            && fg != self.h
            && (runtime::editing(fg) || (smart::role(&self.ctx.exe,"",false)==Some(2)
                && (input_guard::editing(fg as usize) || GetForegroundWindow()!=fg)))
        {
            self.g[idx] = Default::default();
            self.text(18, "输入保护 · 已暂停可能影响文字的按键");
            return;
        }
        if matches!(a, 18 | 19) {
            if !self.c.auto {
                self.text(18, "场景已固定，请在左栏选择其他场景");
                return;
            }
            if self.ctx.window != fg as usize {return;}
            self.c.cycle(a == 18);
            self.temporary_scene=Some(self.ctx.window);
            self.scene_top=scene_top(self.scene_top,self.c.scenes.len(),self.c.selected);
            self.blocked=false;
            self.refresh();
            self.scene_notice();
            self.text(18,"临时切换 · 更换前台窗口后恢复智能匹配");
            return;
        }
        if GetForegroundWindow() == self.h && !matches!(a,6..=8|15..=17) {
            self.text(
                18,
                &format!("预览 · {}（请先切到目标应用）", &action_name(a)),
            );
            return;
        }
        if !matches!(a,6..=8|15..=17)
            && [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN]
                .iter()
                .any(|&k| GetAsyncKeyState(k as i32) < 0)
        {
            self.text(18, "组合键保护 · 请先松开键盘修饰键");
            return;
        }
        if let Some(keys) = shortcut(a) {
            if !send_keys(&keys, fg) {
                self.text(18, "快捷键未送达");
            }
            return;
        }
        if matches!(a, 36..=38) {
            let mut pt = POINT { x: 0, y: 0 };
            if GetCursorPos(&mut pt) != 0
                && GetAncestor(WindowFromPoint(pt), GA_ROOT) == fg
                && GetForegroundWindow() == fg
                && [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON]
                    .iter()
                    .all(|k| GetAsyncKeyState(*k as i32) >= 0)
            {
                pointer::send_mouse(
                    [
                        MOUSEEVENTF_LEFTDOWN,
                        MOUSEEVENTF_RIGHTDOWN,
                        MOUSEEVENTF_MIDDLEDOWN,
                    ][a - 36],
                    0,
                    0,
                );
            } else {
                self.text(18, "请将指针移到前台窗口内");
            }
            return;
        }
        let douyin = self.direct && self.c.scenes[self.c.selected].kind == Some(0);
        if matches!(a, 30..=34) {
            if self.direct
                && (!self.author_busy || (a==34 && idx==4 && self.stopping_voice==Some(fg as usize) && self.voice_pipe.is_none()))
                && matches!(self.ctx.exe.as_str(), "codex.exe" | "chatgpt.exe")
                && GetForegroundWindow() == fg
            {
                if a==34 && idx==4 && self.effective(5)==[29,0,28]
                    && (self.stopping_voice==Some(fg as usize) || self.confirm.is_some_and(|(win,t)|win==fg as usize && t.elapsed().as_secs()<60)) {
                    let marker=std::env::temp_dir().join(format!("MiScenes-row-{}.txt",fg as usize));
                    let navigating=std::fs::metadata(marker).and_then(|m|m.modified()).ok()
                        .and_then(|m|m.elapsed().ok()).is_some_and(|t|t.as_secs()<20);
                    if !navigating {voice_event("ok_submit",self.panel_voice as u128);self.act(29,5);return;}
                }
                if self.author_busy{return}
                if !matches!(a, 30 | 31) {
                    self.confirm = None;
                }
                self.restore_cursor();
                if matches!(a, 30 | 31 | 34) {
                    use std::os::windows::process::CommandExt;
                    let target = fg as usize;
                    let win = self.h as usize;
                    let Ok(path) = std::env::current_exe() else {
                        return;
                    };
                    self.author_busy = true;
                    std::thread::spawn(move || {
                        let status = std::process::Command::new(path.with_file_name("MiVoice.exe"))
                            .arg(target.to_string())
                            .arg(if a == 34 {
                                "--toggle"
                            } else if a == 30 {
                                "--prev"
                            } else {
                                "--next"
                            })
                            .creation_flags(0x08000000)
                            .status()
                            .ok()
                            .and_then(|x| x.code())
                            .unwrap_or(6);
                        PostMessageW(win as _, AUTHOR, (200 + status) as usize, target as isize);
                    });
                    return;
                }
                if chat_shortcut(a, fg) {
                    self.text(18, &action_name(a));
                } else {
                    self.text(18, "未送达对话快捷键");
                }
            }
            return;
        }
        if matches!(a, 28 | 29 | 35) {
            let deleting = a == 35;
            if deleting
                && (idx != 7
                    || self.c.scenes[self.c.selected].keys[7][0] != 35
                    || (!self.pressed.contains(&self.c.codes[7]) && !self.confirm.is_some_and(|(win,t)|win==fg as usize && t.elapsed().as_millis()<500)))
            {
                return;
            }
            let sending = a == 29;
            if sending
                && idx == 5
                && self.author_busy
                && self.stopping_voice == Some(fg as usize)
                && self.voice_pipe.is_none()
            {
                if self.pending_send{return;}
                self.pending_send = true;
                voice_event("queued_send",1);
                self.text(18, "等待听写结束后发送");
                return;
            }
            if deleting && self.author_busy && self.stopping_voice==Some(fg as usize)
                && !self.pressed.contains(&self.c.codes[5]) {
                self.waiting_erase=Some((Instant::now(),fg as usize));
                self.pending_send=false;
                SetTimer(self.h,PULSE,25,None);
                return;
            }
            if a==28 && idx==5 && self.author_busy && self.pressed.contains(&self.c.codes[5])
                && self.direct && matches!(self.ctx.exe.as_str(),"codex.exe"|"chatgpt.exe") {
                self.pending_send=false;
                self.waiting_hold=Some((Instant::now(),fg as usize,false));
                SetTimer(self.h,PULSE,25,None);
                return;
            }
            if (!deleting && idx != 5)
                || !self.direct
                || self.author_busy
                || !matches!(self.ctx.exe.as_str(), "codex.exe" | "chatgpt.exe")
                || (!deleting && self.mapped_keys(5)[2] != 28)
                || (!deleting && !sending && !self.pressed.contains(&self.c.codes[5]))
            {
                return;
            }
            let authorized = self.confirm.is_some_and(|(win, t)| win == fg as usize && t.elapsed().as_secs() < 60);
            if sending && !authorized {
                // Stray taps after Bluetooth wake must never submit an unverified draft.
                voice_event("tap_without_draft",0);
                self.text(18, "请先按住话筒听写");
                return;
            }
            // Keep the old timestamp until we know whether a new capture actually began.
            // Busy input is gated above and completion never auto-sends a failed capture.
            let target = fg as usize;
            use std::os::windows::process::CommandExt;
            self.restore_cursor();
            let Ok(path) = std::env::current_exe() else {
                return;
            };
            if !sending && !deleting && !self.voice_authorized(){return;}
            let remote_hold = !sending && !deleting && self.remote_allowed();
            let Ok(mut child) = std::process::Command::new(path.with_file_name("MiVoice.exe"))
                .env("MI_CODEX_WINDOWS",if self.prefs.codex_windows && !sending && !deleting {"1"}else{"0"})
                .env("MI_CUES", if self.prefs.silent_mic { "0" } else { "1" })
                .env(
                    "MI_LAUNCH_MS",
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis()
                        .to_string(),
                )
                .arg(target.to_string())
                .arg(if deleting {
                    if !authorized {
                        "--focused-erase"
                    } else if self.panel_voice {
                        "--erase-panel"
                    } else {
                        "--erase"
                    }
                } else if sending && self.panel_voice {
                    "--panel"
                } else if sending {
                    "--confirm"
                } else if remote_hold {
                    "--remote"
                } else {
                    "--hold"
                })
                .stdin(std::process::Stdio::piped())
                .creation_flags(0x08000000)
                .spawn()
            else {
                return;
            };
            self.stopping_voice = if sending || deleting {
                None
            } else {
                Some(target)
            };
            self.pending_send = false;
            if deleting {
                if self.pressed.contains(&self.c.codes[7]){self.erase_pipe = child.stdin.take();}else{drop(child.stdin.take());}
            } else {
                if remote_hold {
                    quarbor::remote_audio::arm(self.remote_slot,child.stdin.take().unwrap());
                } else {
                    self.voice_pipe = child.stdin.take();
                }
            }
            if !sending && !deleting && !self.prefs.hide_osd {view::osd::record(true);}
            self.author_busy = true;
            let win = self.h as usize;
            std::thread::spawn(move || {
                let started=Instant::now();
                let status = child.wait().ok().and_then(|s| s.code()).unwrap_or(6);
                if deleting {voice_event("erase",status as u128);} else {voice_event(if sending{"submit"}else{"dictation"},status as u128);voice_event("duration_ms",started.elapsed().as_millis());}
                PostMessageW(
                    win as _,
                    AUTHOR,
                    (if deleting {
                        140
                    } else if sending {
                        120
                    } else {
                        100
                    } + status) as usize,
                    target as isize,
                );
            });
            return;
        }
        if a == 27 {
            if self.author_busy || !douyin {
                return;
            }
            self.restore_cursor();
            let target = fg as usize;
            let win = self.h as usize;
            self.author_busy = true;
            self.text(18, "正在查找抖音作者…");
            std::thread::spawn(move || {
                use std::os::windows::process::CommandExt;
                let result = (|| -> Option<i32> {
                    let path = std::env::current_exe().ok()?.with_file_name("MiAuthor.exe");
                    let mut proc = std::process::Command::new(path)
                        .arg(target.to_string())
                        .arg("--open")
                        .creation_flags(0x08000000)
                        .spawn()
                        .ok()?;
                    for _ in 0..100 {
                        if let Ok(Some(status)) = proc.try_wait() {
                            return status.code();
                        }
                        std::thread::sleep(std::time::Duration::from_millis(40));
                    }
                    let _ = proc.kill();
                    let _ = proc.wait();
                    None
                })();
                let code = result.unwrap_or(11);
                PostMessageW(win as _, AUTHOR, code as usize, target as isize);
            });
            return;
        }
        if self.direct && self.c.auto && self.ctx.window==fg as usize
            && self.ctx.site==Some("动漫巴士") && matches!(self.c.scenes[self.c.selected].kind,Some(1|4))
            && self.c.global[idx]==[0;3] && ((idx==4 && matches!(a,1|9)) || (matches!(idx,2|3) && matches!(a,4|5))) {
            playback::episode_control(fg as usize,a);
            return;
        }
        let chat = self.direct
            && ((self.c.scenes[self.c.selected].kind == Some(9) && matches!(idx,9|10))
                || (idx<2 && (model::repeat_wheel(self.effective(idx)) || self.video_scroll(idx,self.effective(idx)))))
            && matches!(a, 20 | 21);
        if douyin && self.author_busy && matches!(a, 20 | 21) {
            return;
        }
        let ok = if chat || douyin && !self.c.manual_wheel && idx < 2 && matches!(a, 20 | 21) {
            if !self.target_wheel(fg, a, chat) {
                self.g[idx] = Default::default();
                self.text(18, "未翻页 · 请确认前台窗口未被遮挡，且没有拖动鼠标");
                return;
            }
            true
        } else if douyin && matches!(a, 4 | 5 | 10) {
            self.player.send(fg, a)
        } else {
            send(a)
        };
        if !ok {
            self.text(18, "发送失败 · 请检查目标程序是否以管理员身份运行")
        } else if douyin && matches!(a, 4 | 5 | 10 | 20 | 21) {
            self.text(18, &format!("{} · 已发送 {}", KEYS[idx], &action_name(a)));
        }
    }
    unsafe fn raw(&mut self, l: isize) {
        let mut r: RAWINPUT = zeroed();
        let mut n = size_of::<RAWINPUT>() as u32;
        if GetRawInputData(
            l as _,
            RID_INPUT,
            (&mut r as *mut RAWINPUT).cast(),
            &mut n,
            size_of::<RAWINPUTHEADER>() as u32,
        ) == u32::MAX
            || r.header.dwType != RIM_TYPEKEYBOARD
            || !self.dev.contains(&(r.header.hDevice as usize))
        {
            return;
        }
        let k = r.data.keyboard;
        let code = if k.VKey == 255 || k.VKey == 0 {
            0x8000 | k.MakeCode | ((k.Flags & 6) << 10)
        } else {
            k.VKey
        };
        self.edge(code, k.Flags & 1 == 0, k.MakeCode);
    }
    fn notepad_page(&self,k:usize,keys:[usize;3])->bool {
        k<2 && self.ctx.exe=="notepad.exe" && self.c.global[k]==[0;3]
            && (self.c.page_hold(k,keys) || (self.c.scenes[self.c.selected].kind==Some(universal::GENERAL)
                && keys==[2+k,0,0] && self.c.scenes[self.c.selected].policy[k]==[0;3]))
    }
    fn video_scroll(&self,k:usize,keys:[usize;3])->bool{
        k<2 && self.c.auto && !self.ctx.fullscreen && self.ctx.kind==Some(4)
            && smart::role(&self.ctx.exe,"",false)==Some(2)
            && self.c.scenes[self.c.selected].kind==Some(4)
            && self.c.global[k]==[0;3] && self.c.scenes[self.c.selected].policy[k]==[0;3]
            && keys==[2+k,0,0]
    }
    fn navigation(&mut self,k:usize,keys:[usize;3],t:u64,edge:Option<bool>)->Option<usize>{
        if self.video_scroll(k,keys) {
            self.g[k].video_input(t,edge,k)
        } else if self.c.page_hold(k,keys) || self.notepad_page(k,keys) {
            self.g[k].page_input(t,edge,k)
        } else {
            self.g[k].nav_input(t,edge,keys[0])
        }
    }
    unsafe fn edge(&mut self, code: u16, down: bool, scan: u16) {
        if down || self.c.codes[..2].contains(&code) {
            self.chat_scroll = None;
        }
        if down {self.waiting_erase=None;}
        if !down && self.c.codes[7] == code {
            self.erase_pipe.take();
        }
        if !down && self.c.codes[5] == code {
            if let Some((t,prior))=self.mic_down_at.take(){
                let ms=t.elapsed().as_millis();
                voice_event("mic_hold_ms",ms);
                let fg=GetForegroundWindow() as usize;
                // Only a second, separate press can queue an invocation. Never
                // reinterpret release of the original recording as consent to send.
                if closing_tap(prior,self.stopping_voice,fg,ms)
                    && self.started_for==fg && self.ctx.window==fg && self.author_busy
                    && self.direct && !self.paused && !self.test && !self.pointer.active
                    && self.guard.is_none() && self.desk.is_none() && self.learn.is_none()
                    && self.editing==0 && !flows::editing() && self.voice_pipe.is_none()
                    && self.waiting_hold.is_none() && self.pressed.contains(&code)
                    && matches!(self.ctx.exe.as_str(),"codex.exe"|"chatgpt.exe")
                    && self.effective(5)==[29,0,28] {
                    self.pressed.remove(&code);
                    self.g[5]=Default::default();
                    voice_event("closing_tap",ms);
                    self.act(29,5);
                    return;
                }
            }
            self.waiting_hold=None;
            if self.recall_target.is_some_and(|x|x.1){self.recall_target=None;KillTimer(self.h,64);}
            self.stream_pending = None;
            self.release_draft();
            quarbor::remote_audio::finish(true);
            view::osd::transcribe();
            if let Some(mut pipe) = self.voice_pipe.take() {
                use std::io::Write;
                let _ = pipe.write_all(&[1]);
            }
        }
        if down && self.c.codes[5] != code {
            self.waiting_hold=None;
            self.pending_send = false;
        }
        if down {
            if !self.pressed.insert(code) {
                return;
            }
        } else {
            self.pressed.remove(&code);
        }
        if flows::editing(){return}
        if down && code==self.c.codes[7] && flows::interrupt(){
            self.g[7]=Default::default();
            self.text(18,"正在中止组合操作");
            return;
        }
        if self.direct && !self.test && self.learn.is_none()
            && (!self.c.universal.exclude.is_empty() || !self.c.universal.volume_only.is_empty()) {
            if let Some(ctx)=smart::foreground(self.h) {
                if self.c.universal.restricted(&ctx.exe){
                    self.g=Default::default();
                    self.cancel_power();
                    self.stream_pending=None;
                    self.desk.take();
                    if self.pointer.active { self.leave_pointer_silently(); }
                    if down && self.c.universal.volume_only.contains(&ctx.exe) && !self.paused && !self.test
                        && GetForegroundWindow() as usize==ctx.window {
                        if code==self.c.codes[9]{send(6);}
                        if code==self.c.codes[10]{send(7);}
                    }
                    return;
                }
            }
        }
        if self.desk.is_some(){self.desk_key(code,down);return}
        if down {
            self.raw_count += 1;
        }
        if GetForegroundWindow() == self.h && (self.scene_menu.is_some() || self.picker.is_some_and(|p| p.capturing())) {
            self.cancel_power();
            return;
        }
        if self.direct && code == quarbor::CODES[11] && self.c.codes[11] == code
            && !self.test && self.learn.is_none()
        {
            if down { self.sync(); }
            if self.c.mapped(11)==[0;3] {
                if self.paused || self.editing!=0 || self.guard.is_some() || self.picker.is_some(){
                    self.cancel_power();
                } else if down {
                    self.power_start=Some((Instant::now(),false));
                    if !self.prefs.disable_lock { SetTimer(self.h,POWER_TIMER,20,None); }
                } else {
                    self.power_tick(true);
                }
                return;
            }
        }
        if self.picker.is_some() {
            if GetForegroundWindow() == self.h {
                return;
            }
            self.picker = None;
            view::update(self);
        }
        if self.pointer.active {
            if let Some(i) = self.c.codes.iter().position(|&v| v == code) {
                self.pointer_key(i, down);
            }
            return;
        }
        if self.test && self.learn.is_none() {
            if down {
                let idx = self.c.codes.iter().position(|&v| v == code);
                if let Some(i) = idx {
                    self.seen |= 1 << i;
                    self.key_id = i;
                }
                self.text(
                    18,
                    &format!(
                        "已检测 {}/12 · {} · 第 {} 次 · 键码 0x{:02X}",
                        self.seen.count_ones(),
                        idx.map(|i| KEYS[i]).unwrap_or("未绑定"),
                        self.raw_count,
                        if self.direct { code & 255 } else { scan }
                    ),
                );
                view::update(self);
            }
            return;
        }
        if down || self.g.iter().any(|g| g.busy()) {
            self.sync();
        }
        let current = GetForegroundWindow() as usize;
        if current != self.started_for {
            self.g = Default::default();
            self.started_for = current;
        }
        if self.learn.is_some() {
            if !down {
                return;
            }
            let mut c = self.c.clone();
            let idx = self.key();
            self.showkey();
            if let Some(other) = c.codes.iter().position(|&v| v == code) {
                if other != idx {
                    if MessageBoxW(
                        self.h,
                        w(&format!(
                            "此键原为「{}」，与「{}」交换键值？",
                            KEYS[other], KEYS[idx]
                        ))
                        .as_ptr(),
                        w("校准实体按键").as_ptr(),
                        MB_YESNO | MB_DEFBUTTON2,
                    ) != IDYES
                    {
                        return;
                    }
                    c.codes[other] = c.codes[idx];
                }
            }
            c.codes[idx] = code;
            self.commit(c);
            return;
        }
        let Some(idx) = self.c.codes.iter().position(|&x| x == code) else {
            self.text(
                18,
                &format!("收到未绑定键值 0x{code:02X} · 选中实体键后点「学习按键」"),
            );
            return;
        };
        if down {
            if self.recent.len() >= 6 {
                self.recent.pop_back();
            }
            self.recent.push_front(format!(
                "{}  ·  {}  ·  {}",
                self.clock.elapsed().as_secs(),
                self.c.scenes[self.c.selected].name,
                KEYS[idx]
            ));
            self.text(18, &format!("最近按键 · {}   0x{code:02X}", KEYS[idx]));
        }
        if down && GetForegroundWindow() == self.h && self.editing == 0 {
            self.key_id = idx;
            view::update(self);
        }
        if self.paused || self.editing != 0 {
            return;
        }
        if self.guard.is_some() && GetForegroundWindow() != self.h {
            return;
        }
        if self.prefs.disable_voice && idx==5 && self.c.global[5]==[0;3] {
            if down {self.operation_notice("语音已停用 · 设置 → 入门 → 配置向导");}
            return;
        }
        if self.open_edge(idx,down,current){return;}
        if self.tencent_edge(idx,down,current){return;}
        if self.field_edge(idx,down,current){return;}
        if self.direct && self.c.auto && self.c.universal.enabled && self.guard.is_none()
            && self.ctx.window==current && self.blocked && self.c.global[idx]==[0;3] {
            if let Some(keys)=shell_hold(&self.ctx.exe,idx){
                if let Some(action)=self.g[idx].input(self.clock.elapsed().as_millis() as u64,Some(down),keys,false){
                    self.act(action,idx);
                }
                SetTimer(self.h,PULSE,25,None);
                return;
            }
            if let Some(vk)=shell_menu_key(&self.ctx.exe,idx){
                self.g[idx]=Default::default();
                if down && ![16,17,18,91,92].iter().any(|&key|GetAsyncKeyState(key)<0){
                    send_keys(&[vk],current as HWND);
                }
                return;
            }
        }
        if self.direct && self.guard.is_none() && in_task_view(current as HWND) {
            self.g=Default::default();
            if down && GetForegroundWindow() as usize==current {
                if let Some(action)=task_action(idx){send(action);}
            }
            return;
        }
        if idx == 5 && self.c.scenes[self.c.selected].policy[5][2]==0 && (self.ctx.exe=="mivoice.exe" || self.c.global[5]==[0;3])
            && self.guard.is_none()
            && self.ctx.window == current
            && current != self.h as usize
            && self.use_stream()
        {
            if down && !self.author_busy {
                self.stream_pending = Some((Instant::now(), current));
                SetTimer(self.h, PULSE, 20, None);
            }
            return;
        }
        self.origin[idx] = code;
        let a=self.effective(idx);
        if self.direct && self.guard.is_none() && a == [26, 0, 0] {
            if down {
                self.pointer_mode(true);
            }
            return;
        }
        if self.direct && idx == 7 && a == [35, 0, 0] && self.guard.is_none() {
            if down {
                self.act(35, 7);
            }
            return;
        }
        if self.direct && self.guard.is_none() && !self.blocked && (self.c.nav_repeat(idx,a)||self.video_scroll(idx,a)) {
            let now=self.clock.elapsed().as_millis() as u64;
            if let Some(action)=self.navigation(idx,a,now,Some(down)){self.act(action,idx);}
            if down{SetTimer(self.h,PULSE,25,None);}
            return;
        }
        if self.direct && self.guard.is_none() && smart::immediate(idx, a) {
            if down {
                self.act(a[0], idx);
            }
            return;
        }
        if a == [0; 3] {
            return;
        }
        if idx == 5 && down && a == [29, 0, 28] {
            voice_event("mic_down",if self.stopping_voice==Some(current){1}else if self.author_busy{2}else{0});
            self.mic_down_at=Some((Instant::now(),self.stopping_voice.filter(|&w|w==current)));
            self.g[idx].voice_followup = self.stopping_voice == Some(current)
                || self.last_submit.is_some_and(|(win,at)|win==current && at.elapsed().as_millis()<1200)
                || self
                    .confirm
                    .is_some_and(|(win, t)| win == current && t.elapsed().as_secs() < 60);
        }
        if let Some(action) = self.g[idx].input(
            self.clock.elapsed().as_millis() as u64,
            Some(down),
            a,
            self.direct && matches!(idx, 9 | 10),
        ) {
            self.act(action, idx)
        }
        SetTimer(self.h, PULSE, 30, None);
    }
    unsafe fn tick(&mut self) {
        if let Some((t,h))=self.waiting_erase {
            if self.ctx.window!=h || GetForegroundWindow() as usize!=h || self.started_for!=h || self.paused
                || !self.direct || t.elapsed().as_millis()>2500 || self.effective(7)[0]!=35 {
                self.waiting_erase=None;
            }else if !self.author_busy {
                self.waiting_erase=None;
                if self.confirm.is_some_and(|(win,_)|win==h) {
                    self.act(35,7);
                }
            }
        }
        if let Some((at,target,notified))=self.waiting_hold {
            let valid=self.direct && !self.paused && !self.test && !self.pointer.active
                && self.guard.is_none() && !flows::editing() && self.learn.is_none()
                && self.ctx.window==target && self.started_for==target
                && self.pressed.contains(&self.c.codes[5]) && self.effective(5)[2]==28;
            match resume_hold(valid,target,GetForegroundWindow() as usize,at.elapsed().as_millis(),self.author_busy){
                Some(start)=>{
                    self.waiting_hold=None;
                    voice_event(if start{"resumed"}else{"cancelled"},at.elapsed().as_millis());
                    if start {self.act(28,5);}
                    else if valid && !self.prefs.quiet_voice {self.operation_notice("未开始录音 · 请松开后重试");}
                }
                None if queue_notice(at.elapsed().as_millis(),notified,self.prefs.quiet_voice)=>{
                    self.waiting_hold=Some((at,target,true));
                    self.operation_notice("上一段正在结束 · 请按住等开始音");
                }
                None=>{}
            }
        }
        self.field_tick();
        if let Some((t, target)) = self.stream_pending {
            if self.author_busy
                || self.paused
                || self.test
                || self.guard.is_some()
                || self.pointer.active
                || self.learn.is_some()
                || GetForegroundWindow() as usize != target
                || !self.pressed.contains(&self.c.codes[5])
            {
                self.stream_pending = None;
                self.field_result(102);
            } else if t.elapsed().as_millis() >= 220 {
                self.stream_pending = None;
                use std::os::windows::process::CommandExt;
                let search=self.c.auto && self.c.universal.enabled && self.blocked &&
                    self.ctx.window==target && shell_hold(&self.ctx.exe,5).is_some();
                let field=self.field.running;
                if (field || search || self.use_stream()) && !self.voice_authorized(){
                    self.field_result(102);
                } else if field || search || self.use_stream() {
                    if let Ok(mut child) =
                        std::process::Command::new(self.path.with_file_name("MiVoice.exe"))
                            .env("MI_CUES", if self.prefs.silent_mic { "0" } else { "1" })
                            .arg(target.to_string())
                            .env("MI_LAUNCH_MS",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis().to_string())
                            .env("MI_OPEN_PROMPT",if field&&self.open_code(target as usize){"1"}else{"0"})
                            .env("MI_QQ_SEARCH",if field&&self.tencent_voice(){"1"}else{"0"})
                            .env("MI_FIELD_SUBMIT",if search||field&&self.field_submit(){"1"}else{"0"})
                            .arg(if field {if self.prefs.computer_mic {"--field-pc"}else{"--field"}}else if search{if self.prefs.computer_mic{"--field-pc"}else{"--search-voice"}}else{"--stream"})
                            .stdin(std::process::Stdio::piped())
                            .creation_flags(0x08000000)
                            .spawn()
                    {
                        self.author_busy = true;
                        if !self.prefs.hide_osd {view::osd::record(false);}
                        if (field||search) && self.prefs.computer_mic {self.voice_pipe=child.stdin.take();}else{quarbor::remote_audio::arm(self.remote_slot,child.stdin.take().unwrap());}
                        let win = self.h as usize;
                        std::thread::spawn(move || {
                            let status = child.wait().ok().and_then(|s| s.code()).unwrap_or(6);
                            PostMessageW(
                                win as _,
                                AUTHOR,
                                (100 + status) as usize,
                                target as isize,
                            );
                        });
                    } else {
                        self.field_result(106);
                        self.operation_notice("未能启动语音组件 · 请检查 MiVoice.exe");
                    }
                }
            }
        }
        if self.pointer.active {
            self.home_exit(None);
            return;
        }
        if let Some(start) = self.learn {
            if start.elapsed().as_secs() >= 10 {
                self.showkey();
                self.text(18, "学习已超时 · 请检查遥控器连接")
            } else {
                return;
            }
        }
        if self.g[4].busy() && self.ctx.exe=="qqlive.exe" && GetForegroundWindow() as usize != self.started_for {
            self.sync();
        }
        if GetForegroundWindow() as usize != self.started_for {
            self.g = Default::default();
            self.erase_pipe.take();
            self.chat_scroll=None;
        }
        let t = self.clock.elapsed().as_millis() as u64;
        for i in 0..12 {
            // Wait for the previous sidebar move without accumulating repeats.
            if self.author_busy && matches!(self.c.scenes[self.c.selected].keys[i], [30 | 31, 0, 0])
            {
                continue;
            }
            let keys=self.effective(i);
            if self.direct && self.guard.is_none() && !self.blocked && (self.c.nav_repeat(i,keys)||self.video_scroll(i,keys)){
                if !self.pressed.contains(&self.c.codes[i]){self.g[i]=Default::default();continue;}
                if let Some(action)=self.navigation(i,keys,t,None){self.act(action,i);}
                continue;
            }
            let seek_gap=if self.direct && matches!(i,2|3) && self.c.scenes[self.c.selected].kind==Some(0) {240}else{300};
            if let Some(a) = self.g[i].input_with_seek_gap(
                t,None,keys,
                self.direct && matches!(i, 9 | 10),seek_gap,
            ) {
                if matches!(a, 30 | 31)
                    && self.direct
                    && !self.paused
                    && !self.test
                    && !self.blocked
                    && matches!(self.ctx.exe.as_str(), "codex.exe" | "chatgpt.exe")
                    && self.started_for == GetForegroundWindow() as usize
                {
                    if self.chat_scroll == Some((self.started_for, a)) {
                        self.target_wheel(GetForegroundWindow(), a - 10, true);
                        continue;
                    }
                    let title = w(&format!("MiScenes Selection {}", self.started_for));
                    let ring = FindWindowW(nil(), title.as_ptr());
                    if !ring.is_null()
                        && PostMessageW(ring, WM_APP + 81, a, self.started_for as isize) != 0
                    {
                        continue;
                    }
                }
                self.act(a, i);
            }
        }
        if !self.field_busy() && self.waiting_erase.is_none() && self.waiting_hold.is_none() && self.stream_pending.is_none() && self.g.iter().all(|x| !x.busy()) {
            KillTimer(self.h, PULSE);
        }
    }
}
// Never resume a released hold or switch the destination of a recording.
fn active_capture(owner:Option<usize>,busy:bool,direct:bool,paused:bool,test:bool)->Option<usize>{
    owner.filter(|_|busy && direct && !paused && !test)
}
#[test]
fn capture_outlives_refresh_but_not_disconnect(){
    let owner=active_capture(Some(7),true,true,false,false);
    assert!(closing_tap(owner,owner,7,202));
    assert!(!closing_tap(owner,owner,8,202));
    assert_eq!(active_capture(owner,false,true,false,false),None);
    assert_eq!(active_capture(owner,true,false,false,false),None);
    assert_eq!(active_capture(owner,true,true,true,false),None);
    assert_eq!(active_capture(owner,true,true,false,true),None);
}
fn closing_tap(prior:Option<usize>,stopping:Option<usize>,fg:usize,ms:u128)->bool{
    fg!=0 && prior==Some(fg) && stopping==prior && ms<350
}
#[test]
fn closing_tap_requires_second_press_in_original_window(){
    for ms in [74,92,142,196,349] {
        assert!(closing_tap(Some(7),Some(7),7,ms));
        assert!(!closing_tap(None,Some(7),7,ms));
        assert!(!closing_tap(Some(7),None,7,ms));
        assert!(!closing_tap(Some(7),Some(7),8,ms));
        assert!(!closing_tap(Some(7),Some(8),8,ms));
    }
    assert!(!closing_tap(Some(7),Some(7),7,350));
}
fn voice_event(event:&str,value:u128){
    // Only timing and result codes. No audio, window titles or draft text.
    use std::io::Write;
    let Some(dir)=std::env::var_os("LOCALAPPDATA") else{return};
    let path=std::path::PathBuf::from(dir).join("MiScenes").join("voice-events.log");
    let full=path.metadata().is_ok_and(|m|m.len()>65536);
    if let Ok(mut file)=std::fs::OpenOptions::new().create(true).write(true).truncate(full).append(!full).open(path){
        let ms=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis();
        let _=writeln!(file,"{ms} {event} {value}");
    }
}
// These failures occurred before any Send action or new dictation was invoked.
// A retry still has to pass the original 60 s deadline, conversation and editor checks.
fn keep_voice_confirmation(code:usize)->bool{
    matches!(code,124|128|131|132|134|140..=150|156)
}
#[test]
fn rejected_submit_then_empty_press_can_retry(){
    let mut allowed=true;
    for code in [124,156,131,132,134,128]{
        allowed &=keep_voice_confirmation(code);
        assert!(allowed);
    }
    for code in [102,109,112,120,126,129,133,151,152]{
        assert!(!keep_voice_confirmation(code));
    }
}
fn queue_notice(ms:u128,notified:bool,quiet:bool)->bool{ms>=800 && !notified && !quiet}
#[test]
fn repeated_mic_taps_do_not_start_new_capture(){
    let keys=[29,0,28];
    let mut g=Gesture::default();
    for t in [0,290,580]{
        g.voice_followup=true;
        assert_eq!(g.input(t,Some(true),keys,false),None);
        assert_eq!(g.input(t+200,None,keys,false),None);
        assert_eq!(g.input(t+250,Some(false),keys,false),Some(29));
    }
    assert_eq!(g.input(900,Some(true),keys,false),None);
    assert_eq!(g.input(1250,None,keys,false),Some(28));
    assert_eq!(g.input(1800,Some(false),keys,false),None);
}
#[test]
fn quiet_brief_voice_queue(){
    assert!(!queue_notice(799,false,false));
    assert!(queue_notice(800,false,false));
    assert!(!queue_notice(900,true,false));
    assert!(!queue_notice(900,false,true));
}
fn resume_hold(valid:bool,target:usize,fg:usize,ms:u128,busy:bool)->Option<bool>{
    if !valid || target==0 || fg!=target || ms>4000 {Some(false)}
    else if busy {None} else {Some(true)}
}
#[test]
fn next_recording_waits_only_while_held(){
    assert_eq!(resume_hold(true,7,7,500,true),None);
    assert_eq!(resume_hold(true,7,7,1800,false),Some(true));
    assert_eq!(resume_hold(false,7,7,1800,false),Some(false));
    assert_eq!(resume_hold(true,7,8,1800,false),Some(false));
    assert_eq!(resume_hold(true,7,7,4100,false),Some(false));
}
const POWER_TIMER:usize=65;
const LOCK_MS:u128=2000;
#[derive(Debug,PartialEq)]
enum PowerAction { Wait, Warn, Mute, Cancel, Lock }
fn power_action(ms:u128,released:bool,warned:bool,enabled:bool)->PowerAction {
    use PowerAction::*;
    match () {
        _ if enabled && ms>=LOCK_MS => Lock,
        _ if released && ms<600 => Mute,
        _ if released || !enabled => Cancel,
        _ if !warned && ms>=1000 => Warn,
        _ => Wait,
    }
}
impl App {
    unsafe fn cancel_power(&mut self) {
        KillTimer(self.h,POWER_TIMER);
        if self.power_start.is_some_and(|(_,warned)|warned) { view::osd::clear_warning(); }
        self.power_start=None;
    }
    unsafe fn power_tick(&mut self,released:bool) {
        let Some((start,warned))=self.power_start else{return};
        if !self.direct || self.paused || self.test || self.learn.is_some() || self.guard.is_some()
            || self.editing!=0 || self.picker.is_some() || flows::editing() || self.c.mapped(11)!=[0;3]
            || (!released && !self.pressed.contains(&self.c.codes[11])) {
            self.cancel_power();
            return;
        }
        let policy=self.c.scenes[self.c.selected].policy[11];
        let action=power_action(start.elapsed().as_millis(),released,warned,!self.prefs.disable_lock && policy[2]==0);
        if action==PowerAction::Wait{return}
        if action==PowerAction::Warn{
            self.power_start=Some((start,true));
            if !self.prefs.hide_osd {view::osd::lock_warning();}
            return;
        }
        // Consume the gesture before locking. A later release cannot toggle mute.
        self.cancel_power();
        match action {
            PowerAction::Mute=>{if policy[0]==0 && send(8){self.text(18,"电源 · 已切换静音");}}
            PowerAction::Lock=>{
                self.end_drag();
                self.stop_motion();
                self.restore_cursor();
                self.player.cancel();
                if windows_sys::Win32::System::Shutdown::LockWorkStation()==0 {
                    self.text(18,"Windows 未接受锁屏请求");
                    if !self.prefs.hide_osd {view::osd::notice("锁屏未成功");}
                }
            }
            PowerAction::Cancel if warned && !self.prefs.hide_osd=>view::osd::notice("已取消锁屏"),
            _=>{}
        }
    }
}
#[test]
fn power_threshold(){
    use PowerAction::*;
    assert_eq!(power_action(599,true,false,true),Mute);
    assert_eq!(power_action(600,true,false,true),Cancel);
    assert_eq!(power_action(1000,false,false,true),Warn);
    assert_eq!(power_action(1500,false,true,true),Wait);
    assert_eq!(power_action(1999,true,true,true),Cancel);
    assert_eq!(power_action(2000,false,true,true),Lock);
    assert_eq!(power_action(2001,true,true,true),Lock);
    assert_eq!(power_action(2000,false,false,false),Cancel);
    assert_eq!(power_action(250,true,false,false),Mute);
}
fn main() {
    use std::os::windows::process::CommandExt;
    unsafe {
        use windows_sys::Win32::UI::HiDpi::*;
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_SYSTEM_AWARE);
        view::set_dpi(GetDpiForSystem());
        let inst = GetModuleHandleW(nil());
        let mutex = CreateMutexW(nil(), 0, w("Local\\MiScenes_2717_32B8_v1").as_ptr());
        let already = GetLastError() == ERROR_ALREADY_EXISTS;
        let cls = w("MiScenesRust_2717");
        if mutex.is_null() || already {
            let old = FindWindowW(cls.as_ptr(), nil());
            if !old.is_null() && !std::env::args().any(|a| a == "--login") {
                ShowWindow(old, SW_RESTORE);
                SetForegroundWindow(old);
            }
            return;
        }
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::process::Command::new(exe.with_file_name("MiVoice.exe"))
                .arg("--recover")
                .creation_flags(0x08000000)
                .spawn();
        }
        let path = std::env::current_exe()
            .unwrap()
            .with_file_name("scenes.json");
        let remote = path.with_file_name("remote.json");
        let use_q = remote.is_file();
        if !use_q && path.with_file_name("require-binding").exists() {
            alert(
                nil(),
                "请先在 Windows 蓝牙中配对，再运行安装包根目录的「BindRemote.exe」。",
            );
            return;
        }
        let mut c = if path.exists() {
            match fs::read(&path)
                .ok()
                .and_then(|bytes| serde_json::from_slice::<Config>(&bytes).ok())
                .filter(Config::valid)
            {
                Some(c) => c,
                None => {
                    let Ok(old) =
                        settings::read_scenes(&path.with_file_name("scenes.previous.json"))
                    else {
                        alert(nil(), "场景配置和备份均不可用，已保留文件。");
                        return;
                    };
                    if MessageBoxW(
                        nil(),
                        w("当前配置不可用。是否保留故障文件并恢复上一次配置？").as_ptr(),
                        w("恢复场景").as_ptr(),
                        MB_YESNO | MB_DEFBUTTON2,
                    ) != IDYES
                    {
                        return;
                    }
                    let saved = path.with_extension(format!(
                        "invalid-{}.json",
                        std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap_or_default()
                            .as_millis()
                    ));
                    if fs::copy(&path, saved).is_err() || old.save(&path).is_err() {
                        alert(nil(), "无法完成恢复。");
                        return;
                    }
                    old
                }
            }
        } else {
            let c = Config::default();
            if let Err(e) = c.save(&path) {
                alert(nil(), &e.to_string());
                return;
            }
            c
        };
        if !c.smart_ready {
            let back = path.with_extension("before-smart.json");
            if !back.exists() && fs::copy(&path, &back).is_err() {
                alert(nil(), "无法备份配置，升级已取消");
                return;
            }
            c.upgrade();
            if let Err(e) = c.save(&path) {
                alert(nil(), &e.to_string());
                return;
            }
        }
        if !c.fullscreen_added {
            if c.scenes.len() < 43 && !c.scenes.iter().any(|s| s.name == "视频全屏") {
                c.scenes.push(Config::fullscreen());
            }
            c.fullscreen_added = true;
            if let Err(e) = c.save(&path) {
                alert(nil(), &e.to_string());
                return;
            }
        }
        if !c.calibrated {
            let backup = path.with_extension("before-calibration.json");
            if !backup.exists() && fs::copy(&path, &backup).is_err() {
                alert(nil(), "无法备份按键配置");
                return;
            }
            c.calibrate();
            if let Err(e) = c.save(&path) {
                alert(nil(), &e.to_string());
                return;
            }
        }
        if use_q && !c.direct_ready {
            let backup = path.with_extension("before-04.json");
            if !backup.exists() && fs::copy(&path, &backup).is_err() {
                alert(nil(), "配置备份失败");
                return;
            }
            c.direct_upgrade();
            if let Err(e) = c.save(&path) {
                alert(nil(), &e.to_string());
                return;
            }
        }
        if use_q && !c.pointer_ready {
            let backup = path.with_extension("before-pointer.json");
            if !backup.exists() && fs::copy(&path, &backup).is_err() {
                alert(nil(), "备份场景失败");
                return;
            }
            c.upgrade_pointer();
            if let Err(e) = c.save(&path) {
                alert(nil(), &e.to_string());
                return;
            }
        }
        if use_q && !c.author_menu_ready {
            c.upgrade_author();
            if let Err(e) = c.save(&path) {
                alert(nil(), &e.to_string());
                return;
            }
        }
        if use_q && !c.chat_ready {
            let backup = path.with_extension("before-chat.json");
            if !backup.exists() && fs::copy(&path, &backup).is_err() {
                alert(nil(), "备份失败");
                return;
            }
            c.add_chat();
            if let Err(e) = c.save(&path) {
                alert(nil(), &e.to_string());
                return;
            }
        }
        if use_q && !c.messenger_ready {
            let backup=path.with_extension("before-messenger.json");
            if path.exists() && !backup.exists() && fs::copy(&path,&backup).is_err(){alert(nil(),"备份失败");return}
            c.add_messengers();
            if let Err(e)=c.save(&path){alert(nil(),&e.to_string());return}
        }
        if use_q && !c.tencent_ready {
            let backup=path.with_extension("before-tencent.json");
            if !backup.exists() && fs::copy(&path,&backup).is_err(){alert(nil(),"备份失败");return}
            c.add_tencent();
            if let Err(e)=c.save(&path){alert(nil(),&e.to_string());return}
        }
        if use_q && !c.folder_nav {
            if let Some(scene) = c.scenes.iter_mut().find(|s| s.kind == Some(9)) {
                if scene.keys[4] == [0; 3] {
                    scene.keys[4] = [34, 0, 0];
                }
            }
            c.folder_nav = true;
            if let Err(e) = c.save(&path) {
                alert(nil(), &e.to_string());
                return;
            }
        }
        if use_q && !c.chat_nav {
            c.upgrade_navigation();
            if let Err(e) = c.save(&path) {
                alert(nil(), &e.to_string());
                return;
            }
        }
        if use_q && !c.chat_play_ready {
            c.upgrade_chat_play();
            if let Err(e) = c.save(&path) {
                alert(nil(), &e.to_string());
                return;
            }
        }
        if use_q && !c.chat_media_ready {
            c.upgrade_chat_media();
            if let Err(e) = c.save(&path) {
                alert(nil(), &e.to_string());
                return;
            }
        }
        if use_q && !c.erase_voice_ready {
            if let Some(scene) = c.scenes.iter_mut().find(|s| s.kind == Some(9)) {
                if scene.keys[7] == [0; 3] {
                    scene.keys[7] = [35, 0, 0];
                }
            }
            c.erase_voice_ready = true;
            if let Err(e) = c.save(&path) {
                alert(nil(), &e.to_string());
                return;
            }
        }
        if use_q && !c.confirm_voice_ready {
            if let Some(scene) = c.scenes.iter_mut().find(|s| s.kind == Some(9)) {
                if matches!(scene.keys[5], [0, 0, 0] | [28, 0, 0] | [0, 0, 28]) {
                    scene.keys[5] = [29, 0, 28];
                }
            }
            c.confirm_voice_ready = true;
            if let Err(e) = c.save(&path) {
                alert(nil(), &e.to_string());
                return;
            }
        }
        if use_q && !c.distinct_keys {
            c.distinct_defaults();
            if let Err(e)=c.save(&path){alert(nil(),&e.to_string());return;}
        }
        if use_q && c.ensure_universal() {
            if let Err(e)=c.save(&path){alert(nil(),&e.to_string());return;}
        }
        let prefs =
            settings::Prefs::load(&path.with_file_name("settings.json")).unwrap_or_else(|e| {
                alert(nil(), &format!("读取设置失败，已使用默认值。{e}"));
                Default::default()
            });
        view::osd::set_duration(prefs.duration);
        let icon = scene_icon(GetSystemMetrics(SM_CXICON));
        let small_icon = scene_icon(GetSystemMetrics(SM_CXSMICON));
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: inst,
            lpszClassName: cls.as_ptr(),
            hCursor: LoadCursorW(nil(), IDC_ARROW),
            hbrBackground: (COLOR_BTNFACE + 1) as _,
            hIcon: icon,
            ..zeroed()
        };
        RegisterClassW(&wc);
        let style = WS_CLIPCHILDREN | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        let mut rect = RECT {
            left: 0,
            right: view::px(906),
            top: 0,
            bottom: view::px(568),
        };
        AdjustWindowRect(&mut rect, style, 0);
        let h = CreateWindowExW(
            0,
            cls.as_ptr(),
            w("MiScenes").as_ptr(),
            style,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            rect.right - rect.left,
            rect.bottom - rect.top,
            nil(),
            nil(),
            inst,
            nil(),
        );
        if h.is_null() {
            alert(nil(), "无法创建窗口");
            return;
        }
        SendMessageW(h, WM_SETICON, ICON_SMALL as usize, small_icon as isize);
        view::edit(h);
        let rid = RAWINPUTDEVICE {
            usUsagePage: 1,
            usUsage: 6,
            dwFlags: RIDEV_INPUTSINK | RIDEV_DEVNOTIFY,
            hwndTarget: h,
        };
        if !use_q && RegisterRawInputDevices(&rid, 1, size_of::<RAWINPUTDEVICE>() as u32) == 0 {
            alert(h, "注册设备通知失败");
            return;
        }
        let tip = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: h,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_TIP | NIF_ICON,
            uCallbackMessage: TRAY,
            hIcon: small_icon,
            ..zeroed()
        };
        if use_q && !path.with_file_name("scenes.previous.json").exists() {
            let _ = c.save(&path.with_file_name("scenes.previous.json"));
        }
        let first_start=!path.with_file_name("settings.json").exists() && !prefs.tray && !std::env::args().any(|a|a=="--login"||a=="--safe");
        let mut app = App {
            scene_menu: None,
            picker: None,
            player: runtime::Player::new(h),
            updates: Default::default(),
            page_settings: 0,
            remote_ids:quarbor::bindings(&remote),remote_slot:0,
            low_warned: false,
            recent: Default::default(),
            panel_voice: false,
            confirm: None,
            stopping_voice: None,
            mic_down_at: None,
            last_submit: None,
            pending_send: false,
            erase_pipe: None,
            voice_pipe: None,
            power_start: None,
            chat_scroll: None,
            author_busy: false,
            waiting_erase: None,
            waiting_hold: None,
            field: Default::default(),
            stream_pending: None,
            battery: None,
            settings: false,
            prefs,
            autostart: None,
            h,
            path,
            key_id: 4,
            history: Default::default(),
            scene_top: c.selected.saturating_sub(9),
            scene_wheel: 0,
            reconnecting: false,
            seen: 0,
            ctx: Default::default(),
            temporary_scene: None,
            last_app: String::new(),
            last_kind: None,
            blocked: false,
            test: false,
            guard: None,
            raw_count: 0,
            started_for: 0,
            origin: [0; 12],
            editing: 0,
            c,
            paused: false,
            learn: None,
            dev: if use_q { vec![] } else { devices() },
            direct: false,
            desk:None,
            pointer: Default::default(),
            wheel: Default::default(),
            overview: false,
            clock: Instant::now(),
            tip,
            pressed: Default::default(),
            home_session:0,recall_target:None,
            g: Default::default(),
        };
        app.pointer.speed = app.prefs.speed;
        app.prefs.apply();
        view::chrome(h);
        let mut held_remote_key=false;
        let mut links=Vec::new();
        let attach = |slot:usize,id:String| {
            let hwnd=h as usize;
            let link=quarbor::Link::default();
            let signal=link.epoch.clone();

            let binding=id.clone();
            let channel=(slot as isize)<<2;
            std::thread::spawn(move || {
                quarbor::watch_link(binding, |online| PostMessageW(hwnd as _,REMOTE,0,channel+if online {3}else{2})!=0)
            });
            std::thread::spawn(move || {
                quarbor::listen(id,slot,signal,|k,d| PostMessageW(hwnd as _,REMOTE,k,channel+d)!=0)
            });
            link
        };
        for (slot,id) in app.remote_ids.iter().cloned().enumerate(){
            links.push(attach(slot,id));
        }
        let (scan_tx,scan_rx)=std::sync::mpsc::sync_channel(1);
        if use_q && !app.remote_ids.is_empty() && !remote.with_file_name("fixed-remote.flag").exists(){
            std::thread::spawn(move || {
                loop {
                    if scan_tx.send(quarbor::present_ids()).is_err(){break}
                    std::thread::sleep(std::time::Duration::from_secs(2));
                }
            });
            SetTimer(h, REMOTE_SCAN, 1000, None);
        }
        let restart = WM_APP + 3;
        if Shell_NotifyIconW(NIM_ADD, &app.tip) == 0 {
            alert(h, "托盘图标创建失败，请重新启动。");
            return;
        }
        let watch = runtime::Watch::install(h);
        SetTimer(h, 52, watch.interval(), None);
        SetTimer(h, updates::TIMER, 12000, None);
        if use_q {
            SetTimer(h, 58, 60000, None);
        }
        app.refresh();
        app.text(
            18,
            if use_q {
                "正在连接小米遥控器 · Quarbor"
            } else {
                "普通模式保留系统原键 · 点防误触使用前台媒体小窗"
            },
        );
        if first_start || std::env::args().any(|a|a=="--welcome") {
            app.preference(70);
            app.preference(325);
            if first_start {let _=app.prefs.save(&app.path.with_file_name("settings.json"));}
        }
        if !app.prefs.tray || std::env::args().any(|a|a=="--welcome") {
            ShowWindow(h, SW_SHOW);
        }
        if std::env::args().any(|a| a == "--safe") {
            app.toggle_guard();
        }

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, nil(), 0, 0) > 0 {
            if msg.hwnd == h && msg.message == WM_MOUSEWHEEL && app.editing == 0 && app.guard.is_none()
                && app.c.scenes.len() > 10 {
                let mut pt = msg.pt;
                ScreenToClient(h, &mut pt);
                if (0..view::px(215)).contains(&pt.x) && (view::px(76)..view::px(425)).contains(&pt.y) {
                    app.scene_menu = None;
                    app.scene_wheel += (msg.wParam >> 16) as i16 as i32;
                    let steps = app.scene_wheel / 120;
                    app.scene_wheel %= 120;
                    app.scene_top = app.scene_top.saturating_add_signed(-steps as isize)
                        .min(app.c.scenes.len().saturating_sub(10));
                    view::update(&app);
                    continue;
                }
            }
            if msg.hwnd == h && msg.message == WM_KILLFOCUS && app.picker.is_some_and(|p| p.capturing()) {
                app.cmd(450, 0);
                view::update(&app);
            }
            if msg.hwnd == h && GetForegroundWindow() == h && app.picker.is_some_and(|p| p.recording)
                && matches!(msg.message, WM_MOUSEWHEEL | WM_MBUTTONUP | WM_RBUTTONUP) {
                let mut pt = POINT { x:0, y:0 };
                GetCursorPos(&mut pt);
                ScreenToClient(h, &mut pt);
                if view::hit(view::logical((pt.x & 65535) as isize | ((pt.y as isize) << 16))) == 454 {
                    let action = match msg.message {
                        WM_RBUTTONUP => 37, WM_MBUTTONUP => 38,
                        _ if (msg.wParam >> 16) as i16 > 0 => 20,
                        _ => 21,
                    };
                    app.picker.as_mut().unwrap().preview(action);
                    view::update(&app);
                }
                continue;
            }
            if msg.hwnd == h
                && GetForegroundWindow() == h
                && matches!(msg.message, WM_KEYDOWN | WM_SYSKEYDOWN)
                && app.picker.is_some_and(|p| p.recording)
            {
                if msg.lParam & (1 << 30) != 0 {
                    continue;
                }
                let mut a = 0x1000 | msg.wParam;
                for (k, mask) in [(VK_CONTROL, 256), (VK_MENU, 512), (VK_SHIFT, 1024)] {
                    if GetKeyState(k as i32) < 0 {
                        a |= mask;
                    }
                }
                if msg.wParam == 27 {
                    app.cmd(450, 0);
                } else if shortcut(a).is_some()
                    && GetKeyState(VK_LWIN as i32) >= 0
                    && GetKeyState(VK_RWIN as i32) >= 0
                {
                    app.picker.as_mut().unwrap().preview(a);
                }
                view::update(&app);
                continue;
            }
            if msg.hwnd == h && msg.message == WM_KEYDOWN && app.picker.is_some() {
                let key = msg.wParam;
                if app.picker.is_some_and(|p| p.pending.is_some()) {
                    if key == 27 { app.cmd(450, 0); }
                    else if key == 13 && msg.lParam & (1 << 30) == 0 { app.cmd(453, 0); }
                    view::update(&app);
                    continue;
                }
                match key {
                    27 => app.cmd(450, 0),
                    13 | 32 => {
                        let action = app.picker.unwrap().action;
                        app.cmd(400 + action, 0);
                    }
                    37..=40 => app.picker.as_mut().unwrap().navigate(key),
                    _ => {}
                }
                view::update(&app);
                continue;
            }
            if msg.hwnd == h && app.settings && msg.message == WM_KEYDOWN && msg.wParam == 27 {
                app.cmd(70, 0);
                continue;
            }
            if msg.hwnd == h
                && !app.settings
                && app.editing == 0
                && app.guard.is_none()
                && !app.pointer.active
                && msg.message == WM_KEYDOWN
                && GetKeyState(VK_CONTROL as i32) < 0
                && matches!(msg.wParam, 89 | 90)
            {
                if msg.lParam & (1 << 30) == 0 {
                    app.cmd(
                        if msg.wParam == 90 && GetKeyState(VK_SHIFT as i32) >= 0 {
                            44
                        } else {
                            45
                        },
                        0,
                    );
                }
                continue;
            }
            if app.scene_menu.is_some() && msg.message == WM_KEYDOWN {
                app.cmd(580, 0);
                view::update(&app);
                continue;
            }
            if app.editing != 0 && msg.message == WM_KEYDOWN && matches!(msg.wParam, 13 | 27) {
                app.cmd(if msg.wParam == 13 { 31 } else { 30 }, 0);
                view::update(&app);
                continue;
            }
            if msg.hwnd == h {
                match msg.message {
                    v if v == WM_APP + 46 => {
                        view::set_theme(app.prefs.theme);
                        view::chrome(h);
                        view::update(&app);
                        continue;
                    }
                    runtime::CHANGED => {
                        runtime::ack();
                        app.sync();
                        continue;
                    }
                    desktop::FAILED => { app.operation_notice("启动失败 · 请检查快捷面板中的应用");continue; }
                    runtime::FAILED => {
                        app.text(18, "播放器按键发送失败");
                        continue;
                    }
                    AUTHOR => {
                        view::osd::finish_voice();
                        if msg.wParam==120 {app.last_submit=Some((msg.lParam as usize,Instant::now()));}
                        app.author_busy = false;
                        if matches!(msg.wParam, 221 | 222) {
                            let action = msg.wParam - 191;
                            let fg = GetForegroundWindow();
                            if fg as isize == msg.lParam
                                && fg as usize == app.started_for
                                && app.direct
                                && !app.paused
                                && !app.test
                                && !app.pointer.active
                                && app.guard.is_none()
                                && matches!(app.ctx.exe.as_str(), "codex.exe" | "chatgpt.exe")
                            {
                                if app.pressed.contains(&app.c.codes[action - 30]) {
                                    app.chat_scroll = Some((fg as usize, action));
                                }
                                app.target_wheel(fg, action - 10, true);
                            }
                            continue;
                        }
                        let queued = std::mem::take(&mut app.pending_send)
                            && app.stopping_voice == Some(msg.lParam as usize);
                        app.stopping_voice = None;
                        if (100..200).contains(&msg.wParam) {
                            app.field_result(msg.wParam);
                            app.erase_pipe.take();
                            quarbor::remote_audio::finish(false);
                            app.voice_pipe.take();
                            if matches!(msg.wParam, 100 | 110)
                                && GetForegroundWindow() as isize == msg.lParam
                                && app.direct
                                && !app.paused
                            {
                                app.panel_voice = msg.wParam == 110;
                                app.confirm = Some((msg.lParam as usize, Instant::now()));
                            } else if !keep_voice_confirmation(msg.wParam) {
                                app.confirm = None;
                            }
                        }
                        let problem=match msg.wParam {
                            153=>"Windows 搜索框未聚焦 · 请重新打开搜索",
                            154=>"听写设置 → 选择默认麦克风 → CABLE Output",
                            157=>"听写可能重复 · 请核对草稿后手动发送",
                            155=>"系统听写未返回文字 · 请检查听写浮窗",
                            119|129=>"转写失败 · 按返回关闭提示",
                            151=>"已关闭录音提示 · 可以重新听写",
                            152=>"未确认关闭按钮 · 未删除文字",
                            102|122=>"前台窗口已变化 · 操作已取消",
                            111=>"音频不可用 · 请查看语音中心",
                            112=>"未收到完整音频 · 请重新按住话筒",
                            113=>"默认输入恢复异常 · 请检查声音设置",
                            115=>"听写方式不可用 · 请检查语音中心",
                            116=>"请先聚焦可编辑文本框，并松开快捷键",
                            117=>"请在应用中确认听写已停止",
                            118=>"输入程序已变化 · 请检查语音中心",
                            124|134=>"对话或输入框已变化 · 请核对草稿后重试",
                            131|132=>"暂时找不到输入框 · 可再短按话筒",
                            133=>"未识别原输入框 · 请手动发送",
                            156 if app.confirm.is_some_and(|(h,t)|h==msg.lParam as usize&&t.elapsed().as_secs()<60)=>"本次未启动听写 · 原草稿可重试发送",
                            156=>"未收到话筒声音 · 请按住等开始音",
                            128=>"未找到可用发送按钮 · 请检查草稿",
                            121..=130=>"未能确认发送 · 请检查草稿",
                            _=>"",
                        };
                        if !problem.is_empty()&&!app.prefs.quiet_voice{app.operation_notice(problem);}
                        if queued && matches!(msg.wParam, 100 | 110) && app.confirm.is_some() {
                            app.act(29, 5);
                        }
                        app.text(
                            18,
                            match msg.wParam {
                                100 | 110 if queued && app.author_busy => "等待文字就绪，最多 5 秒",
                                200 => "已选择相邻对话",
                                218 => "已打开左栏入口",
                                215 => "请先用方向键定位项目或入口",
                                216 => "项目状态已切换",
                                217 => "左栏已定位 · 按确定打开或折叠",
                                212 => "请展开左栏，确保当前对话可见",
                                213 => "已到可见对话列表边界",
                                223 => "问题选项已定位 · 按确定选择",
                                224 => "已确认选项",
                                225 => "请先上下选择，或检查当前问题",
                                201..=220 => "对话列表变化，已取消切换",
                                100 | 110 => "已停止听写，核对后短按话筒发送",
                                140 => "已执行退格",
                                141..=150 => "未删除，请确认仍在原听写框",
                                120 => "已点击发送",
                                124 => "对话已变化，取消发送",
                                129 => problem,
                                121..=130 => "未发送，请确认文字已出现且可发送",
                                111 => "遥控器音频不可用 · 检查 VB-CABLE 和解码器",
                                112 => "未收到遥控器音频 · 请重新按住话筒",
                                113 => "请检查系统默认麦克风是否恢复",
                                159 => "听写已结束 · 方向键移动，返回键删除",
                                153..=155 | 157=>problem,
                                114 => "遥控器收音已结束",
                                115..=119 | 131..=134 | 151 | 152 | 156 => problem,
                                109 => "已结束听写",
                                107 => "请检查 Codex 是否仍在听写",
                                102 => "请保持 Codex 在前台",
                                101..=111 => "没有找到唯一可用的 Codex 麦克风",
                                0 => "已点击作者名",
                                2 | 3 | 5 => "请切到抖音网页版",
                                8 | 9 => "位置变化，已取消点击",
                                11 => "作者识别超时或组件缺失",
                                _ => "未找到唯一作者名，请显示视频信息后重试",
                            },
                        );
                        view::update(&app);
                        continue;
                    }
                    WM_TIMER if msg.wParam==REMOTE_SCAN => {
                        if let Ok(present)=scan_rx.try_recv(){
                            let start=app.remote_ids.len();
                            quarbor::append_present(&mut app.remote_ids,&present);
                            for slot in start..app.remote_ids.len(){
                                links.push(attach(slot,app.remote_ids[slot].clone()));
                            }
                        }
                        // Status-only handoff: never synthesize a button or submit a draft.
                        if let Some(slot)=quarbor::fallback(&links,app.remote_slot,app.remote_busy(held_remote_key)){
                            app.remote_slot=slot;
                            app.low_warned=false;
                            app.direct=true;
                            app.reconnecting=false;
                            app.battery_update();
                            app.refresh();
                            app.text(18,"已自动连接可用的小米遥控器");
                            view::update(&app);
                        }
                    }
                    REMOTE if use_q => {
                        let slot=(msg.lParam as usize)>>2;
                        let event=msg.lParam&3;
                        let Some(link)=links.get_mut(slot) else{continue};
                        let switched=slot!=app.remote_slot;
                        if msg.wParam==0 {
                            link.status(event);
                            if event==1 {
                                app.remote_ids[slot]=quarbor::current_id(&app.remote_ids[slot]);
                            }
                            if switched{continue}
                        }else{
                            if !quarbor::CODES.contains(&(msg.wParam as u16)){continue}
                            let busy=switched && app.remote_busy(held_remote_key);
                            if !link.accept(!switched,event==1,busy){continue}
                            held_remote_key=event==1;
                            if switched {
                                app.remote_slot=slot;
                                app.low_warned=false;
                            }
                        }
                        if switched || app.direct!=link.ready() || app.reconnecting==app.direct {
                            app.direct=link.ready();
                            app.reconnecting = !app.direct;
                            app.battery_update();
                            if !app.direct {
                                app.confirm=None;
                                app.cancel_power();
                                app.erase_pipe.take();
                                app.voice_pipe.take();
                                held_remote_key=false;
                                quarbor::remote_audio::finish_slot(slot,false);
                                app.stream_pending=None;
                                app.recall_target=None;
                                KillTimer(app.h,64);
                                app.chat_scroll=None;
                                app.desk.take();
                                KillTimer(app.h,desktop::WATCH);
                                app.pending_send=false;
                                app.restore_cursor();
                            }
                            if !app.direct && app.pointer.active {
                                app.leave_pointer_silently();
                            }
                            app.refresh();
                            app.pressed.clear();
                            app.g = Default::default();
                            app.text(
                                18,
                                if app.direct {
                                    "已连接 · 点键位总览查看操作，长按菜单打开快捷面板"
                                } else {
                                    "正在重连 · 请唤醒遥控器，并关闭其他占用驱动的程序"
                                },
                            );
                            view::update(&app);
                        }
                        if app.direct && (1..=511).contains(&msg.wParam) {
                            if switched {
                                let id=&app.remote_ids[slot];
                                let rev=if id.contains("REV&00A4_"){"00A4"}else{"0004"};
                                app.operation_notice(&format!("已切换 · 小米 {}",rev));
                            }
                            app.edge(
                                msg.wParam as u16,
                                event == 1,
                                (msg.wParam & 255) as u16,
                            );
                        }
                    }
                    WM_INPUT if !use_q => app.raw(msg.lParam),
                    v if v == WM_INPUT_DEVICE_CHANGE + 4096 => {
                        if use_q {
                            continue;
                        }
                        let dev = devices();
                        if dev != app.dev {
                            app.pressed.clear();
                            app.g=Default::default();
                            app.dev = dev;
                            app.refresh();
                        }
                    }
                    CMD => {
                        app.cmd(msg.wParam & 65535, msg.wParam >> 16);
                        view::update(&app)
                    }
                    WM_TIMER if msg.wParam == wheel::DISPATCH => {
                        if !app.flush_wheel() {
                            app.text(18, "指针或窗口已改变，本次滚动已取消");
                        }
                    }
                    WM_TIMER if msg.wParam == wheel::RESTORE => app.restore_cursor(),
                    WM_TIMER if msg.wParam == pointer::DRAG_TIMEOUT => app.end_drag(),
                    WM_TIMER if msg.wParam == pointer::HOLD => app.pointer_hold(None),
                    WM_TIMER if msg.wParam==69=>app.watch_button(),
                    WM_TIMER if msg.wParam==desktop::WATCH=>app.desk_watch(),
                    WM_TIMER if msg.wParam == pointer::TIMER => app.move_tick(),
                    flows::DONE=>{app.flow_done();view::update(&app);}
                    WM_TIMER if msg.wParam==64=>app.recall_tick(),
                    WM_TIMER if msg.wParam == POWER_TIMER => app.power_tick(false),
                    WM_TIMER if msg.wParam == PULSE => app.tick(),
                    WM_TIMER if msg.wParam == 58 => app.battery_update(),
                    WM_TIMER if msg.wParam == updates::TIMER => {
                        SetTimer(h, updates::TIMER, 3600000, None);
                        app.check_version(false);
                    }
                    updates::DOWNLOADED => app.download_finished(),
                    updates::READY => app.version_result(),
                    playback::CHANGED=>app.sync(),
                    WM_TIMER if msg.wParam==playback::RECHECK=>{
                        KillTimer(h,playback::RECHECK);
                        app.sync();
                    }
                    WM_TIMER if msg.wParam == 52 => app.sync(),
                    v if v == TRAY + 4096 => match msg.lParam as u32 {
                        WM_LBUTTONUP => app.cmd(21, 0),
                        WM_RBUTTONUP => {
                            app.menu();
                            view::update(&app)
                        }
                        _ => {}
                    },
                    v if v == restart => {
                        Shell_NotifyIconW(NIM_ADD, &app.tip);
                    }
                    _ => {}
                }
            }
            if msg.message == WM_KEYDOWN && msg.wParam == 9 && IsDialogMessageW(h, &msg) != 0 {
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        app.end_drag();
        app.restore_cursor();
        Shell_NotifyIconW(NIM_DELETE, &app.tip);
        CloseHandle(mutex);
    }
}
unsafe fn scene_icon(size: i32) -> HICON {
    LoadImageW(
        GetModuleHandleW(nil()),
        101usize as _,
        IMAGE_ICON,
        size,
        size,
        LR_SHARED,
    ) as HICON
}
#[cfg(test)]
#[test]
fn device_types() {
    unsafe {
        let mut n = 0;
        let sz = size_of::<RAWINPUTDEVICELIST>() as u32;
        GetRawInputDeviceList(nil(), &mut n, sz);
        let mut list = vec![zeroed::<RAWINPUTDEVICELIST>(); n as usize];
        let got = GetRawInputDeviceList(list.as_mut_ptr(), &mut n, sz);
        for d in list.iter().take(got as usize) {
            let mut inf: RID_DEVICE_INFO = zeroed();
            let mut z = size_of::<RID_DEVICE_INFO>() as u32;
            inf.cbSize = z;
            if GetRawInputDeviceInfoW(
                d.hDevice,
                RIDI_DEVICEINFO,
                (&mut inf as *mut RID_DEVICE_INFO).cast(),
                &mut z,
            ) == u32::MAX
            {
                continue;
            }
            if is_remote(d.hDevice)
                || (inf.dwType == RIM_TYPEHID && inf.Anonymous.hid.dwVendorId == 0x2717)
            {
                println!("Matched remote type={}", inf.dwType);
                if inf.dwType == RIM_TYPEHID {
                    println!(
                        "Usage {} {}",
                        inf.Anonymous.hid.usUsagePage, inf.Anonymous.hid.usUsage
                    )
                }
            }
        }
    }
}
#[test]
fn parser_diagnostic() {
    unsafe {
        use windows_sys::Win32::Devices::HumanInterfaceDevice::*;
        for dev in devices() {
            use windows_sys::Win32::Storage::FileSystem::*;
            let mut path = [0; 1024];
            let mut n = 1024;
            if GetRawInputDeviceInfoW(
                dev as HANDLE,
                RIDI_DEVICENAME,
                path.as_mut_ptr().cast(),
                &mut n,
            ) == u32::MAX
            {
                continue;
            }
            let h = CreateFileW(
                path.as_ptr(),
                0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                nil(),
                OPEN_EXISTING,
                0,
                nil(),
            );
            if h == INVALID_HANDLE_VALUE {
                println!("no metadata {}", GetLastError());
                continue;
            }
            let mut d = 0;
            let ok = HidD_GetPreparsedData(h, &mut d);
            CloseHandle(h);
            if ok == 0 {
                continue;
            }
            let mut c: HIDP_CAPS = zeroed();
            if HidP_GetCaps(d, &mut c) < 0 {
                continue;
            }
            println!(
                "page={} usage={} input_bytes={}",
                c.UsagePage, c.Usage, c.InputReportByteLength
            );
            let mut count = c.NumberInputButtonCaps;
            let mut buttons = vec![zeroed::<HIDP_BUTTON_CAPS>(); count as usize];
            if HidP_GetButtonCaps(HidP_Input, buttons.as_mut_ptr(), &mut count, d) >= 0 {
                for b in &buttons {
                    if b.IsRange != 0 {
                        println!(
                            "report {:x} page {} range {:x}..{:x}",
                            b.ReportID,
                            b.UsagePage,
                            b.Anonymous.Range.UsageMin,
                            b.Anonymous.Range.UsageMax
                        );
                    } else if b.UsagePage == 12
                        && matches!(b.Anonymous.NotRange.Usage, 0xe9 | 0xea | 0x224)
                    {
                        println!(
                            "report {:x} consumer {:x}",
                            b.ReportID, b.Anonymous.NotRange.Usage
                        );
                    }
                }
            }
            for input in [
                0x28, 0x4f, 0x50, 0x51, 0x52, 0x3e, 0x4a, 0x65, 0x66, 0x80, 0x81, 0xf1,
            ] {
                let mut rep = vec![0u8; c.InputReportByteLength as usize];
                if rep.len() < 4 {
                    continue;
                }
                rep[0] = 1;
                rep[3] = input;
                let mut parsed = [0u16; 64];
                let mut len = 64;
                let status = HidP_GetUsages(
                    HidP_Input,
                    7,
                    0,
                    parsed.as_mut_ptr(),
                    &mut len,
                    d,
                    rep.as_mut_ptr(),
                    rep.len() as u32,
                );
                if status >= 0 {
                    println!("synthetic {:x} -> {:x?}", input, &parsed[..len as usize]);
                }
            }
            for bit in 0..24 {
                let mut rep = vec![0u8; c.InputReportByteLength as usize];
                if rep.len() < 4 {
                    continue;
                }
                rep[0] = 0xf1;
                rep[1 + bit / 8] = 1 << (bit % 8);
                let mut parsed = [0u16; 64];
                let mut len = 64;
                let status = HidP_GetUsages(
                    HidP_Input,
                    12,
                    0,
                    parsed.as_mut_ptr(),
                    &mut len,
                    d,
                    rep.as_mut_ptr(),
                    rep.len() as u32,
                );
                if status >= 0 && len == 1 {
                    println!("F1 bit {} -> {:04x}", bit, parsed[0]);
                }
            }
            // Compare synthetic reports only. No device writes or input injection.
            if c.InputReportByteLength == 9 {
                let decode = |mut report: [u8; 9]| {
                    let mut usages = [0u16; 64];
                    let mut count = 64;
                    let status = HidP_GetUsages(
                        HidP_Input,
                        7,
                        0,
                        usages.as_mut_ptr(),
                        &mut count,
                        d,
                        report.as_mut_ptr(),
                        9,
                    );
                    (status >= 0).then(|| usages[..count as usize].to_vec())
                };
                let blank = [1, 0, 0, 0, 0, 0, 0, 0, 0];
                println!("release {:?}", decode(blank));
                for target in 0x68u16..=0x73 {
                    let mut direct = blank;
                    direct[3] = target as u8;
                    let mut encoded = blank;
                    let mut usage = target;
                    let mut n = 1;
                    let status = HidP_SetUsages(
                        HidP_Input,
                        7,
                        0,
                        &mut usage,
                        &mut n,
                        d,
                        encoded.as_mut_ptr(),
                        9,
                    );
                    let candidate = (0x28..=0xfe).find(|&key| {
                        let mut report = blank;
                        report[3] = key;
                        decode(report).as_deref() == Some(&[target][..])
                    });
                    println!(
                        "F{} direct {:02x} -> {:x?}, Set {:x} {:02x?} -> {:x?}, candidate {:x?}",
                        target - 0x68 + 13,
                        target,
                        decode(direct),
                        status,
                        encoded,
                        decode(encoded),
                        candidate
                    );
                }
            }
            HidD_FreePreparsedData(d);
        }
    }
}
