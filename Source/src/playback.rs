// Only query media metadata for a foreground site with an explicit playing rule.
// Keep no titles in the cache, files or logs.
use super::*;
use std::sync::Mutex;
use std::time::Duration;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
pub const CHANGED: u32 = WM_APP + 117;
#[derive(Default)]
struct Cache {
    busy: bool,
    result: Option<(u64, Instant, bool)>,
}
static CACHE: Mutex<Cache> = Mutex::new(Cache {
    busy: false,
    result: None,
});

fn same_browser(exe: &str, source: &str) -> bool {
    let id = source.to_lowercase();
    let id = id.rsplit('\\').next().unwrap_or("");
    let stem = exe.strip_suffix(".exe").unwrap_or(exe);
    id == exe
        || id == stem
        || matches!(
            (exe, id),
            ("msedge.exe", "microsoft.msedge")
                | ("chrome.exe", "google.chrome")
                | ("firefox.exe", "mozilla.firefox")
        )
}
fn same_title(caption: &str, media: &str) -> bool {
    let t = media.trim().to_lowercase();
    if t.chars().count() < 3 {
        return false;
    }
    let title = caption.trim().to_lowercase();
    let Some(tail) = title.strip_prefix(&t) else {
        return false;
    };
    tail.is_empty()
        || [" - ", " | ", "_", " · ", " — ", " – "]
            .iter()
            .any(|s| tail.starts_with(s))
}
fn playing(exe: &str, caption: &str) -> windows::core::Result<bool> {
    let manager = Manager::RequestAsync()?.get()?;
    let s = manager.GetCurrentSession()?;
    if !same_browser(exe, &s.SourceAppUserModelId()?.to_string())
        || s.GetPlaybackInfo()?.PlaybackStatus()? != Status::Playing
    {
        return Ok(false);
    }
    let props = s.TryGetMediaPropertiesAsync()?.get()?;
    Ok(same_title(caption, &props.Title()?.to_string()))
}
pub unsafe fn active(h: HWND, ctx: &smart::Context) -> bool {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut title = [0u16; 512];
    let n = GetWindowTextW(ctx.window as HWND, title.as_mut_ptr(), 512);
    if n <= 0 {
        return false;
    }
    let caption = String::from_utf16_lossy(&title[..n as usize]);
    let mut hasher = DefaultHasher::new();
    (ctx.window, &ctx.exe, &caption).hash(&mut hasher);
    let key = hasher.finish();
    let mut guard = CACHE.lock().unwrap();
    let cached = guard
        .result
        .filter(|(k, t, _)| *k == key && t.elapsed() < Duration::from_secs(4));
    let value = cached.is_some_and(|(_, _, v)| v);
    if !guard.busy && !cached.is_some_and(|(_, t, _)| t.elapsed() < Duration::from_millis(850)) {
        guard.busy = true;
        let exe = ctx.exe.clone();
        let window = h as usize;
        if std::thread::Builder::new()
            .spawn(move || {
                let new = playing(&exe, &caption).unwrap_or(false);
                let mut cache = CACHE.lock().unwrap();
                cache.busy = false;
                cache.result = Some((key, Instant::now(), new));
                drop(cache);
                if new != value {
                    PostMessageW(window as HWND, CHANGED, 0, 0);
                }
            })
            .is_err()
        {
            guard.busy = false;
        }
    }
    value
}
#[test]
fn title_and_source_must_match() {
    assert!(same_browser("chrome.exe", "Chrome"));
    assert!(!same_browser("chrome.exe", "Spotify.exe"));
    assert!(!same_browser("chrome.exe", "ChromeHelper.exe"));
    assert!(same_title(
        "测试视频_哔哩哔哩_bilibili - Google Chrome",
        "测试视频"
    ));
    assert!(!same_title("测试视频续集 - YouTube", "测试视频"));
    assert!(!same_title("测试视频 - YouTube", "后台音乐"));
    assert!(!same_title("X - YouTube", "X"));
}
