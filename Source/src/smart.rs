use super::*;
use windows_sys::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
};
pub const NAMES: [&str; 9] = [
    "抖音",
    "视频全屏",
    "网页阅读",
    "影音播放",
    "在线长视频",
    "音乐控制",
    "幻灯放映",
    "文档翻页",
    "看图浏览",
];
pub const MEDIA: usize = 3;
// Prefer an explicit site suffix over a topic mentioned in the title.
pub(crate) fn episode_page(page:&str)->bool{
    let episode=page.rsplit_once('第').is_some_and(|(_,tail)|{
        let n=tail.trim_start_matches(|c:char|c.is_ascii_digit());
        n.len()<tail.len() && (n.starts_with('集')||n.starts_with('话'))
    });
    episode && ["在线观看","在线播放","正在播放","免费播放"].iter().any(|s|page.contains(s))
}
fn browser_site(title: &str, full: bool) -> Option<usize> {
    let title = title.trim();
    let page = [
        " - google chrome",
        " - microsoft edge",
        " — mozilla firefox",
        " - brave",
    ]
    .iter()
    .find_map(|suffix| title.strip_suffix(suffix))
    .unwrap_or(title)
    .trim_end();
    let video = if full { 1 } else { 4 };

    if page.ends_with("shorts - youtube") {
        return Some(0);
    }
    for (suffix, kind) in [
        (" - 抖音", 0),
        (" - 抖音精选", 0),
        (" - 抖音直播", 0),
        (" - 百度网盘", 2),
        (" - 微信读书", 7),
        (" - spotify", 5),
        (" - douyin", 0),
        (" - tiktok", 0),
        (" - 快手", 0),
        (" - youtube music", 5),
        (" - youtube", video),
        (" - bilibili", video),
        (" - 哔哩哔哩", video),
        ("_哔哩哔哩_bilibili", video),
        ("_哔哩哔哩", video),
        (" - 腾讯视频", video),
        (" - 爱奇艺", video),
        (" · github", 2),
        (" - github", 2),
        (" - 飞书云文档", 2),
        (" - 知乎", 2),
        (" - 百度搜索", 2),
        (" - google 搜索", 2),
        (" - google search", 2),
    ] {
        if page.ends_with(suffix) {
            return Some(kind);
        }
    }
    None
}
pub fn browser_rule(exe: &str, kind: Option<usize>) -> Option<String> {
    if role(exe, "", false) != Some(2) {
        return None;
    }
    let tag = match kind? {
        0 => "短视频",
        1 => "视频全屏",
        2 => "网页阅读",
        4 => "在线长视频",
        5 => "音乐控制",
        7 => "文档翻页",
        _ => return None,
    };
    Some(format!("{exe} · {tag}"))
}
pub fn direct_fallback(idx: usize) -> [usize; 3] {
    match idx {
        8 => [15, 0, 0],
        9 => [6, 0, 0],
        10 => [7, 0, 0],
        _ => [0; 3],
    }
}
pub fn role(exe: &str, caption: &str, full: bool) -> Option<usize> {
    let t = caption.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|s| t.contains(s));
    match exe {
        "codex.exe" | "chatgpt.exe" => Some(9),
        "抖音.exe" | "douyin.exe" | "douyinpc.exe" | "tiktok.exe" | "kuaishou.exe"
        | "douyinlive.exe" | "kwai.exe" => Some(0),
        "chrome.exe" | "msedge.exe" | "firefox.exe" | "brave.exe" | "opera.exe"
        | "360chrome.exe" | "360se.exe" | "vivaldi.exe" | "arc.exe" | "qqbrowser.exe"
        | "zen.exe" | "waterfox.exe" | "librewolf.exe" | "360chromex.exe" => {
            if let Some(kind) = browser_site(&t, full) {
                Some(kind)
            } else if has(&[
                " - 百度搜索",
                " - google search",
                " - google 搜索",
                " - 搜索 - bing",
                " - 必应搜索",
                " - 搜狗搜索",
                " - 知乎",
                " - 百度百科",
            ]) {
                Some(2)
            } else if episode_page(&t) {Some(if full{1}else{4})
            } else if has(&[".pdf", " - pdf ", ".epub", "微信读书", "weread.qq.com"]) {
                Some(7)
            } else if has(&[
                "抖音",
                "douyin",
                "tiktok",
                "快手",
                "youtube shorts",
                "shorts - youtube",
                "小红书视频",
            ]) {
                Some(0)
            } else if has(&[
                "youtube music",
                "网易云音乐",
                "qq音乐",
                "酷狗音乐",
                "spotify",
                "apple music",
                "酷我音乐",
                "汽水音乐",
                "喜马拉雅",
            ]) {
                Some(5)
            } else if has(&[
                "youtube",
                "哔哩哔哩",
                "bilibili",
                "腾讯视频",
                "优酷",
                "爱奇艺",
                "芒果tv",
                "netflix",
                "西瓜视频",
                " - b站",
                "b站直播",
                "斗鱼直播",
                "虎牙直播",
                "twitch",
                "咪咕视频",
                "央视网视频",
                "disney+",
                "prime video",
                "plex web",
                "jellyfin",
                "emby theater",
            ]) {
                Some(if full { 1 } else { 4 })
            } else {
                Some(2)
            }
        }
        "potplayermini64.exe"
        | "potplayermini.exe"
        | "vlc.exe"
        | "mpv.exe"
        | "mpc-hc64.exe"
        | "mpc-hc.exe"
        | "mpc-be64.exe"
        | "wmplayer.exe"
        | "microsoft.media.player.exe"
        | "videoui.exe"
        | "mpvnet.exe"
        | "mpc-be.exe"
        | "kmplayer64.exe"
        | "kmplayer.exe"
        | "potplayer.exe"
        | "potplayer64.exe"
        | "kodi.exe"
        | "plex.exe"
        | "jellyfinmediaplayer.exe"
        | "smplayer.exe"
        | "mediaplayer.exe" => Some(if full { 1 } else { MEDIA }),
        "qqlive.exe" | "iqiyivideo.exe" | "youku.exe" | "bilibili.exe" | "iqiyi.exe"
        | "douyu.exe" | "huyaclient.exe" | "mgtv.exe" => Some(if full { 1 } else { 4 }),
        "musicbee.exe" | "dopamine.exe" | "kugou.exe" | "cloudmusic.exe" | "qqmusic.exe"
        | "spotify.exe" | "foobar2000.exe" | "kwmusic.exe" | "aimp.exe" | "applemusic.exe"
        | "music.ui.exe" => Some(5),
        "powerpnt.exe" | "wpp.exe" if full || has(&["幻灯片放映", "slide show", "演示者视图"]) => {
            Some(6)
        }
        "okular.exe"
        | "kindle.exe"
        | "sumatrapdf.exe"
        | "acrord32.exe"
        | "acrobat.exe"
        | "foxitpdfreader.exe"
        | "wpspdf.exe"
        | "foxitreader.exe"
        | "calibre-ebook-viewer.exe"
        | "ebook-viewer.exe"
        | "pdfgear.exe"
        | "pdfxedit.exe" => Some(7),
        "qimgv.exe"
        | "nomacs.exe"
        | "photos.exe"
        | "microsoft.photos.exe"
        | "i_view64.exe"
        | "xnviewmp.exe"
        | "honeyview.exe"
        | "bandiview.exe"
        | "i_view32.exe"
        | "fsviewer.exe"
        | "jpegview.exe"
        | "imageglass.exe" => Some(8),
        _ => None,
    }
}
#[derive(Default, Clone, PartialEq, Debug)]
pub struct Context {
    pub fullscreen:bool,
    pub playing:bool,
    pub site: Option<&'static str>,
    pub window: usize,
    pub exe: String,
    pub kind: Option<usize>,
}
pub unsafe fn window_title(h: HWND) -> String {
    let mut text=[0u16;2048];
    let len=GetWindowTextW(h,text.as_mut_ptr(),text.len() as i32);
    String::from_utf16_lossy(&text[..len.max(0) as usize])
}
pub unsafe fn foreground(h: HWND) -> Option<Context> {
    let fg = GetForegroundWindow();
    if fg == h || fg.is_null() {
        return None;
    }
    let mut pid = 0;
    GetWindowThreadProcessId(fg, &mut pid);
    if pid == std::process::id() {
        return None;
    }
    let mut ctx = Context {
        window: fg as usize,
        ..Default::default()
    };
    thread_local! {
        static LAST: std::cell::RefCell<Option<(usize,u32,std::time::Instant,String)>> = const { std::cell::RefCell::new(None) };
    }
    let cached = LAST.with(|v| v.borrow().as_ref().filter(|(hwnd,id,t,_)|
        (*hwnd,*id)==(fg as usize,pid) && t.elapsed().as_millis()<200
    ).map(|v|v.3.clone()));
    let exe = if let Some(name)=cached { name } else {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return Some(ctx);
        }
        let mut path = [0; 1024];
        let mut len = 1024;
        let ok = QueryFullProcessImageNameW(process, 0, path.as_mut_ptr(), &mut len);
        CloseHandle(process);
        if ok == 0 {
            return Some(ctx);
        }
        let exe = String::from_utf16_lossy(&path[..len as usize])
            .rsplit('\\')
            .next()?
            .to_lowercase();
        LAST.with(|v| *v.borrow_mut()=Some((fg as usize,pid,std::time::Instant::now(),exe.clone())));
        exe
    };
    let caption = if matches!(role(&exe, "", true), Some(2 | 6)) {
        window_title(fg)
    } else { String::new() };
    let mut rect: RECT = zeroed();
    let mut mi: MONITORINFO = zeroed();
    mi.cbSize = size_of::<MONITORINFO>() as u32;
    let full = GetWindowRect(fg, &mut rect) != 0
        && GetMonitorInfoW(MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST), &mut mi) != 0
        && rect.left <= mi.rcMonitor.left
        && rect.top <= mi.rcMonitor.top
        && rect.right >= mi.rcMonitor.right
        && rect.bottom >= mi.rcMonitor.bottom
        && (IsZoomed(fg) == 0
            || (rect.left == mi.rcMonitor.left
                && rect.top == mi.rcMonitor.top
                && rect.right == mi.rcMonitor.right
                && rect.bottom == mi.rcMonitor.bottom));
    ctx.kind = role(&exe, &caption, full).or_else(||universal::classify(fg,&exe));
    if role(&exe,"",false)==Some(2) {
        if let Some((site,k))=center::site(&caption) {
            ctx.site=Some(site);
            ctx.fullscreen=full && matches!(k,0|4);
            ctx.kind=Some(if full && k==4 {1} else {k});
        }
    }
    ctx.exe = exe;
    Some(ctx)
}
impl Config {
    pub fn add_messengers(&mut self) {
        self.messenger_ready=true;
        for (kind,name,exe) in [(13,"微信","weixin.exe"),(14,"企业微信","wxwork.exe")] {
            if self.scenes.len()>=40 || self.scenes.iter().any(|s|s.kind==Some(kind)||s.name==name||s.apps.iter().any(|a|a==exe)){continue}
            let mut keys=[[0;3];12];
            keys[6]=[0,0,26];
            keys[9]=[6,0,0];
            keys[10]=[7,0,0];
            self.scenes.push(Scene{policy:Default::default(),name:name.into(),keys,kind:Some(kind),apps:vec![exe.into()]});
        }
    }
    pub fn add_tencent(&mut self) {
        self.tencent_ready=true;
        if self.scenes.len()>=40 || self.scenes.iter().any(|s|s.name=="腾讯视频"||s.apps.iter().any(|a|a=="qqlive.exe")) {return}
        let mut keys=[[0;3];12];
        keys[..10].copy_from_slice(&[[2,0,0],[3,0,0],[4,0,4],[5,0,5],[1,22,0],[0;3],[0,0,26],[10,0,0],[0,0,0],[6,0,0]]);
        keys[10]=[7,0,0];
        self.scenes.push(Scene{policy:Default::default(),name:"腾讯视频".into(),keys,kind:None,apps:vec!["qqlive.exe".into()]});
    }
    pub fn upgrade(&mut self) {
        if self.smart_ready {
            return;
        }
        for (i, name) in NAMES.iter().enumerate() {
            if let Some(s) = self.scenes.iter_mut().find(|s| s.name == *name) {
                s.kind = Some(i);
                continue;
            }
            if i < 4 || self.scenes.len() >= 40 {
                continue;
            }
            let mut keys = [[0; 3]; 12];
            keys[5] = [8, 19, 18];
            keys[4] = match i {
                4 => [1, 9, 10],
                5 => [15, 17, 16],
                6 => [0, 0, 10],
                7 => [12, 11, 0],
                8 => [0, 23, 10],
                _ => [0; 3],
            };
            if i == 5 {
                keys[2][2] = 16;
                keys[3][2] = 17;
            }
            if matches!(i, 4 | 6 | 8) {
                keys[7][0] = 10
            }
            self.scenes.push(Scene { policy: Default::default(),
                name: name.to_string(),
                keys,
                kind: Some(i),
                apps: vec![],
            });
        }
        self.smart_ready = true;
        self.auto = true
    }
    pub fn matching(&self, ctx: &Context) -> Option<usize> {
        if let Some(site)=ctx.site {
            if ctx.playing && !ctx.fullscreen && matches!(ctx.kind,Some(0|4)) {
                let playing=center::playing_key(site);
                if let Some(i)=self.scenes.iter().position(|s|s.apps.contains(&playing)){return Some(i)}
            }
            let key=center::site_key(site,ctx.fullscreen||ctx.kind==Some(1));
            if let Some(i)=self.scenes.iter().position(|s|s.apps.contains(&key)){return Some(i)}
        }
        if let Some(scoped) = browser_rule(&ctx.exe, ctx.kind) {
            if let Some(i) = self.scenes.iter().position(|s| s.apps.contains(&scoped)) {
                return Some(i);
            }
        }
        self.scenes
            .iter()
            .position(|s| s.apps.contains(&ctx.exe))
            .or_else(|| {
                ctx.kind
                    .filter(|&k|self.allow_kind(k)).and_then(|k| self.scenes.iter().position(|s| s.kind == Some(k)))
            })
    }
    pub fn bind(&mut self, exe: &str) {
        let i = self.selected;
        let remove = self.scenes[i].apps.iter().any(|e| e == exe);
        for s in &mut self.scenes {
            s.apps.retain(|e| e != exe);
        }
        if !remove {
            self.scenes[i].apps.push(exe.to_string());
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn match_apps() {
        for (exe, name, full, kind) in [
            ("chrome.exe", "音乐 - 抖音", false, Some(0)),
            ("msedge.exe", "电影 - 哔哩哔哩", false, Some(4)),
            ("msedge.exe", "YouTube", true, Some(1)),
            ("chrome.exe", "PDF 技巧", true, Some(2)),
            ("msedge.exe", "示例.pdf - Edge", false, Some(7)),
            ("notepad.exe", "抖音", false, None),
            ("powerpnt.exe", "编辑", false, None),
            ("powerpnt.exe", "幻灯片放映", false, Some(6)),
            ("kugou.exe", "", false, Some(5)),
            ("qqlive.exe", "", false, Some(4)),
            ("potplayermini64.exe", "", false, Some(3)),
            ("potplayermini64.exe", "", true, Some(1)),
            ("photos.exe", "", false, Some(8)),
        ] {
            assert_eq!(role(exe, name, full), kind, "{exe} {name}")
        }
    }
    #[test]
    fn migrate_bind() {
        let mut c = Config::default();
        c.scenes[0].keys[4] = [12, 19, 0];
        c.upgrade();
        c.upgrade();
        assert_eq!(c.scenes.len(), 9);
        assert_eq!(c.scenes[0].keys[4], [12, 19, 0]);
        let ctx = Context {
            fullscreen:false,playing:false, site: None,
            window: 0,
            exe: "kugou.exe".into(),
            kind: Some(5),
        };
        c.scenes[5].name = "歌单".into();
        assert_eq!(c.matching(&ctx), Some(5));
        c.bind(&ctx.exe);
        assert_eq!(c.matching(&ctx), Some(0));
        c.selected = 2;
        c.bind(&ctx.exe);
        assert_eq!(c.matching(&ctx), Some(2));
        c.bind(&ctx.exe);
        assert_eq!(c.matching(&ctx), Some(5));
    }
}

// Preserve explicit F, F11 and Alt+Enter bindings.
pub fn resolve(action: usize, exe: &str) -> usize {
    if action != 25 {
        return action;
    }
    match exe {
        "potplayermini64.exe"
        | "potplayermini.exe"
        | "potplayer.exe"
        | "potplayer64.exe"
        | "mpc-hc64.exe"
        | "mpc-hc.exe"
        | "mpc-be.exe"
        | "mpc-be64.exe"
        | "wmplayer.exe" => 24,
        _ => 9,
    }
}
#[test]
fn context_variants() {
    assert_eq!(role("chrome.exe", "抖音 - 百度搜索", false), Some(2));
    assert_eq!(role("chrome.exe", "YouTube Music", true), Some(5));
    assert_eq!(role("chrome.exe", "Shorts - YouTube", true), Some(0));
    assert_eq!(role("chrome.exe", "虎牙直播", true), Some(1));
    assert_eq!(role("mpvnet.exe", "", false), Some(3));
    assert_eq!(role("ebook-viewer.exe", "", false), Some(7));
    assert_eq!(resolve(25, "potplayermini64.exe"), 24);
    assert_eq!(resolve(9, "potplayermini64.exe"), 9);
    assert_eq!(resolve(25, "vlc.exe"), 9);
}

pub fn immediate(i: usize, a: [usize; 3]) -> bool {
    matches!(i, 0..=3) && matches!(a, [2..=5 | 11 | 12 | 16 | 17 | 20 | 21, 0, 0])
}
impl Config {
    pub fn direct_upgrade(&mut self) {
        if self.direct_ready {
            return;
        }
        let legacy = self.codes == Config::default().codes
            || self.codes == [38, 40, 37, 0, 39, 93, 36, 166, 234, 175, 174, 95]
            || self.codes == [38, 40, 37, 0, 39, 93, 133, 166, 234, 175, 174, 95];
        if legacy {
            self.codes = quarbor::CODES;
        }
        for s in &mut self.scenes {
            let Some(kind) = s.kind else { continue };
            if s.keys[6] == [0; 3] {
                s.keys[6] = [0, 0, 26];
            }
            if legacy {
                for (k, a) in [2, 3, 4, 5, 0, 0, 0, 10, 8, 6, 7, 0]
                    .into_iter()
                    .enumerate()
                {
                    if s.keys[k][0] == 0 {
                        s.keys[k][0] = a
                    }
                }
                if kind == 0 && s.keys[0] == [2, 0, 0] && s.keys[1] == [3, 0, 0] {
                    s.keys[0][0] = 20;
                    s.keys[1][0] = 21;
                }
                if s.keys[8] == [6, 7, 8] {
                    s.keys[8] = [8, 0, 0];
                }
            }
            if s.keys[5] == [8, 19, 18] {
                s.keys[5][0] = if matches!(kind, 0 | 1 | 4) { 1 } else { 15 }
            }
            if matches!(kind, 0 | 1 | 3 | 4) && s.keys[4][1] == 9 {
                s.keys[4][1] = 25
            }
        }
        self.direct_ready = true;
    }
}
#[test]
fn timing() {
    assert!(immediate(0, [2, 0, 0]));
    assert!(immediate(1, [21, 0, 0]));
    assert!(!immediate(0, [2, 3, 0]));
    assert!(!immediate(1, [3, 0, 8]));
    let mut c = Config::default();
    c.upgrade();
    c.scenes[2].keys[5] = [22, 0, 0];
    c.direct_upgrade();
    assert_eq!(c.scenes[2].keys[5], [22, 0, 0]);
    assert_eq!(c.scenes[0].keys[5], [1, 19, 18]);
    assert!(c.valid());
}

#[test]
fn fixed_scene_matching() {
    let mut c = Config::default();
    c.upgrade();
    c.direct_upgrade();
    c.selected = 1;
    c.auto = false;
    let ctx = Context {
        fullscreen:false,playing:false, site: None,
        window: 1,
        exe: "douyin.exe".into(),
        kind: Some(0),
    };
    assert_eq!(c.target(&ctx), Some(1));
    c.auto = true;
    assert_eq!(c.target(&ctx), Some(0));
    assert!(c
        .scenes
        .iter()
        .all(|s| s.keys[6] == [0, 0, 26] && s.keys[11] == [0; 3]));
    assert_eq!(c.target(&Context::default()), None);
}
impl Config {
    pub fn target(&self, ctx: &Context) -> Option<usize> {
        if self.auto && self.uniform {
            if matches!(ctx.exe.as_str(),"searchhost.exe"|"searchapp.exe"|"startmenuexperiencehost.exe"){return None;}
            self.scenes.iter().position(|s|s.kind==Some(10))
        } else if self.auto {
            self.matching(ctx)
        } else {
            Some(self.selected)
        }
    }
}

impl Config {
    pub fn upgrade_author(&mut self) {
        if self.author_menu_ready {
            return;
        }
        if let Some(s) = self.scenes.iter_mut().find(|s| s.kind == Some(0)) {
            if s.keys[8] == [8, 0, 0] {
                if s.keys[5] == [1, 19, 18] {
                    s.keys[5][0] = 8;
                }
                s.keys[8][0] = 27;
                if s.keys[4][2] == 27 {
                    s.keys[4][2] = 0;
                }
            }
        }
        self.author_menu_ready = true;
    }
    pub fn upgrade_pointer(&mut self) {
        if self.pointer_ready {
            return;
        }
        for s in &mut self.scenes {
            if s.kind.is_some() && s.keys[6] == [0; 3] {
                s.keys[6] = [0, 0, 26]
            }
            if matches!(s.kind, Some(0 | 1 | 3 | 4)) {
                for (i, action, track) in [(2, 4, 16), (3, 5, 17)] {
                    let k = &mut s.keys[i];
                    if *k == [action, 0, track] {
                        *k = [action, track, action]
                    } else if *k == [action, 0, 0] {
                        k[2] = action;
                    }
                }
            }
        }
        self.pointer_ready = true;
    }
}
#[test]
fn upgrade_controls() {
    let mut c = Config::default();
    c.upgrade();
    c.direct_upgrade();
    c.scenes[0].keys[6] = [10, 0, 0];
    c.scenes[1].keys[2] = [4, 0, 16];
    let other = c.scenes[5].keys;
    c.upgrade_pointer();
    assert_eq!(c.scenes[0].keys[6], [10, 0, 0]);
    assert_eq!(c.scenes[1].keys[2], [4, 16, 4]);
    assert_eq!(c.scenes[5].keys, other);
    assert_eq!(c.scenes[0].keys[0], [20, 0, 0]);
    assert!(c.valid());
}

impl Config {
    const CHAT_MEDIA: [[usize; 3]; 2] = [[6, 0, 16], [7, 0, 17]];

    pub fn upgrade_chat_play(&mut self) {
        if self.chat_play_ready {
            return;
        }
        if let Some(chat) = self.scenes.iter_mut().find(|s| s.kind == Some(9)) {
            if chat.keys[8] == [8, 0, 0] {
                chat.keys[8] = [15, 0, 0];
            }
        }
        self.chat_play_ready = true;
    }
    pub fn upgrade_chat_media(&mut self) {
        if self.chat_media_ready {
            return;
        }
        if let Some(chat) = self.scenes.iter_mut().find(|s| s.kind == Some(9)) {
            for (offset, mapping) in Self::CHAT_MEDIA.into_iter().enumerate() {
                let key = &mut chat.keys[9 + offset];
                if *key == [20 + offset, 0, 0] {
                    *key = mapping;
                }
            }
        }
        self.chat_media_ready = true;
    }

    pub fn add_chat(&mut self) {
        if !self.chat_ready
            && self.scenes.len() < 40
            && !self
                .scenes
                .iter()
                .any(|s| s.kind == Some(9) || s.name == "Codex 对话")
        {
            let mut keys = [[0; 3]; 12];
            keys[6] = [0, 0, 26];
            keys[8] = [15, 0, 0];
            keys[9..=10].copy_from_slice(&Self::CHAT_MEDIA);
            self.scenes.push(Scene { policy: Default::default(),
                name: "Codex 对话".into(),
                kind: Some(9),
                apps: vec![],
                keys,
            });
        }
        self.chat_ready = true;
    }
}
#[test]
fn chat_play() {
    let mut c = Config::default();
    c.upgrade();
    c.direct_upgrade();
    c.add_chat();
    let other = c.scenes[0].keys;
    assert_eq!(c.scenes[9].keys[8], [15, 0, 0]);
    c.scenes[9].keys[8] = [8, 0, 0];
    c.upgrade_chat_play();
    assert_eq!(c.scenes[9].keys[8], [15, 0, 0]);
    assert_eq!(super::model::VK[15], 179);
    c.scenes[9].keys[8] = [8, 0, 0];
    c.upgrade_chat_play();
    assert_eq!(c.scenes[9].keys[8], [8, 0, 0]);
    assert_eq!(other, c.scenes[0].keys);
}
#[test]
fn music_to_codex_roundtrip() {
    let mut c = Config::default();
    c.upgrade();
    c.direct_upgrade();
    c.add_chat();
    for auto in [true, false] {
        c.auto = auto;
        c.selected = 2;
        for (exe, index) in [("codex.exe", 9), ("cloudmusic.exe", 5), ("codex.exe", 9)] {
            let ctx = Context { fullscreen:false,playing:false,site:None, window: index, exe: exe.into(), kind: role(exe, "", false) };
            c.selected = c.target(&ctx).unwrap();
            assert_eq!(c.selected, if auto { index } else { 2 });
        }
    }
}

#[test]
fn chat_media() {
    let mut c = Config::default();
    c.upgrade();
    c.direct_upgrade();
    let original = c.scenes.clone();
    c.add_chat();
    c.add_chat();
    assert_eq!(c.scenes.len(), 10);
    assert_eq!(&c.scenes[..9], &original);
    for exe in ["chatgpt.exe", "codex.exe"] {
        let ctx = Context {
            fullscreen:false,playing:false, site: None,
            window: 1,
            exe: exe.into(),
            kind: role(exe, "", false),
        };
        assert_eq!(c.target(&ctx), Some(9));
    }
    for i in [9, 10] {
        let a = c.scenes[9].keys[i];
        let mut g = Gesture::default();
        assert_eq!(a, [i - 3, 0, i + 7]);
        assert_eq!(g.input(0, Some(true), a, true), None);
        assert_eq!(g.input(200, Some(false), a, true), Some(a[0]));
        assert_eq!(g.input(300, Some(true), a, true), None);
        assert_eq!(g.input(300 + hold_ms(), None, a, true), Some(a[2]));
        assert_eq!(g.input(2500, None, a, true), None);
        assert_eq!(g.input(2600, Some(false), a, true), None);

        // Explicit custom scroll bindings still repeat as before.
        let a = [i + 11, 0, 0];
        let mut g = Gesture::default();
        assert_eq!(g.input(0, Some(true), a, true), Some(i + 11));
        assert_eq!(g.input(420, None, a, true), Some(i + 11));
        assert_eq!(g.input(425, None, a, true), None);
        assert_eq!(g.input(550, None, a, true), Some(i + 11));
        assert_eq!(g.input(560, Some(false), a, true), None);
        assert_eq!(g.input(900, None, a, true), None);
    }
}

#[test]
fn chat_media_migration_preserves_custom_keys() {
    let mut c = Config::default();
    c.upgrade();
    c.add_chat();
    c.scenes[9].keys[9] = [20, 0, 0];
    c.scenes[9].keys[10] = [21, 0, 8];
    let old = c.scenes.clone();
    c.upgrade_chat_media();
    assert_eq!(&c.scenes[..9], &old[..9]);
    assert_eq!(c.scenes[9].keys[9], [6, 0, 16]);
    assert_eq!(c.scenes[9].keys[10], [21, 0, 8]);
    c.scenes[9].keys[9] = [20, 0, 0];
    c.upgrade_chat_media();
    assert_eq!(c.scenes, old);
}

#[test]
fn author_once() {
    let mut c = Config::default();
    c.upgrade();
    c.direct_upgrade();
    c.scenes[0].kind = Some(0);
    c.scenes[0].keys[4] = [1, 25, 27];
    c.scenes[0].keys[8] = [8, 0, 0];
    c.upgrade_author();
    assert_eq!(c.scenes[0].keys[4], [1, 25, 0]);
    assert_eq!(c.scenes[0].keys[8], [27, 0, 0]);
    c.scenes[0].keys[8] = [8, 0, 0];
    c.upgrade_author();
    assert_eq!(c.scenes[0].keys[8], [8, 0, 0]);
    c.author_menu_ready = false;
    c.scenes[0].keys[8] = [6, 7, 8];
    c.upgrade_author();
    assert_eq!(c.scenes[0].keys[8], [6, 7, 8]);
}

#[test]
fn explicit_site_suffix() {
    for (s, full, k) in [
        ("《示例》第173集免费在线观看-国产动漫-动漫巴士 - Google Chrome",false,4),
        ("示例 第12集在线播放 - 示例站 - Microsoft Edge",true,1),
        ("第12集在线观看 - 百度搜索 - Google Chrome",false,2),
        ("动漫巴士首页 - Google Chrome",false,2),
        ("抖音运营教程 - 哔哩哔哩", false, 4),
        ("抖音新闻_哔哩哔哩_bilibili - Google Chrome", true, 1),
        ("抖音 - YouTube - Microsoft Edge", false, 4),
        ("抖音播放问题 · Issue #1 · GitHub", false, 2),
        ("哔哩哔哩 - 抖音 - Google Chrome", false, 0),
        ("Shorts - YouTube", false, 0),
        ("抖音-记录美好生活 - Google Chrome", false, 0),
        ("抖音 - Google 搜索", false, 2),
        ("抖音 - YouTube Music", false, 5),
        ("YouTube - 飞书云文档", true, 2),
        ("抖音 - YouTube - 抖音", false, 0),
        ("普通标签页", true, 2),
    ] {
        assert_eq!(role("chrome.exe", s, full), Some(k), "{s}");
    }
}

#[test]
fn scoped_rules_and_fallback() {
    let mut c = Config::default();
    c.upgrade();
    c.direct_upgrade();
    c.upgrade_pointer();
    c.upgrade_author();
    c.add_chat();
    c.auto = true;
    assert_eq!(c.scenes[0].keys[5], [8, 19, 18]);
    assert_eq!(c.scenes[0].keys[8], [27, 0, 0]);
    c.selected = 2;
    c.bind("chrome.exe");
    let mut ctx = Context {
        fullscreen:false,playing:false, site: None,
        window: 1,
        exe: "chrome.exe".into(),
        kind: Some(4),
    };
    c.selected = 4;
    c.bind(&browser_rule(&ctx.exe, ctx.kind).unwrap());
    assert_eq!(c.target(&ctx), Some(4));
    ctx.kind = Some(0);
    assert_eq!(c.target(&ctx), Some(2));
    c.auto = false;
    assert_eq!(c.target(&ctx), Some(4));
    assert!(browser_rule("notepad.exe", Some(0)).is_none());
    assert_eq!(
        [8, 9, 10].map(direct_fallback),
        [[15, 0, 0], [6, 0, 0], [7, 0, 0]]
    );
    assert_eq!(direct_fallback(4), [0, 0, 0]);
}

impl Config {
    pub fn upgrade_navigation(&mut self) {
        if self.chat_nav {
            return;
        }
        if let Some(chat) = self.scenes.iter_mut().find(|s| s.kind == Some(9)) {
            for i in 0..4 {
                if chat.keys[i] == [0; 3] {
                    chat.keys[i] = [30 + i, 0, 0];
                }
            }
        }
        self.chat_nav = true;
    }
}
#[test]
fn chat_controls() {
    let mut c = Config::default();
    c.upgrade();
    c.add_chat();
    let prev = c.scenes.clone();
    c.scenes[9].keys[2] = [10, 0, 0];
    c.upgrade_navigation();
    assert_eq!(&c.scenes[..9], &prev[..9]);
    assert_eq!(c.scenes[9].keys[2], [10, 0, 0]);
    assert_eq!(c.scenes[9].keys[1], [31, 0, 0]);
    assert_eq!(chat_keys(30), [VK_CONTROL, VK_PRIOR]);
    assert_eq!(chat_keys(31), [VK_CONTROL, VK_NEXT]);
}

impl Config {
    // Only migrate complete legacy bindings once. A custom gesture protects the whole key.
    pub fn distinct_defaults(&mut self) {
        if self.distinct_keys {return;}
        for s in &mut self.scenes {
            let Some(k @ 0..=8) = s.kind else { continue };
            if s.keys[11]!=[0;3] || self.global[11]!=[0;3] {continue;}
            let mut replace=|index:usize,old,new| {
                if self.global[index]==[0;3] && s.keys[index]==old {s.keys[index]=new;}
            };
            // Shift+F10 opens the focused control's context menu.
            if k!=0 {replace(8,[8,0,0],[0x1479,0,0]);}
            match k {
                0 => replace(5,[8,19,18],[0,19,18]),
                1|4 => {replace(5,[1,19,18],[23,19,18]);replace(4,[1,25,10],[1,25,0]);}
                2 => replace(4,[12,11,23],[22,0,23]),
                3 => replace(5,[15,19,18],[0x114f,19,18]),
                5 => {replace(5,[15,19,18],[0x1146,19,18]);replace(4,[15,17,16],[15,0,0]);}
                6 => replace(4,[0,0,10],[22,0,0]),
                7 => replace(4,[12,11,0],[0x1146,0,0]),
                8 => replace(4,[0,23,10],[22,23,0]),
                _=>{}
            }
        }
        self.distinct_keys=true;
    }
}
#[test]
fn migrate_scene_duplicates(){
    let mut c=Config::default();c.upgrade();c.direct_upgrade();c.upgrade_author();
    c.scenes[1].keys[5]=[1,16,18];
    let original=c.scenes[1].keys[5];
    c.distinct_defaults();
    assert_eq!(c.scenes[0].keys[5],[0,19,18]);
    assert_eq!(c.scenes[1].keys[5],original);
    c.scenes[0].keys[5]=[8,19,18];
    c.distinct_defaults();
    assert_eq!(c.scenes[0].keys[5],[8,19,18]);
}

#[test]
fn messenger_scenes_are_independent(){
 let mut c=Config::default();
 c.auto=true;
 c.add_messengers();
 let n=c.scenes.len();
 c.add_messengers();
 assert!(c.valid() && c.scenes.len()==n);
 for (exe,kind) in [("weixin.exe",13),("wxwork.exe",14)]{
    let i=c.target(&Context{exe:exe.into(),..Default::default()}).unwrap();
    assert_eq!(c.scenes[i].kind,Some(kind));
    assert!(!c.can_delete(i));
 }
}
