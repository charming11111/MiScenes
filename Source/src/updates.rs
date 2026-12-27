use super::*;
use std::sync::mpsc;
use std::time::{SystemTime, UNIX_EPOCH};
use windows_sys::Win32::Networking::WinHttp::*;

pub const REPO: &str = "https://github.com/charming11111/MiScenes";
pub const VERSION: &str = "0.14 Beta 9";
pub const TAG: &str = "v0.14-beta.9";
pub const TIMER: usize = 6100;
pub const DOWNLOADED: u32 = WM_APP + 97;
pub const READY: u32 = WM_APP + 96;

#[derive(Clone, Default)]
pub enum Status {
    #[default]
    Idle,
    Checking,
    Current,
    New(String),
    Downloading(String),
    Failed,
}
impl Status {
    pub fn description(&self) -> String {
        match self {
            Self::Idle => "检查 GitHub 上的正式版和测试版".into(),
            Self::Checking => "正在连接 GitHub…".into(),
            Self::Current => "已是最新版本".into(),
            Self::Downloading(_) => "正在下载并校验，请勿退出".into(),
            Self::New(tag) => format!("发现新版本  {tag}"),
            Self::Failed => "未能检查更新，稍后可重试".into(),
        }
    }
}
#[derive(Default)]
pub struct Checker {
    pub status: Status,
    pending: Option<mpsc::Receiver<Option<String>>>,
    manual: bool,
}

#[derive(serde::Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
}

fn version(tag: &str) -> Option<([u32; 3], u8, u32)> {
    if tag.len() > 40 {
        return None;
    }
    let (core, suffix) = tag
        .strip_prefix('v')?
        .split_once('-')
        .unwrap_or((tag.strip_prefix('v')?, ""));
    let number = |s: &str| {
        if s.bytes().all(|b| b.is_ascii_digit()) {
            s.parse::<u32>().ok()
        } else {
            None
        }
    };
    let mut it = core.split('.');
    let nums = [
        number(it.next()?)?,
        number(it.next()?)?,
        number(it.next().unwrap_or("0"))?,
    ];
    if it.next().is_some() || tag.ends_with('-') {
        return None;
    }
    let (stage, rev) = if suffix.is_empty() {
        (3, 0)
    } else {
        let (kind, n) = suffix.split_once('.').unwrap_or((suffix, "1"));
        (
            match kind {
                "alpha" => 0,
                "beta" => 1,
                "rc" => 2,
                _ => return None,
            },
            number(n)?,
        )
    };
    Some((nums, stage, rev))
}
fn newest(bytes: &[u8]) -> Option<String> {
    serde_json::from_slice::<Vec<Release>>(bytes)
        .ok()?
        .into_iter()
        .filter(|r| !r.draft)
        .filter_map(|r| {
            let key = version(&r.tag_name)?;
            if r.prerelease && key.1 == 3 {
                return None;
            }
            Some((key, r.tag_name))
        })
        .max()
        .map(|(_, tag)| tag)
}

struct Handle(*mut std::ffi::c_void);
impl Handle {
    fn new(p: *mut std::ffi::c_void) -> Option<Self> {
        if p.is_null() {
            None
        } else {
            Some(Self(p))
        }
    }
}
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            WinHttpCloseHandle(self.0);
        }
    }
}
fn from_feed(data: &[u8]) -> Option<String> {
    let xml = std::str::from_utf8(data).ok()?;
    xml.split("<entry>")
        .skip(1)
        .filter_map(|entry| {
            let meta = entry.split_once("<content")?.0;
            // Bare tags also appear in GitHub's feed. Only accept named MiScenes releases.
            if !meta.contains("<title>MiScenes ") {
                return None;
            }
            let tag = meta
                .split_once("href=\"https://github.com/charming11111/MiScenes/releases/tag/")?
                .1
                .split_once('"')?
                .0;
            Some((version(tag)?, tag.to_string()))
        })
        .max()
        .map(|(_, tag)| tag)
}
#[test]
fn feed_ignores_bare_tags() {
    let xml=br#"<entry><title>v9.0</title><link href="https://github.com/charming11111/MiScenes/releases/tag/v9.0"/><content/><entry><title>MiScenes 0.1 Beta</title><link href="https://github.com/charming11111/MiScenes/releases/tag/v0.1-beta.2"/><content/>"#;
    assert_eq!(from_feed(xml).as_deref(), Some("v0.1-beta.2"));
    assert_eq!(from_feed(b"oops"), None);
}
fn fetch() -> Option<String> {
    request(
        "api.github.com",
        "/repos/charming11111/MiScenes/releases?per_page=20",
    )
    .and_then(|b| newest(&b))
    .or_else(|| {
        request("github.com", "/charming11111/MiScenes/releases.atom").and_then(|b| from_feed(&b))
    })
}
fn request(hostname: &str, path: &str) -> Option<Vec<u8>> {
    request_limit(hostname, path, 2_097_152)
}
fn request_limit(hostname: &str, path: &str, limit: usize) -> Option<Vec<u8>> {
    unsafe {
        let session = Handle::new(WinHttpOpen(
            w("MiScenes Windows update check").as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            nil(),
            nil(),
            0,
        ))?;
        if WinHttpSetTimeouts(session.0, 4000, 5000, 5000, 8000) == 0 {
            return None;
        }
        let host = Handle::new(WinHttpConnect(session.0, w(hostname).as_ptr(), 443, 0))?;
        let req = Handle::new(WinHttpOpenRequest(
            host.0,
            w("GET").as_ptr(),
            w(path).as_ptr(),
            nil(),
            nil(),
            nil(),
            WINHTTP_FLAG_SECURE,
        ))?;
        if WinHttpSendRequest(req.0, nil(), 0, nil(), 0, 0, 0) == 0
            || WinHttpReceiveResponse(req.0, nil()) == 0
        {
            return None;
        }
        let mut code = 0u32;
        if WinHttpQueryHeaders(
            req.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            nil(),
            (&mut code as *mut u32).cast(),
            &mut 4,
            nil(),
        ) == 0
            || code != 200
        {
            return None;
        }
        let mut data = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let mut n = 0;
            if WinHttpReadData(req.0, buf.as_mut_ptr().cast(), buf.len() as u32, &mut n) == 0 {
                return None;
            }
            if n == 0 {
                break;
            }
            if data.len() + n as usize > limit {
                return None;
            }
            data.extend_from_slice(&buf[..n as usize]);
        }
        Some(data)
    }
}
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn due(last: u64, at: u64) -> bool {
    last == 0 || last > at || at - last >= 86400
}
fn classify(tag: Option<String>) -> Status {
    match tag {
        Some(t) if version(&t) > version(TAG) => Status::New(t),
        Some(t) if version(&t).is_some() => Status::Current,
        _ => Status::Failed,
    }
}
impl App {
    pub unsafe fn check_version(&mut self, manual: bool) {
        if matches!(self.updates.status, Status::Downloading(_))
            || self.updates.pending.is_some()
            || (!manual && self.prefs.disable_updates)
        {
            return;
        }
        let cache = self.path.with_file_name("update-check-v2.json");
        if !manual {
            if let Some((at, tag)) = fs::read(&cache)
                .ok()
                .and_then(|v| serde_json::from_slice::<(u64, Option<String>)>(&v).ok())
            {
                if !due(at, now()) {
                    self.updates.status = classify(tag);
                    view::update(self);
                    return;
                }
            }
        }
        let (tx, rx) = mpsc::channel();
        let hwnd = self.h as usize;
        self.updates.manual = manual;
        self.updates.pending = Some(rx);
        self.updates.status = Status::Checking;
        let _ = fs::write(cache, format!("[{},null]", now()));
        std::thread::spawn(move || {
            let _ = tx.send(fetch());
            PostMessageW(hwnd as _, READY, 0, 0);
        });
        view::update(self);
    }
    pub unsafe fn version_result(&mut self) {
        let Some(rx) = self.updates.pending.as_ref() else {
            return;
        };
        let Ok(result) = rx.try_recv() else { return };
        self.updates.pending = None;
        if let Ok(bytes) = serde_json::to_vec(&(now(), &result)) {
            let _ = fs::write(self.path.with_file_name("update-check-v2.json"), bytes);
        }
        self.updates.status = classify(result);
        if let Status::New(tag) = &self.updates.status {
            if !self.updates.manual && !self.prefs.disable_updates {
                let mut note = self.tip;
                note.uFlags = NIF_INFO;
                note.dwInfoFlags = NIIF_INFO;
                let title = w("MiScenes 有新版本");
                let msg = w(&format!("{tag} 已发布，请在「设置 → 关于」查看。"));
                note.szInfoTitle[..title.len()].copy_from_slice(&title);
                note.szInfo[..msg.len()].copy_from_slice(&msg);
                Shell_NotifyIconW(NIM_MODIFY, &note);
            }
        }
        view::update(self);
    }
    pub unsafe fn download_finished(&mut self) {
        if let Status::Downloading(tag) = &self.updates.status {
            self.updates.status = Status::New(tag.clone());
            view::update(self);
        }
    }
    pub unsafe fn about_action(&mut self, id: usize) {
        let url = match id {
            312 => {
                self.check_version(true);
                return;
            }
            313 => REPO.to_owned(),
            314 => format!("{REPO}/issues"),
            315 => self.path.with_file_name("libsbc-NOTICE.txt").to_string_lossy().to_string(),
            316 => self
                .path
                .with_file_name("LICENSE.txt")
                .to_string_lossy()
                .to_string(),
            317 => match &self.updates.status {
                Status::Downloading(_) => return,
                Status::New(t) if version(t) > version(TAG) => {
                    if MessageBoxW(self.h,w("只下载有变化的程序文件，备份配置后自动退出并重启 MiScenes。请先结束录音，保存正在编辑的设置。现在升级吗？").as_ptr(),w("增量升级").as_ptr(),MB_YESNO|MB_DEFBUTTON2)!=IDYES{return;}
                    let updater = self.path.with_file_name("MiScenesUpdater.exe");
                    if !updater.is_file() {
                        alert(self.h, "缺少升级程序，请从项目发布页安装完整版。");
                        return;
                    }
                    let tag = t.clone();
                    self.updates.status = Status::Downloading(tag.clone());
                    view::update(self);
                    download(tag, self.h as usize, updater);
                    return;
                }
                _ => format!("{REPO}/releases"),
            },
            318 => "https://github.com/charming11111".to_string(),
            _ => return,
        };
        if ShellExecuteW(
            self.h,
            w("open").as_ptr(),
            w(&url).as_ptr(),
            nil(),
            nil(),
            SW_SHOWNORMAL,
        ) as isize
            <= 32
        {
            alert(self.h, "无法打开，请检查默认浏览器或文件关联。");
        }
    }
}
fn download(tag: String, hwnd: usize, updater: PathBuf) {
    let pid = std::process::id();
    std::thread::spawn(move || {
        let result = std::process::Command::new(updater)
            .arg(tag)
            .arg(pid.to_string())
            .arg(hwnd.to_string())
            .status();
        unsafe {
            if result.is_err() {
                alert(hwnd as _, "无法启动更新程序，请从 GitHub 下载完整安装包。");
            }
            PostMessageW(hwnd as _, DOWNLOADED, 0, 0);
        }
    });
}
#[test]
fn releases() {
    assert!(version(TAG) > version("v0.1-beta.2"));
    assert!(version("v0.14-beta.10") > version(TAG));
    assert!(version("v0.14.0") > version(TAG));
    assert!(version("v0.10") > version("v0.9.99"));
    assert!(version("v0.8-beta.1/../../").is_none());
    assert!(version("v0.7-beta.2") < version(TAG));
    let data=br#"[{"tag_name":"v0.14-beta.10","draft":false,"prerelease":true},{"tag_name":"v3.0","draft":true,"prerelease":false},{"tag_name":"v0.1-beta.2","draft":false,"prerelease":true}]"#;
    assert_eq!(newest(data).as_deref(), Some("v0.14-beta.10"));
    assert!(matches!(classify(newest(data)), Status::New(_)));
    assert!(matches!(classify(newest(b"[]")), Status::Failed));
    assert!(matches!(classify(Some(TAG.into())), Status::Current));
    assert!(!due(100, 86499) && due(100, 86500) && due(200, 100));
}
#[test]
#[ignore = "live GitHub check"]
fn live_release() {
    println!("GitHub {}", fetch().expect("read release list"));
}
