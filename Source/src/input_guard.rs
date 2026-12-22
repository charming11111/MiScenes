// Query control types only. Never read text, password values or browser history.
use std::sync::{mpsc, OnceLock};
use std::time::Duration;
use windows::Win32::{System::Com::*, UI::Accessibility::*};
type Request = (usize, mpsc::Sender<bool>);

fn protected(kind: UIA_CONTROLTYPE_ID, password: bool, role: &str) -> bool {
    password
        || kind == UIA_EditControlTypeId
        || role
            .split_whitespace()
            .any(|r| matches!(r, "textbox" | "searchbox" | "spinbutton"))
}

fn worker(rx: mpsc::Receiver<Request>) {
    unsafe {
        if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
            return;
        }
        if let Ok(ui) =
            CoCreateInstance::<_, IUIAutomation>(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
        {
            for (window, reply) in rx {
                let result = ui
                    .GetFocusedElement()
                    .map(|e| {
                        let kind = e.CurrentControlType().unwrap_or_default();
                        let role = e.CurrentAriaRole().unwrap_or_default().to_string();
                        protected(
                            kind,
                            e.CurrentIsPassword().unwrap_or_default().as_bool(),
                            &role,
                        )
                    })
                    .unwrap_or(true);
                let _ = reply.send(result || super::GetForegroundWindow() as usize != window);
            }
        }
        CoUninitialize();
    }
}

pub fn editing(window: usize) -> bool {
    static CHANNEL: OnceLock<mpsc::SyncSender<Request>> = OnceLock::new();
    let tx = CHANNEL.get_or_init(|| {
        let (tx, rx) = mpsc::sync_channel(1);
        let _ = std::thread::Builder::new()
            .name("browser-focus".into())
            .spawn(move || worker(rx));
        tx
    });
    let (reply, rx) = mpsc::channel();
    tx.try_send((window, reply)).is_err()
        || rx.recv_timeout(Duration::from_millis(90)).unwrap_or(true)
}

#[test]
fn protect_browser_fields() {
    assert!(protected(UIA_EditControlTypeId, false, ""));
    assert!(protected(UIA_DocumentControlTypeId, false, "textbox"));
    assert!(protected(UIA_CustomControlTypeId, false, "searchbox"));
    assert!(protected(UIA_PaneControlTypeId, true, ""));
    assert!(!protected(UIA_DocumentControlTypeId, false, "document"));
    assert!(!protected(UIA_ButtonControlTypeId, false, "button"));
}

pub fn sensitive(a: usize, video: bool) -> bool {
    matches!(a,1..=5|9|11..=14|22..=25|27|0x1000..=0x17ff) || (video && matches!(a, 20 | 21))
}
#[test]
fn distinguish_video_wheel_from_reading() {
    for a in [20, 21] {
        assert!(sensitive(a, true));
        assert!(!sensitive(a, false));
    }
    for a in 6..=8 {
        assert!(!sensitive(a, true));
    }
}
