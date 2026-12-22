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
pub const RECHECK: usize = 117;
pub fn apply_state(ctx: &mut smart::Context, state: State) {
    if state.theater && ctx.site == Some("哔哩哔哩") {
        ctx.fullscreen = true;
        ctx.kind = Some(1);
    }
    ctx.playing = state.playing && !ctx.fullscreen;
}
#[derive(Default)]
struct Cache {
    busy: bool,
    result: Option<(u64, Instant, State)>,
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
fn playing(exe: &str, caption: &str) -> windows::core::Result<Option<bool>> {
    let manager = Manager::RequestAsync()?.get()?;
    let sessions = manager.GetSessions()?;
    let mut found = false;
    for i in 0..sessions.Size()?.min(20) {
        let Ok(session) = sessions.GetAt(i) else {
            continue;
        };
        let Ok(source) = session.SourceAppUserModelId() else {
            continue;
        };
        if !same_browser(exe, &source.to_string()) {
            continue;
        }
        let Ok(props) = session.TryGetMediaPropertiesAsync().and_then(|op| op.get()) else {
            continue;
        };
        let Ok(title) = props.Title() else { continue };
        if !same_title(caption, &title.to_string()) {
            continue;
        }
        let Ok(info) = session.GetPlaybackInfo() else {
            continue;
        };
        let Ok(status) = info.PlaybackStatus() else {
            continue;
        };
        if status == Status::Playing {
            return Ok(Some(true));
        }
        found = true;
    }
    Ok(found.then_some(false))
}
pub unsafe fn active(h: HWND, ctx: &smart::Context, geometry: bool, check_play: bool) -> State {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let caption = smart::window_title(ctx.window as HWND);
    if caption.is_empty() {
        return State::default();
    }
    let mut hasher = DefaultHasher::new();
    (ctx.window, &ctx.exe, &caption, geometry, check_play).hash(&mut hasher);
    let key = hasher.finish();
    // Recheck only when this site needs a state-specific rule. No work on other sites.
    if !h.is_null() {
        SetTimer(h, RECHECK, if check_play { 750 } else { 1300 }, None);
    }
    let mut guard = CACHE.lock().unwrap();
    let cached = guard
        .result
        .filter(|(k, t, _)| *k == key && t.elapsed() < Duration::from_secs(4));
    let value = cached.map(|(_, _, v)| v).unwrap_or_default();
    if !guard.busy
        && !cached.is_some_and(|(_, t, _)| {
            t.elapsed() < Duration::from_millis(if check_play { 580 } else { 1050 })
        })
    {
        guard.busy = true;
        let exe = ctx.exe.clone();
        let window = h as usize;
        let target = ctx.window;
        if std::thread::Builder::new()
            .spawn(move || {
                let mut new = inspect(target, &exe, &caption, geometry, check_play);
                // A transient missing media session or player during a layout change
                // must not drop the current mode. Recheck on the worker only.
                if (value.playing && !new.playing && !new.theater)
                    || (value.theater && !new.theater)
                {
                    std::thread::sleep(Duration::from_millis(115));
                    new = inspect(target, &exe, &caption, geometry, check_play);
                }
                let current = GetForegroundWindow() as usize == target
                    && smart::window_title(target as HWND) == caption;
                let mut cache = CACHE.lock().unwrap();
                cache.busy = false;
                if !current {
                    return;
                }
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
#[cfg(test)]
#[test]
#[ignore = "Read-only check of the active browser and Windows media state"]
fn site_live_probe() {
    let mut ctx = unsafe { smart::foreground(nil()) }.unwrap();
    assert_eq!(smart::role(&ctx.exe, "", false), Some(2));
    assert!(!unsafe { smart::window_title(ctx.window as HWND) }.contains('\0'));
    let site = ctx.site.expect("Open Douyin or Bilibili in the foreground");
    assert!(matches!(site, "抖音" | "哔哩哔哩"));
    let state = inspect(
        ctx.window,
        &ctx.exe,
        &unsafe { smart::window_title(ctx.window as HWND) },
        site == "哔哩哔哩",
        true,
    );
    apply_state(&mut ctx, state);
    let mut c = Config::default();
    c.upgrade();
    c.direct_upgrade();
    c.auto = true;
    println!(
        "site {:?} kind {:?} media {} base {:?}",
        ctx.site,
        ctx.kind,
        ctx.playing,
        c.target(&ctx)
    );
    for site in ["抖音", "哔哩哔哩"] {
        c.scenes[2].apps.push(center::site_key(site, false));
        c.scenes[3].apps.push(center::playing_key(site));
        c.scenes[1].apps.push(center::site_key(site, true));
    }
    let target = c.target(&ctx);
    println!("rules {:?}", target);
    let expected = if ctx.fullscreen {
        1
    } else if ctx.playing {
        3
    } else {
        2
    };
    assert_eq!(target, Some(expected));
    if let Ok(n) = std::env::var("MI_EXPECT_SCENE") {
        assert_eq!(expected.to_string(), n);
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct State {
    pub playing: bool,
    pub theater: bool,
}

fn audible(title: &str, pane: &str) -> bool {
    let base = title
        .strip_suffix(" - Google Chrome")
        .or_else(|| title.strip_suffix(" - Microsoft Edge"))
        .unwrap_or(title);
    !base.is_empty()
        && pane.strip_prefix(base).is_some_and(|tail| {
            [
                " - 正在播放音频",
                " - Audio playing",
                " - Playing audio",
                " - 正在播放声音",
            ]
            .iter()
            .any(|tag| tail.starts_with(tag))
        })
}
fn covers_page((x, y, w, h): (i32, i32, i32, i32), (a, b, c, d): (i32, i32, i32, i32)) -> bool {
    w >= 240
        && h >= 150
        && (x - a).abs() <= 5
        && (y - b).abs() <= 5
        && (w - c).abs() <= 8
        && (h - d).abs() <= 8
}
unsafe fn browser_state(
    hwnd: usize,
    caption: &str,
    geometry: bool,
    check_play: bool,
) -> windows::core::Result<State> {
    use windows::{
        core::VARIANT,
        Win32::{
            System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER},
            UI::Accessibility::*,
        },
    };
    let ui: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
    let root = ui.ElementFromHandle(windows::Win32::Foundation::HWND(hwnd as _))?;
    let mut result = State::default();
    if check_play {
        let children = root.FindAll(TreeScope_Children, &ui.CreateTrueCondition()?)?;
        for i in 0..children.Length()?.min(12) {
            if let Ok(name) = children.GetElement(i)?.CurrentName() {
                let name = name.to_string();
                if audible(caption, &name) {
                    result.playing = true;
                    break;
                }
            }
        }
    }
    if geometry {
        let doc = ui.CreatePropertyCondition(
            UIA_ControlTypePropertyId,
            &VARIANT::from(UIA_DocumentControlTypeId.0),
        )?;
        let player =
            ui.CreatePropertyCondition(UIA_NamePropertyId, &VARIANT::from("哔哩哔哩播放器"))?;
        let rect = |e: &IUIAutomationElement| -> windows::core::Result<_> {
            let r = e.CurrentBoundingRectangle()?;
            Ok((r.left, r.top, r.right - r.left, r.bottom - r.top))
        };
        if let Ok(doc) = root.FindFirst(TreeScope_Descendants, &doc) {
            if let Ok(p) = doc.FindFirst(TreeScope_Descendants, &player) {
                let a = rect(&doc)?;
                let b = rect(&p)?;
                result.theater = covers_page(a, b);
            }
        }
    }
    Ok(result)
}
fn inspect(hwnd: usize, exe: &str, caption: &str, geometry: bool, check_play: bool) -> State {
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
    unsafe {
        let init = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let mut result = browser_state(hwnd, caption, geometry, check_play).unwrap_or_default();
        if check_play && !result.theater {
            if let Ok(Some(status)) = playing(exe, caption) {
                result.playing = status;
            }
        } else {
            result.playing = false;
        }
        if init {
            CoUninitialize();
        }
        result
    }
}

#[test]
fn browser_regression() {
    let page = (418, 87, 2032, 1018);
    assert!(covers_page(page, page));
    assert!(!covers_page(page, (584, 259, 1245, 756)));
    let title = "抖音-记录美好生活 - Google Chrome";
    assert!(audible(
        title,
        "抖音-记录美好生活 - 正在播放音频 - 内存用量高 - 1.1 GB - Google Chrome"
    ));
    assert!(!audible(title, "其他页面 - 正在播放音频 - Google Chrome"));
    for (name, site, kind) in [
        (title, "抖音", 0),
        ("测试视频_哔哩哔哩_bilibili - Google Chrome", "哔哩哔哩", 4),
    ] {
        assert_eq!(center::site(name), Some((site, kind)));
        let mut c = Config::default();
        c.upgrade();
        c.direct_upgrade();
        c.auto = true;
        c.scenes[2].apps.push(center::site_key(site, false));
        c.scenes[3].apps.push(center::playing_key(site));
        c.scenes[1].apps.push(center::site_key(site, true));
        for (playing, full, want) in [
            (false, false, 2),
            (true, false, 3),
            (true, true, 1),
            (false, true, 1),
            (false, false, 2),
        ] {
            let mut ctx = smart::Context {
                exe: "chrome.exe".into(),
                kind: Some(kind),
                site: Some(site),
                fullscreen: full && kind == 0,
                ..Default::default()
            };
            apply_state(
                &mut ctx,
                State {
                    playing,
                    theater: full && kind == 4,
                },
            );
            assert_eq!(c.target(&ctx), Some(want));
            c.auto = false;
            assert_eq!(c.target(&ctx), Some(c.selected));
            c.auto = true;
        }
    }
}
