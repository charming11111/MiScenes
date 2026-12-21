#![windows_subsystem = "windows"]
use std::{
    io::Write,
    mem::{size_of, zeroed},
    ptr::null_mut as nil,
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::LibraryLoader::GetModuleHandleW,
    UI::{Input::*, WindowsAndMessaging::*},
};
fn remote(s: &str) -> bool {
    let s = s.to_ascii_uppercase();
    s.contains("VID&012717_PID&32B8") || s.contains("VID_2717&PID_32B8")
}
fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

use std::cell::RefCell;
const KEYS: [&str; 12] = [
    "确定 OK",
    "方向 上",
    "方向 下",
    "方向 左",
    "方向 右",
    "话筒",
    "主页（小房子）",
    "返回（左箭头）",
    "菜单（三横线）",
    "音量 ＋",
    "音量 －",
    "电源（可跳过）",
];
#[derive(Default)]
struct Step {
    n: usize,
    found: Vec<String>,
}
thread_local! {static STEP:RefCell<Step>=RefCell::new(Step::default());}
unsafe fn set(h: HWND, id: i32, t: &str) {
    SetDlgItemTextW(h, id, w(t).as_ptr());
}
unsafe fn update(h: HWND) {
    let (i, r) = STEP.with_borrow(|s| (s.n, s.found.join(" / ")));
    if i >= 12 {
        set(h, 1, "检测结束");
        set(h, 2, "已保存本轮结果");
        set(h, 3, "请回到对话告诉我“完成”。");
        set(h, 4, "");
        set(h, 5, "关闭");
        ShowWindow(GetDlgItem(h, 6), SW_HIDE);
        return;
    }
    set(
        h,
        1,
        &format!("小米遥控器     /     第 {} 项，共 12 项", i + 1),
    );
    set(h, 2, KEYS[i]);
    set(
        h,
        3,
        if i == 11 {
            "可能触发系统关机或睡眠。建议跳过，请勿长按。"
        } else {
            "只轻按上面这个键一次。等 2 秒后，用鼠标点下一项。"
        },
    );
    set(
        h,
        4,
        if r.is_empty() {
            "暂未收到信号 · 无信号也可以继续"
        } else {
            &r
        },
    );
    set(
        h,
        5,
        if i == 11 {
            if r.is_empty() {
                "跳过并结束"
            } else {
                "保存并结束"
            }
        } else {
            "下一项   →"
        },
    );
}
unsafe fn record(h: HWND, s: String) {
    let changed = STEP.with_borrow_mut(|t| {
        if t.n >= 12 || t.found.contains(&s) || t.found.len() > 8 {
            return false;
        }
        t.found.push(s);
        true
    });
    if changed {
        update(h)
    }
}
unsafe extern "system" fn callback(h: HWND, m: u32, a: usize, b: isize) -> isize {
    match m {
        WM_COMMAND if a == 5 || a == 6 => {
            let (i, r) = STEP.with_borrow(|s| (s.n, s.found.clone()));
            if i >= 12 {
                DestroyWindow(h);
                return 0;
            }
            if a == 5 {
                let Ok(mut f) = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open("按键实测.tsv")
                else {
                    return 0;
                };
                if writeln!(
                    f,
                    "{}\t{}\t{}",
                    i + 1,
                    KEYS[i],
                    if r.is_empty() {
                        if i == 11 {
                            "跳过或无信号".to_string()
                        } else {
                            "无信号".to_string()
                        }
                    } else {
                        r.join(" / ")
                    }
                )
                .is_err()
                {
                    return 0;
                }
            }
            STEP.with_borrow_mut(|s| {
                if a == 5 {
                    s.n += 1
                }
                s.found.clear()
            });
            SetFocus(h);
            update(h);
            return 0;
        }
        WM_CONTEXTMENU => return 0,
        WM_APPCOMMAND if GetForegroundWindow() == h => {
            let c = (b >> 16) & 0xfff;
            if matches!(c, 8..=10) {
                record(h, format!("媒体消息 {}", c));
                return 1;
            }
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            return 0;
        }
        WM_INPUT => {
            let mut buf = [0usize; 512];
            let mut n = size_of::<[usize; 512]>() as u32;
            if GetRawInputData(
                b as _,
                RID_INPUT,
                buf.as_mut_ptr().cast(),
                &mut n,
                size_of::<RAWINPUTHEADER>() as u32,
            ) != u32::MAX
            {
                let r = &*(buf.as_ptr() as *const RAWINPUT);
                if GetForegroundWindow() == h && is_remote(r.header.hDevice) {
                    if r.header.dwType == RIM_TYPEKEYBOARD {
                        let k = r.data.keyboard;
                        if k.Flags & 1 == 0 {
                            record(
                                h,
                                format!("VK {}   SC {}   E {}", k.VKey, k.MakeCode, k.Flags & 6),
                            );
                        }
                    }
                    if r.header.dwType == RIM_TYPEHID {
                        let hid = &r.data.hid;
                        record(
                            h,
                            format!(
                                "consumer report size={} count={}",
                                hid.dwSizeHid, hid.dwCount
                            ),
                        );
                    }
                }
            }
        }

        _ => {}
    }
    DefWindowProcW(h, m, a, b)
}
fn main() {
    unsafe {
        let inst = GetModuleHandleW(nil());
        let cls = w("MiKeySurvey");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(callback),
            hInstance: inst,
            lpszClassName: cls.as_ptr(),
            hCursor: LoadCursorW(nil(), IDC_ARROW),
            hbrBackground: (COLOR_WINDOW + 1) as _,
            ..zeroed()
        };
        RegisterClassW(&wc);
        let h = CreateWindowExW(
            0,
            cls.as_ptr(),
            w("逐键检测 · 不发送映射动作").as_ptr(),
            WS_CAPTION | WS_SYSMENU,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            620,
            352,
            nil(),
            nil(),
            inst,
            nil(),
        );
        for (id, x, y, width, height, size) in [
            (1, 25, 19, 550, 30, 17),
            (2, 25, 60, 550, 58, 33),
            (3, 25, 132, 550, 36, 18),
            (4, 25, 181, 550, 50, 16),
            (5, 363, 240, 192, 43, 17),
            (6, 25, 240, 144, 43, 17),
        ] {
            let c = CreateWindowExW(
                0,
                w(if id < 5 { "STATIC" } else { "BUTTON" }).as_ptr(),
                w("重测此键").as_ptr(),
                WS_CHILD | WS_VISIBLE,
                x,
                y,
                width,
                height,
                h,
                id as HMENU,
                inst,
                nil(),
            );
            let f = CreateFontW(
                -size,
                0,
                0,
                0,
                if id == 2 { 650 } else { 400 },
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                w("Microsoft YaHei UI").as_ptr(),
            );
            SendMessageW(c, WM_SETFONT, f as usize, 1);
        }
        let dev = [(1, 6), (12, 1)].map(|(p, u)| RAWINPUTDEVICE {
            usUsagePage: p,
            usUsage: u,
            dwFlags: 0,
            hwndTarget: h,
        });
        if RegisterRawInputDevices(dev.as_ptr(), 2, size_of::<RAWINPUTDEVICE>() as u32) == 0 {
            return;
        }
        update(h);
        ShowWindow(h, SW_SHOW);
        SetForegroundWindow(h);
        SetFocus(h);
        let mut msg = zeroed();
        while GetMessageW(&mut msg, nil(), 0, 0) > 0 {
            if matches!(msg.message, WM_KEYDOWN | WM_KEYUP)
                && msg.wParam != 173
                && msg.wParam != 174
                && msg.wParam != 175
            {
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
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
use windows_sys::Win32::UI::Input::KeyboardAndMouse::SetFocus;
