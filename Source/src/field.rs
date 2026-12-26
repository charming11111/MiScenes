use super::*;
use std::sync::{mpsc, OnceLock};
use windows::Win32::{System::Com::*, UI::Accessibility::*};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Text,
    Search,
    Chat,
    Draft,
    Terminal,
    Tencent,
    OpenPrompt,
    Messenger,
}
fn terminal(exe: &str) -> bool {
    matches!(
        exe,
        "motty.exe"
            | "windowsterminal.exe"
            | "putty.exe"
            | "conhost.exe"
            | "wezterm-gui.exe"
            | "mobaxterm.exe"
            | "xshell.exe"
    )
}
fn excluded(exe: &str) -> bool {
    matches!(
        exe,
        "" | "codex.exe"
            | "chatgpt.exe"
            | "startmenuexperiencehost.exe"
            | "textinputhost.exe"
            | "credentialuibroker.exe"
            | "logonui.exe"
            | "keepass.exe"
            | "keepassxc.exe"
            | "1password.exe"
            | "bitwarden.exe"
    )
}
fn purpose(exe: &str, role: &str, id: &str, name: &str) -> Kind {
    if matches!(
        exe,
        "winword.exe" | "notepad.exe" | "wps.exe" | "wordpad.exe" | "soffice.bin"
    ) {
        return Kind::Text;
    }
    if exe == "mivoice.exe" {
        return Kind::Draft;
    }
    if role == "searchbox"
        || matches!(
            id,
            "search_input"
                | "search-input"
                | "search_box"
                | "search-box"
                | "searchfield"
                | "searchtext"
        )
        || matches!(
            name,
            "搜索视频"
                | "搜索音乐"
                | "搜索歌曲"
                | "搜索歌手"
                | "搜索内容"
                | "搜索关键字"
                | "搜索关键词"
                | "搜索视频、音乐"
                | "search videos"
                | "search music"
                | "search songs"
        )
        || matches!(
            id,
            "searchtextbox" | "searchbox" | "searchinput" | "search-edit"
        )
        || matches!(
            name,
            "搜索" | "搜索框" | "搜索应用、设置和文档" | "search" | "search box" | "站内搜索"
        )
    {
        return Kind::Search;
    }
    if matches!(exe, "wechat.exe" | "weixin.exe" | "qq.exe" | "wxwork.exe")
        && (matches!(
            id,
            "chatinput" | "chatinputfield" | "messageinput" | "msginput"
        ) || matches!(name, "发送消息" | "输入消息" | "消息输入框" | "message"))
    {
        return Kind::Chat;
    }
    Kind::Text
}
fn browser_app(exe:&str)->bool {
    smart::role(exe,"",false)==Some(2) || exe=="browser.exe"
}
fn address_bar(class:&str,id:&str,name:&str)->bool {
    ["omnibox","addressbar","urlbar","addresseditbox"].iter()
        .any(|s| class.contains(s)||id.contains(s))
        || ["地址和搜索","地址栏","地址与搜索","address and search","search or enter address","search or enter web address","address bar"].iter()
            .any(|s|name.contains(s))
}
#[test]
fn browser_omnibox_rules(){
    assert!(browser_app("chrome.exe") && browser_app("msedge.exe") && browser_app("firefox.exe"));
    assert!(!browser_app("notepad.exe"));
    assert!(address_bar("omniboxviewviews","",""));
    assert!(address_bar("","urlbar-input",""));
    assert!(address_bar("","","地址和搜索栏"));
    assert!(!address_bar("","find","查找"));
}
struct Probe {
    h: usize,
    exe: String,
    remember: bool,
    same: bool,
    answer: mpsc::Sender<Option<Kind>>,
}
// WXWork exposes its whole custom chat surface as one UIA Window.
// Only accept a real insertion caret owned by the focused main window.
unsafe fn work_caret(h: HWND) -> bool {
    let tid=GetWindowThreadProcessId(h,nil());
    let mut info:GUITHREADINFO=zeroed();
    info.cbSize=size_of::<GUITHREADINFO>() as u32;
    tid!=0 && GetGUIThreadInfo(tid,&mut info)!=0 && info.hwndActive==h
        && info.hwndFocus==h && info.hwndCaret==h && info.flags & GUI_CARETBLINKING!=0
        && info.rcCaret.bottom>info.rcCaret.top && info.rcCaret.left>=0 && info.rcCaret.top>=0
}
unsafe fn weixin_input(h: HWND) -> bool {
    let mut title=[0u16;32];
    let n=GetWindowTextW(h,title.as_mut_ptr(),32).max(0) as usize;
    if !matches!(String::from_utf16_lossy(&title[..n]).as_str(),"微信"|"Weixin"|"WeChat"){return false}
    let mut cursor:CURSORINFO=zeroed();
    cursor.cbSize=size_of::<CURSORINFO>() as u32;
    let mut bounds=zeroed();
    if GetCursorInfo(&mut cursor)==0 || GetClientRect(h,&mut bounds)==0{return false}
    let mut point=cursor.ptScreenPos;
    let beam=cursor.hCursor==LoadCursorW(nil(),IDC_IBEAM);
    let inside=GetAncestor(WindowFromPoint(point),GA_ROOT)==h
        && ScreenToClient(h,&mut point)!=0 && point.y>bounds.bottom/2 && point.x>bounds.right/6;
    // Pointer shape is a fallback for the custom Qt chat surface only.
    beam && inside
}
unsafe fn inspect(
    ui: &IUIAutomation,
    p: &Probe,
    old: &mut Option<IUIAutomationElement>,
) -> Option<Kind> {
    let e = ui.GetFocusedElement().ok()?;
    if !e.CurrentHasKeyboardFocus().ok()?.as_bool()
        || e.CurrentIsPassword().ok()?.as_bool()
        || !e.CurrentIsEnabled().ok()?.as_bool()
    {
        return None;
    }
    if p.same && !ui.CompareElements(old.as_ref()?, &e).ok()?.as_bool() {
        return None;
    }
    let kind = e.CurrentControlType().ok()?;
    let role = e
        .CurrentAriaRole()
        .unwrap_or_default()
        .to_string()
        .to_lowercase();
    let class = e.CurrentClassName().ok()?.to_string().to_lowercase();
    let id = e.CurrentAutomationId().ok()?.to_string().to_lowercase();
    let work = p.exe=="wxwork.exe" && kind==UIA_WindowControlTypeId
        && class=="weworkwindow" && e.CurrentNativeWindowHandle().ok()?.0 as usize==p.h
        && work_caret(p.h as HWND);
    let qt=p.exe=="weixin.exe" && kind==UIA_WindowControlTypeId
        && class.starts_with("qt") && class.ends_with("qwindowicon")
        && e.CurrentNativeWindowHandle().ok()?.0 as usize==p.h && weixin_input(p.h as HWND);
    if kind != UIA_EditControlTypeId
        && !work && !qt
        && !matches!(role.as_str(), "textbox" | "searchbox")
        && !(kind == UIA_DocumentControlTypeId
            && matches!(
                p.exe.as_str(),
                "notepad.exe" | "winword.exe" | "wps.exe" | "wordpad.exe" | "soffice.bin"
            ))
    {
        return None;
    }
    if ["password"]
        .iter()
        .any(|s| class.contains(s) || id.contains(s))
    {
        return None;
    }
    if let Ok(v) = e.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId) {
        if v.CurrentIsReadOnly().ok()?.as_bool() {
            return None;
        }
    }
    let browser = browser_app(&p.exe);
    let walker = ui.RawViewWalker().ok()?;
    let mut parent = e.clone();
    let mut doc = false;
    let mut owner = false;
    for _ in 0..36 {
        if parent.CurrentNativeWindowHandle().ok()?.0 as usize == p.h {
            owner = true;
            break;
        }
        parent = walker.GetParentElement(&parent).ok()?;
        if parent.CurrentControlType().ok()? == UIA_DocumentControlTypeId {
            doc = true;
        }
    }
    if !owner || GetForegroundWindow() as usize != p.h {
        return None;
    }
    let name = e
        .CurrentName()
        .unwrap_or_default()
        .to_string()
        .to_lowercase();
    if [
        "密码",
        "口令",
        "password",

    ]
    .iter()
    .any(|s| name.contains(s))
    {
        return None;
    }
    let result = if work || qt || (p.exe=="weixin.exe" && class=="mmui::chatinputfield" && kind==UIA_EditControlTypeId) {
        // A shared window runtime ID cannot establish that the draft is unchanged.
        Kind::Messenger
    } else if browser && !doc {
        if !address_bar(&class,&id,&name) {return None;}
        Kind::Search
    } else if p.exe == "opencode-desktop.exe" && id == "prompt" && kind == UIA_EditControlTypeId {
        Kind::OpenPrompt
    } else {
        purpose(&p.exe, &role, &id, &name)
    };
    if p.same
        && !p.remember
        && matches!(result, Kind::Search | Kind::Chat)
        && e.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
            .ok()
            .and_then(|v| v.CurrentValue().ok())
            .is_none_or(|s| s.to_string().trim().is_empty())
    {
        return Some(Kind::Text);
    }
    if p.remember {
        *old = Some(e);
    }
    Some(result)
}
fn probe(h: usize, exe: &str, remember: bool, same: bool) -> Option<Kind> {
    static TX: OnceLock<mpsc::SyncSender<Probe>> = OnceLock::new();
    let tx = TX.get_or_init(|| {
        let (tx, rx) = mpsc::sync_channel::<Probe>(1);
        std::thread::spawn(move || unsafe {
            if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
                return;
            }
            if let Ok(ui) =
                CoCreateInstance::<_, IUIAutomation>(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
            {
                let mut old = None;
                for p in rx {
                    let v = inspect(&ui, &p, &mut old);
                    let _ = p.answer.send(v);
                }
            }
            CoUninitialize();
        });
        tx
    });
    let (answer, rx) = mpsc::channel();
    tx.try_send(Probe {
        h,
        exe: exe.into(),
        remember,
        same,
        answer,
    })
    .ok()?;
    rx.recv_timeout(std::time::Duration::from_millis(if remember {
        260
    } else {
        100
    }))
    .ok()?
}
#[derive(Default)]
pub(super) struct State {
    chat_reading: bool,
    chat_hold: Option<(usize,Instant,Instant)>,
    pub(super) qq: super::tencent::Nav,
    open_pipe: Option<std::process::ChildStdin>,
    browser_ok: bool,
    open_repeat: Option<(usize, usize, Instant, Instant)>,
    target: usize,
    kind: Option<Kind>,
    active: bool,
    ready: bool,
    tap: Option<Instant>,
    repeat: Option<(usize, Instant, Instant)>,
    note_press: Option<usize>,
    selecting: Option<(usize, usize)>,
    note_repeat: Option<(usize, usize, usize, Instant, Instant)>,
    draft_launch: Option<(u32, Instant, usize)>,
    pub pending: bool,
    pub running: bool,
}
#[derive(Debug,PartialEq)]
enum ChatAction { Switch, Scroll, Read, Leave, Pass }
pub(super) const CHAT_TOGGLE:usize=0x3015;
fn chat_action(k:usize,editing:bool,reading:bool)->ChatAction{
    if k==8{return if reading {ChatAction::Leave}else{ChatAction::Read}}
    if editing {return ChatAction::Pass}
    match k {
        0|1 if reading=>ChatAction::Scroll,
        0|1=>ChatAction::Switch,
        3=>ChatAction::Read,

        _=>ChatAction::Pass,
    }
}
#[test]
fn chat_navigation(){
    for k in (0..12).filter(|&k| k!=8) {
        assert_eq!(chat_action(k,true,false),ChatAction::Pass);
        assert_eq!(chat_action(k,true,true),ChatAction::Pass);
    }
    for k in [0,1]{
        assert_eq!(chat_action(k,false,false),ChatAction::Switch);
        assert_eq!(chat_action(k,false,true),ChatAction::Scroll);
    }
    assert_eq!(chat_action(2,false,false),ChatAction::Pass);
    assert_eq!(chat_action(8,false,false),ChatAction::Read);
    assert_eq!(chat_action(8,true,false),ChatAction::Read);
    assert_eq!(chat_action(3,false,false),ChatAction::Read);
    assert_eq!(chat_action(8,false,true),ChatAction::Leave);
    assert_eq!(chat_action(7,false,true),ChatAction::Pass);
}
impl App {
    pub(super) unsafe fn toggle_reading(&mut self,h:HWND){
        if !self.chat_available(8) || self.ctx.window!=h as usize || !messenger::main_window(h)
            || self.field.running || self.field.pending || self.author_busy {return}
        self.field.chat_hold=None;
        self.field.repeat=None;
        self.field.chat_reading=chat_action(8,self.field.active,self.field.chat_reading)==ChatAction::Read;
        self.restore_cursor();
        self.operation_notice(if self.field.chat_reading{"消息阅读 · 上下滚动 · 菜单返回"}
            else if self.field.active{"已返回文字编辑"}else{"会话列表 · 上下切换"});
    }
    pub(super) fn chat_available(&self,k:usize)->bool{
        self.direct && self.guard.is_none() && matches!(self.ctx.exe.as_str(),"weixin.exe"|"wxwork.exe")
            && !self.c.universal.restricted(&self.ctx.exe) && self.c.global[k]==[0;3]
            && self.c.scenes[self.c.selected].policy[k]==[0;3]
    }
    unsafe fn chat_move(&mut self,h:HWND,k:usize)->bool{
        if k>=2 || !modifiers_up() || !messenger::main_window(h) || self.ctx.window!=h as usize{return false}
        match chat_action(k,false,self.field.chat_reading){
            ChatAction::Scroll=>self.target_wheel(h,20+k,true),
            ChatAction::Switch=>{
                if self.ctx.exe=="weixin.exe" && messenger::adjacent(h,k){return true}
                send_keys(if k==0{&[17,38]}else{&[17,40]},h)
            },
            _=>false,
        }
    }
    pub(super) unsafe fn field_edge(&mut self, k: usize, down: bool, h: usize) -> bool {
        if self.field.chat_hold.is_some_and(|v| if down {v.0!=k} else {v.0==k}) {
            self.field.chat_hold=None;
            if down {self.restore_cursor()} else {return true}
        }
        let drafting=self.field.active && self.field.target==h && self.field.kind==Some(Kind::Messenger);
        if down && (k==5 || (drafting && matches!(k,2|3|4|7))){self.field.chat_reading=false;}
        let action=chat_action(k,drafting && !self.field.chat_reading,self.field.chat_reading);
        if down && k!=8 && action!=ChatAction::Pass && self.ctx.window==h && self.chat_available(k)
            && !self.author_busy && !self.field.pending && !self.field.running && !self.test
            && self.desk.is_none() && !self.pointer.active && messenger::main_window(h as HWND) {
            self.g[k]=Default::default();
            self.field.repeat=None;
            if action==ChatAction::Read{
                self.field.chat_reading=true;
                self.operation_notice("消息阅读 · 短按菜单返回列表");
                return true
            }
            if self.field.chat_hold.is_none() && self.chat_move(h as HWND,k){
                let now=Instant::now();
                self.field.chat_hold=Some((k,now,now+std::time::Duration::from_millis(290)));
                SetTimer(self.h,PULSE,25,None);
            }
            return true
        }
        if !down && k==4 && std::mem::take(&mut self.field.browser_ok) {return true;}
        if !down && self.field.note_press == Some(k) {
            self.field.note_press = None;
            self.field.note_repeat = None;
            return true;
        }
        if down
            && matches!(k, 0..=4 | 7)
            && self.direct
            && self.guard.is_none()
            && self.ctx.exe == "notepad.exe"
            && self.ctx.window == h
            && self.c.global[k] == [0; 3]
            && self.c.scenes[self.c.selected].policy[k] == [0; 3]
            && !self.c.universal.restricted("notepad.exe")
        {
            if let Some(edit) = runtime::notepad_editor(h as HWND) {
                let pair = (h, edit as usize);
                if self.field.selecting != Some(pair) {
                    self.field.selecting = None;
                }
                if k >= 2
                    || self.field.selecting.is_some()
                    || self.field.active && self.field.target == h
                {
                    self.g[k] = Default::default();
                    self.field.note_press = Some(k);
                    self.field.note_repeat = None;
                    self.field.repeat = None;
                    if !modifiers_up() {
                        return true;
                    }
                    if k == 4 {
                        self.field.selecting = if self.field.selecting.is_some() {
                            None
                        } else {
                            Some(pair)
                        };
                        self.operation_notice(if self.field.selecting.is_some() {
                            "选择文字 · 方向键扩选"
                        } else {
                            "已结束扩选"
                        });
                        return true;
                    }
                    let selected = k == 7 && runtime::notepad_selected(h as HWND);
                    if k == 7 {
                        self.field.selecting = None;
                    }
                    if note_send(h, edit as usize, k, self.field.selecting.is_some()) && !selected {
                        let now = Instant::now();
                        self.field.note_repeat = Some((
                            h,
                            edit as usize,
                            k,
                            now,
                            now + std::time::Duration::from_millis(340),
                        ));
                        SetTimer(self.h, PULSE, 25, None);
                    }
                    return true;
                }
            } else {
                self.field.selecting = None;
            }
        }
        if !down && self.field.repeat.is_some_and(|x| x.0 == k) {
            self.field.repeat = None;
            return true;
        }
        if !self.direct
            || self.prefs.no_field_voice
            || self.guard.is_some()
            || h == self.h as usize
            || self.ctx.window != h
            || !matches!(k, 0..=5 | 7)
        {
            return false;
        }
        let exe = self.ctx.exe.as_str();
        if excluded(exe)
            || self.c.universal.restricted(exe)
            || self.use_stream()
            || self.c.global[k] != [0; 3]
            || self.c.scenes[self.c.selected].policy[k] != [0; 3]
        {
            return false;
        }
        if matches!(k,0..=4|7) && matches!(exe,"weixin.exe"|"wxwork.exe") {
            self.g[k]=Default::default();
            if !down {return true}
            if self.field.running || self.field.pending || self.author_busy || !modifiers_up(){return true}
            let focused=probe(h,exe,true,false)==Some(Kind::Messenger);

            if k==4 {
                let sent=focused && modifiers_up() && send_keys(&[13],h as HWND);
                voice_event("messenger_enter",sent as u128);
                if sent {self.field.active=false;self.field.ready=false;self.field.repeat=None;}
                return true;
            }
            if !focused {return matches!(k,2|3|7)}
            if modifiers_up() && send_keys(&[edit_vk(k)],h as HWND) {
                let now=Instant::now();
                self.field.target=h;
                self.field.kind=Some(Kind::Messenger);
                self.field.repeat=Some((k,now,now+std::time::Duration::from_millis(340)));
                SetTimer(self.h,PULSE,25,None);
            }
            return true;
        }
        if k == 4 {
            if !browser_app(exe) || self.field.target != h || !self.field.active {
                return false;
            }
            self.field.browser_ok=down;
            if down && !self.field.running && !self.field.pending && !self.author_busy
                && modifiers_up() && probe(h,exe,false,true).is_some() && modifiers_up()
                && send_keys(&[13],h as HWND) {
                self.field.active=false;
                self.field.ready=false;
            }
            return true;
        }
        if k == 5 && !down {
            if self.field.tap.take().is_none() {
                return false;
            }
            if !self.field.pending {
                return true;
            }
            self.field.pending = false;
            if matches!(self.field.kind, Some(Kind::Tencent|Kind::Messenger)) {
                return true;
            }
            if !self.field.active || self.field.target != h {
                if self.field.kind == Some(Kind::Search)
                    && self.field.target == h
                    && modifiers_up()
                    && !self.author_busy
                    && probe(h, exe, false, true) == Some(Kind::Search)
                {
                    send_keys(&[13], h as HWND);
                }
                return true;
            }
            if self.field.running {
                return true;
            }
            if self.field.ready
                && !self.author_busy
                && matches!(self.field.kind, Some(Kind::Chat | Kind::Search))
                && probe(h, exe, false, true) == self.field.kind
                && modifiers_up()
            {
                self.field.ready = false;
                send_keys(&[13], h as HWND);
            }
            return true;
        }
        if !down {
            return false;
        }
        if k == 5 && self.field.running {
            // A tap during drain must not turn into a later submit or a new Win+H.
            self.field.pending = false;
            return true;
        }
        if k != 5 {
            if !self.field.active || self.field.target != h {
                return false;
            }
            if !self.qq_editing(h) && probe(h, exe, false, true).is_none() {
                self.field.active = false;
                return true;
            }
            if modifiers_up() {
                send_keys(&[edit_vk(k)], h as HWND);
                let now = Instant::now();
                self.field.repeat = Some((k, now, now + std::time::Duration::from_millis(320)));
                SetTimer(self.h, PULSE, 25, None);
            }
            return true;
        }
        if matches!(exe,"weixin.exe"|"wxwork.exe") && messenger::main_window(h as HWND) {
            self.g[5]=Default::default();
            if self.author_busy || !modifiers_up() || self.field.pending {return true}
            let start=Instant::now();
            self.restore_cursor();
            let exe=self.ctx.exe.as_str();
            self.field.repeat=None;
            self.field.ready=false;
            let already=probe(h,exe,true,false)==Some(Kind::Messenger)
                && (exe=="wxwork.exe" || self.field.active && self.field.target==h);
            if !already && (!messenger::focus_input(h as HWND) || probe(h,exe,true,false)!=Some(Kind::Messenger)){
                self.field.active=false;
                self.field.tap=None;
                voice_event("chat_focus_failed",start.elapsed().as_millis());
                self.operation_notice("未找到聊天输入框 · 请点击输入区");
                return true
            }
            self.field.target=h;
            self.field.kind=Some(Kind::Messenger);
            self.field.active=true;
            self.field.tap=Some(start);
            self.field.pending=true;
            voice_event("chat_focus",start.elapsed().as_millis());
            SetTimer(self.h,PULSE,25,None);
            return true;
        }
        let same = self.qq_editing(h)
            || self.field.active && self.field.target == h && probe(h, exe, false, true).is_some();
        let kind = if self.open_code(h) { Some(Kind::Text) } else if exe == "qqlive.exe"
            && super::tencent::home(h as HWND)
            && self.c.scenes[self.c.selected].apps.iter().any(|a| a == exe)
            && self.c.scenes[self.c.selected].keys[5] == [0; 3]
            && !self.c.uniform
        {
            Some(Kind::Tencent)
        } else if terminal(exe) {
            Some(Kind::Terminal)
        } else if same {
            self.field.kind
        } else {
            probe(h, exe, true, false)
        };
        if kind.is_none() {
            self.field.active = false;
            return false;
        }
        if !same {
            self.field.active = false;
            self.field.ready = false;
        }
        self.field.target = h;
        self.field.kind = kind;
        self.field.tap = Some(Instant::now());
        self.field.pending = true;
        self.g[5] = Default::default();
        SetTimer(self.h, PULSE, 25, None);
        true
    }
    pub(super) fn open_code(&self, h: usize) -> bool {
        self.ctx.exe == "opencode-desktop.exe" && self.ctx.window == h
            && self.direct && self.c.auto && !self.c.uniform && self.c.universal.enabled
            && !self.c.universal.restricted(&self.ctx.exe)
            && !self.c.scenes[self.c.selected].apps.iter().any(|a| a == &self.ctx.exe)
    }
    pub(super) unsafe fn open_edge(&mut self, k: usize, down: bool, h: usize) -> bool {
        use std::io::Write;
        use std::os::windows::process::CommandExt;
        if !down && self.field.open_repeat.is_some_and(|v| v.1==k) {
            self.field.open_repeat=None;
            return true;
        }
        if !self.open_code(h) || !matches!(k,0..=4|7|8) || self.c.global[k]!=[0;3]
            || self.guard.is_some() || self.pointer.active || self.test || self.learn.is_some()
            || GetForegroundWindow() as usize!=h {return false;}
        if k==8 {
            if down && modifiers_up() && !self.field.running {
                self.field_on_switch();
                send_keys(&[18,36],h as HWND);
            }
            return true;
        }
        // Only a deliberate OK press in the focused composer can submit.
        // Home selection continues through the navigator, never a generic Enter.
        if k == 4 {
            if !down || self.field.running || self.field.pending || !modifiers_up() {
                return true;
            }
            if probe(h, &self.ctx.exe, false, false) == Some(Kind::OpenPrompt) {
                self.field.open_repeat = None;
                if modifiers_up() && send_keys(&[13], h as HWND) {
                    self.field.ready = false;
                }
                return true;
            }
        }
        // A keyboard-focused prompt may have been clicked or focused by the
        // dictation helper after the initial field probe. Bind to it on key-down.
        if matches!(k,2|3|7) {
            if down && modifiers_up() && probe(h,&self.ctx.exe,true,false)==Some(Kind::OpenPrompt) {
                self.g[k]=Default::default();
                if send_keys(&[edit_vk(k)],h as HWND) {
                    let now=Instant::now();
                    self.field.open_repeat=Some((h,k,now,now+std::time::Duration::from_millis(315)));
                    SetTimer(self.h,PULSE,20,None);
                }
                return true;
            }
            if k==7 {
                self.g[k]=Default::default();
                return true;
            }
        }
        if let Some(p)=self.field.open_pipe.as_mut(){
            if writeln!(p,"{}",if down{k}else{k+10}).is_ok(){return true;}
            self.field.open_pipe=None;
        }
        if down && modifiers_up(){
            if let Ok(mut child)=std::process::Command::new(self.path.with_file_name("MiVoice.exe"))
                .args(["--open-nav",&h.to_string()]).creation_flags(0x08000000)
                .stdin(std::process::Stdio::piped()).spawn(){
                self.field.open_pipe=child.stdin.take();
                if let Some(p)=self.field.open_pipe.as_mut(){let _=writeln!(p,"{k}");}
            }
        }
        true
    }
    pub(super) unsafe fn field_tick(&mut self) {
        let h = GetForegroundWindow() as usize;
        self.tencent_tick(h);
        if let Some((k,start,next))=self.field.chat_hold {
            if self.paused||self.pointer.active||self.desk.is_some()||self.author_busy||self.test||self.learn.is_some()
                ||!self.chat_available(k)||self.ctx.window!=h||!self.pressed.contains(&self.c.codes[k])
                ||start.elapsed().as_secs()>=12||GetAsyncKeyState(1)<0{
                self.field.chat_hold=None;
            }else if Instant::now()>=next{
                let delay=if self.field.chat_reading{85}else if start.elapsed().as_millis()<800{130}else{100};
                self.field.chat_hold=self.chat_move(h as HWND,k).then(||(k,start,Instant::now()+std::time::Duration::from_millis(delay)));
            }
        }
        if self.field.active && !self.field.running && self.field.kind==Some(Kind::Messenger)
            && (GetAsyncKeyState(1)<0 || GetAsyncKeyState(2)<0
                || (self.ctx.exe=="wxwork.exe" && !work_caret(h as HWND))) {
            self.field.active=false;
            self.field.repeat=None;
        }
        if let Some((origin,k,start,next))=self.field.open_repeat {
            if h!=origin || !self.open_code(h) || !self.pressed.contains(&self.c.codes[k])
                || self.paused || self.test || self.guard.is_some() || self.pointer.active
                || self.desk.is_some() || self.learn.is_some() || !modifiers_up()
                || start.elapsed().as_secs()>=10 {
                self.field.open_repeat=None;
            } else if Instant::now()>=next {
                self.field.open_repeat=if probe(h,&self.ctx.exe,false,true)==Some(Kind::OpenPrompt)
                    && modifiers_up() && send_keys(&[edit_vk(k)],h as HWND) {
                    Some((h,k,start,Instant::now()+std::time::Duration::from_millis(55)))
                } else {None};
            }
        }
        if let Some((target, edit, k, start, next)) = self.field.note_repeat {
            if target != h
                || !self.pressed.contains(&self.c.codes[k])
                || self.paused
                || self.test
                || self.guard.is_some()
                || self.desk.is_some()
                || self.pointer.active
                || self.learn.is_some()
                || start.elapsed().as_secs() >= 10
                || !modifiers_up()
            {
                self.field.note_repeat = None;
            } else if Instant::now() >= next {
                let selected = k == 7 && runtime::notepad_selected(h as HWND);
                if selected || !note_send(h, edit, k, self.field.selecting == Some((h, edit))) {
                    self.field.note_repeat = None;
                } else {
                    self.field.note_repeat = Some((
                        h,
                        edit,
                        k,
                        start,
                        Instant::now() + std::time::Duration::from_millis(60),
                    ));
                }
            }
        }
        if let Some((pid, at, origin)) = self.field.draft_launch {
            let mut current = 0;
            GetWindowThreadProcessId(h as HWND, &mut current);
            if !self.pressed.contains(&self.c.codes[5])
                || at.elapsed().as_secs() >= 3
                || (current != pid && h != origin)
                || self.paused
                || self.test
                || self.pointer.active
                || self.desk.is_some()
                || self.prefs.no_field_voice
                || self.guard.is_some()
                || self.author_busy
            {
                self.field.draft_launch = None;
                return;
            }
            if current == pid {
                if self.ctx.window != h {
                    self.sync();
                }
                if self.ctx.window == h
                    && self.ctx.exe == "mivoice.exe"
                    && probe(h, "mivoice.exe", true, false) == Some(Kind::Draft)
                {
                    self.field.draft_launch = None;
                    self.field.target = h;
                    self.field.kind = Some(Kind::Draft);
                    self.field.tap = Some(at - std::time::Duration::from_millis(300));
                    self.field.pending = true;
                }
            }
        }
        if self.field.target != h
            || self.paused
            || self.test
            || self.pointer.active
            || self.desk.is_some()
            || self.prefs.no_field_voice
            || self.guard.is_some()
        {
            self.field.active = false;
            self.field.pending = false;
            self.field.repeat = None;
            return;
        }
        if let Some((k, start, next)) = self.field.repeat {
            if !self.pressed.contains(&self.c.codes[k])
                || start.elapsed().as_secs() >= 12
                || !modifiers_up()
            {
                self.field.repeat = None
            } else if Instant::now() >= next {
                if !self.qq_editing(h) && probe(h, &self.ctx.exe, false, true).is_none() {
                    self.field.repeat = None;
                    return;
                }
                send_keys(&[edit_vk(k)], h as HWND);
                self.field.repeat = Some((
                    k,
                    start,
                    Instant::now() + std::time::Duration::from_millis(58),
                ));
            }
        }
        if self.field.pending
            && self
                .field
                .tap
                .is_some_and(|t| t.elapsed().as_millis() >= 300)
        {
            self.field.pending = false;
            if !self.pressed.contains(&self.c.codes[5]) || self.author_busy || !modifiers_up() {
                return;
            }
            if self.field.kind == Some(Kind::Terminal) {
                use std::os::windows::process::CommandExt;
                if let Ok(child) =
                    std::process::Command::new(self.path.with_file_name("MiVoice.exe"))
                        .arg("--terminal-draft")
                        .creation_flags(0x08000000)
                        .spawn()
                {
                    self.field.draft_launch = Some((child.id(), Instant::now(), h));
                }
                return;
            }
            if !self.open_code(h) && self.field.kind != Some(Kind::Tencent)
                && probe(h, &self.ctx.exe, false, true).is_none()
            {
                return;
            }
            self.field.selecting = None;
            self.field.active = true;
            self.field.ready = false;
            self.field.running = true;
            self.stream_pending = Some((Instant::now() - std::time::Duration::from_millis(220), h));
        }
    }
    pub(super) fn release_draft(&mut self) {
        self.field.draft_launch = None;
    }
    pub(super) fn field_on_switch(&mut self) {
        self.field.chat_reading=false;
        self.field.chat_hold=None;
        self.field.open_pipe = None;
        self.field.open_repeat = None;
        self.field.qq = Default::default();
        self.field.note_repeat = None;
        self.field.selecting = None;
        self.field.active = false;
        self.field.ready = false;
        self.field.pending = false;
        self.field.repeat = None;
    }
    pub(super) fn qq_editing(&self, h: usize) -> bool {
        self.field.active && self.field.target == h && self.tencent_voice()
    }
    pub(super) fn tencent_voice(&self) -> bool {
        self.field.kind == Some(Kind::Tencent)
    }
    pub(super) fn field_submit(&self) -> bool {
        matches!(self.field.kind, Some(Kind::Chat | Kind::Search))
    }
    pub(super) fn field_busy(&self) -> bool {
        self.field.chat_hold.is_some() || self.field.qq.busy() || self.field.open_repeat.is_some()
            || self.field.note_repeat.is_some()
            || self.field.draft_launch.is_some()
            || self.field.pending
            || self.field.repeat.is_some()
    }
    pub(super) fn field_result(&mut self, status: usize) {
        if self.field.running
            && self.tencent_voice()
            && status == 159
            && self.field.target == self.ctx.window
            && self.ctx.exe == "qqlive.exe"
        {
            self.field.active = true;
        }
        self.field.finish(status);
    }
}
impl State {
    fn finish(&mut self, status: usize) {
        if !self.running {
            return;
        }
        self.running = false;
        self.ready = self.active && status == 114;
        if !matches!(status, 114 | 159 | 155) {
            self.active = false;
            self.repeat = None;
            self.pending = false;
            self.tap = None;
        }
    }
}
#[test]
fn canceled_start_cannot_send_or_keep_editing() {
    for status in [102, 106, 111, 112, 154] {
        let mut s = State {
            active: true,
            running: true,
            ready: true,
            pending: true,
            tap: Some(Instant::now()),
            ..Default::default()
        };
        s.finish(status);
        assert!(!s.running && !s.active && !s.ready && !s.pending && s.tap.is_none());
        s.finish(114);
        assert!(!s.ready);
    }
    for (active, status, ready) in [
        (false, 114, false),
        (true, 114, true),
        (true, 159, false),
        (true, 155, false),
    ] {
        let mut s = State {
            active,
            running: true,
            ..Default::default()
        };
        s.finish(status);
        assert_eq!(s.ready, ready);
    }
}
unsafe fn note_send(h: usize, edit: usize, k: usize, select: bool) -> bool {
    if runtime::notepad_editor(h as HWND) != Some(edit as HWND) {
        return false;
    }
    if k == 7 && GetWindowLongW(edit as HWND, GWL_STYLE) & (0x800 | 0x20) != 0 {
        return false;
    }
    let key = edit_vk(k);
    if select && k < 4 {
        send_keys(&[16, key], h as HWND)
    } else {
        send_keys(&[key], h as HWND)
    }
}
fn edit_vk(k: usize) -> u16 {
    match k {
        0 => 38,
        1 => 40,
        2 => 37,
        3 => 39,
        _ => 8,
    }
}
unsafe fn modifiers_up() -> bool {
    [16, 17, 18, 91, 92]
        .iter()
        .all(|&k| GetAsyncKeyState(k) >= 0)
}
#[test]
fn field_rules() {
    assert!(excluded("chatgpt.exe") && terminal("motty.exe"));
    assert_eq!(purpose("winword.exe", "", "", ""), Kind::Text);
    assert_eq!(purpose("notepad.exe", "searchbox", "", "搜索"), Kind::Text);
    assert_eq!(purpose("chrome.exe", "searchbox", "", ""), Kind::Search);
    assert_eq!(purpose("weixin.exe", "", "", "输入消息"), Kind::Chat);
    assert_eq!(purpose("mivoice.exe", "searchbox", "", "搜索"), Kind::Draft);
    assert_eq!([0, 1, 2, 3, 7].map(edit_vk), [38, 40, 37, 39, 8]);
}

#[test]
#[ignore = "Uses only a temporary MiScenes QA window"]
fn field_live() {
    unsafe {
        for _ in 0..130 {
            let h = GetForegroundWindow();
            let mut buf = [0u16; 96];
            let n = GetWindowTextW(h, buf.as_mut_ptr(), 96).max(0) as usize;
            let title = String::from_utf16_lossy(&buf[..n]);
            if title.starts_with("MiScenes-QA-field-") {
                let found = probe(h as usize, "fixture.exe", true, false);
                println!("{} {:?}", title, found);
                assert_eq!(
                    found,
                    if title.ends_with("edit") {
                        Some(Kind::Text)
                    } else {
                        None
                    }
                );
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        panic!("test window not focused");
    }
}
