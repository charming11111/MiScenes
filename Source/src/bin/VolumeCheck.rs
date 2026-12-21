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
fn log(s: String) {
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open("volume.txt")
    {
        let _ = writeln!(
            file,
            "{} {}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis(),
            s
        );
    }
}
unsafe extern "system" fn callback(h: HWND, m: u32, a: usize, b: isize) -> isize {
    match m {
        WM_ACTIVATE => log(format!("focus {}", a & 65535)),
        WM_APPCOMMAND => {
            let cmd = (b >> 16) & 0xfff;
            if matches!(cmd, 8..=10) {
                log(format!("volume-command {}", cmd));
            }
        }
        WM_KEYDOWN if matches!(a, 173..=175) => log(format!("volume-key {}", a)),
        WM_TIMER => {
            DestroyWindow(h);
            return 0;
        }
        WM_DESTROY => {
            log("finished".into());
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
                if is_remote(r.header.hDevice) {
                    if r.header.dwType == RIM_TYPEKEYBOARD {
                        let k = r.data.keyboard;
                        if k.Flags & 1 == 0 {
                            log(format!("remote vk={} scan={}", k.VKey, k.MakeCode));
                        }
                    }
                    if r.header.dwType == RIM_TYPEHID {
                        let hid = &r.data.hid;
                        log(format!(
                            "consumer report size={} count={}",
                            hid.dwSizeHid, hid.dwCount
                        ));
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
        let label = std::env::args().nth(1).unwrap_or_else(|| "音量－".into());
        let inst = GetModuleHandleW(nil());
        let cls = w("MiVolumeTest");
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
            w(&format!("小米遥控器 · 单键检测 · {}", label)).as_ptr(),
            WS_CAPTION | WS_SYSMENU,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            480,
            160,
            nil(),
            nil(),
            inst,
            nil(),
        );
        CreateWindowExW(
            0,
            w("STATIC").as_ptr(),
            w(&format!(
                "本轮只测【{}】。请让本窗口保持前台。\n\n轻按一次，等 2 秒，再长按 3 秒后松开。",
                label
            ))
            .as_ptr(),
            WS_CHILD | WS_VISIBLE,
            20,
            20,
            437,
            86,
            h,
            nil(),
            inst,
            nil(),
        );
        let devices = [(1, 6), (12, 1)].map(|(p, u)| RAWINPUTDEVICE {
            usUsagePage: p,
            usUsage: u,
            dwFlags: RIDEV_INPUTSINK,
            hwndTarget: h,
        });
        log(format!(
            "register {}",
            RegisterRawInputDevices(devices.as_ptr(), 2, size_of::<RAWINPUTDEVICE>() as u32)
        ));
        ShowWindow(h, SW_SHOW);
        SetForegroundWindow(h);
        SetTimer(h, 1, 180000, None);
        let mut msg = zeroed();
        while GetMessageW(&mut msg, nil(), 0, 0) > 0 {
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
