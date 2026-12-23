use super::*;
use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    mpsc,
};
use windows_sys::Win32::UI::Accessibility::*;
pub const CHANGED: u32 = WM_APP + 44;
pub const FAILED: u32 = WM_APP + 45;
static DEST: AtomicUsize = AtomicUsize::new(0);
static POSTED: AtomicBool = AtomicBool::new(false);
unsafe extern "system" fn event(
    _: HWINEVENTHOOK,
    ev: u32,
    win: HWND,
    obj: i32,
    child: i32,
    _: u32,
    _: u32,
) {
    if win.is_null() || obj != 0 || child != 0 {
        return;
    }
    if ev == EVENT_OBJECT_NAMECHANGE && win != GetForegroundWindow() {
        return;
    }
    let dest = DEST.load(Ordering::Relaxed);
    if dest != 0
        && !POSTED.swap(true, Ordering::Relaxed)
        && PostMessageW(dest as _, CHANGED, 0, 0) == 0
    {
        ack()
    }
}
pub fn ack() {
    POSTED.store(false, Ordering::Relaxed)
}
pub struct Watch([HWINEVENTHOOK; 2]);
impl Watch {
    pub unsafe fn install(h: HWND) -> Self {
        DEST.store(h as _, Ordering::Relaxed);
        Self(
            [EVENT_SYSTEM_FOREGROUND, EVENT_OBJECT_NAMECHANGE].map(|id| {
                SetWinEventHook(
                    id,
                    id,
                    nil(),
                    Some(event),
                    0,
                    0,
                    WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
                )
            }),
        )
    }
    pub fn interval(&self) -> u32 {
        if self.0.iter().any(|x| x.is_null()) {
            650
        } else {
            2500
        }
    }
}
impl Drop for Watch {
    fn drop(&mut self) {
        DEST.store(0, Ordering::Relaxed);
        for &h in &self.0 {
            if !h.is_null() {
                unsafe {
                    UnhookWinEvent(h);
                }
            }
        }
    }
}
pub unsafe fn notepad_editor(fg:HWND)->Option<HWND>{
    let mut info:GUITHREADINFO=zeroed();
    info.cbSize=size_of::<GUITHREADINFO>() as u32;
    let tid=GetWindowThreadProcessId(fg,nil());
    if tid==0 || GetGUIThreadInfo(tid,&mut info)==0{return None;}
    let edit=info.hwndFocus;
    if edit.is_null() || GetAncestor(edit,GA_ROOT)!=fg{return None;}
    let mut buf=[0u16;96];
    let n=GetClassNameW(edit,buf.as_mut_ptr(),96);
    let class=String::from_utf16_lossy(&buf[..n.max(0) as usize]).to_ascii_lowercase();
    if !(class.starts_with("richedit") || (class=="edit" && GetWindowLongW(edit,GWL_STYLE)&4!=0)){return None;}
    (GetForegroundWindow()==fg).then_some(edit)
}
// Never repeat Backspace
// after clearing a selection, even if the remote is still held.
pub unsafe fn notepad_selected(fg:HWND)->bool {
    let Some(edit)=notepad_editor(fg) else{return false};
    if GetWindowLongW(edit,GWL_STYLE)&(0x800|0x20)!=0{return false}
    let (mut start,mut end)=(0u32,0u32);
    let mut result=0usize;
    const GET_SELECTION:u32=0x00b0;
    if SendMessageTimeoutW(edit,GET_SELECTION,&mut start as *mut _ as usize,
        &mut end as *mut _ as isize,SMTO_ABORTIFHUNG|SMTO_BLOCK,100,&mut result)==0
        ||start==end||notepad_editor(fg)!=Some(edit){return false}
    true
}
// Scroll the document viewport without moving the caret or replacing a selection.
pub unsafe fn scroll_notepad(fg:HWND,down:bool,page:bool)->bool{
    let Some(edit)=notepad_editor(fg) else{return false};
    GetForegroundWindow()==fg && PostMessageW(edit,WM_VSCROLL,usize::from(down)+2*usize::from(page),0)!=0
}
pub unsafe fn editing(fg: HWND) -> bool {
    let mut info: GUITHREADINFO = zeroed();
    info.cbSize = size_of::<GUITHREADINFO>() as u32;
    let tid = GetWindowThreadProcessId(fg, nil());
    if tid == 0 || GetGUIThreadInfo(tid, &mut info) == 0 {
        return false;
    }
    if !info.hwndCaret.is_null() && info.flags & GUI_CARETBLINKING != 0 {
        return true;
    }
    if info.hwndFocus.is_null() {
        return false;
    }
    let mut buf = [0u16; 64];
    let n = GetClassNameW(info.hwndFocus, buf.as_mut_ptr(), 64);
    let cls = String::from_utf16_lossy(&buf[..n as usize]).to_ascii_lowercase();
    cls == "edit" || cls.starts_with("richedit")
}
// Keep key-down and key-up together, even when the user exits mid-press.
struct Job {
    win: usize,
    action: usize,
    born: Instant,
    generation: usize,
}
pub struct Player {
    tx: Option<mpsc::SyncSender<Job>>,
    thread: Option<std::thread::JoinHandle<()>>,
    generation: std::sync::Arc<AtomicUsize>,
}
impl Player {
    pub fn new(h: HWND) -> Self {
        let dest = h as usize;
        let (tx, rx) = mpsc::sync_channel::<Job>(3);
        let generation = std::sync::Arc::new(AtomicUsize::new(0));
        let active = generation.clone();
        let thread = std::thread::Builder::new()
            .name("player".into())
            .spawn(move || {
                while let Ok(j) = rx.recv() {
                    unsafe {
                        if j.born.elapsed().as_millis() > 180
                            || active.load(Ordering::Acquire) != j.generation
                            || GetForegroundWindow() as usize != j.win
                            || [
                                VK_CONTROL,
                                VK_SHIFT,
                                VK_MENU,
                                VK_LWIN,
                                VK_RWIN,
                                VK[j.action],
                            ]
                            .iter()
                            .any(|k| GetAsyncKeyState(*k as i32) < 0)
                        {
                            continue;
                        }
                        if !player_press(j.action) {
                            PostMessageW(dest as _, FAILED, 0, 0);
                        }
                    }
                }
            })
            .ok();
        Self {
            tx: Some(tx),
            thread,
            generation,
        }
    }
    pub fn send(&self, fg: HWND, action: usize) -> bool {
        self.tx.as_ref().is_some_and(|tx| {
            tx.try_send(Job {
                win: fg as _,
                action,
                born: Instant::now(),
                generation: self.generation.load(Ordering::Acquire),
            })
            .is_ok()
        })
    }
    pub fn cancel(&self) {
        self.generation.fetch_add(1, Ordering::Release);
    }
}
impl Drop for Player {
    fn drop(&mut self) {
        self.cancel();
        self.tx.take();
        if let Some(th) = self.thread.take() {
            let _ = th.join();
        }
    }
}
