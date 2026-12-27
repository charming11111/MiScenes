use super::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

const SITES: &[(&str, usize, &[&str])] = &[
    ("抖音", 0, &["抖音", "抖音精选", "抖音直播", "douyin"]),
    (
        "哔哩哔哩",
        4,
        &["哔哩哔哩_bilibili", "哔哩哔哩", "bilibili"],
    ),
    ("YouTube Music", 5, &["youtube music"]),
    ("YouTube", 4, &["youtube"]),
    ("优酷", 4, &["优酷", "优酷视频", "youku"]),
    ("西瓜视频", 4, &["西瓜视频", "ixigua"]),
    ("腾讯视频", 4, &["腾讯视频"]),
    ("爱奇艺", 4, &["爱奇艺"]),
    ("网易云音乐", 5, &["网易云音乐"]),
    ("QQ 音乐", 5, &["qq音乐", "qq 音乐"]),
    ("Spotify", 5, &["spotify"]),
    ("微信读书", 7, &["微信读书"]),
    ("豆包", 2, &["豆包", "doubao"]),
    ("ChatGPT", 2, &["chatgpt"]),
    ("GitHub", 2, &["github"]),
];
const PROGRAMS: &[(&str, &str, usize)] = &[
    ("微信", "weixin.exe", 2),
    ("微信经典版", "wechat.exe", 2),
    ("豆包", "doubao.exe", 2),
    ("Codex", "codex.exe", 9),
    ("ChatGPT", "chatgpt.exe", 9),
    ("抖音", "douyin.exe", 0),
    ("抖音中文版", "抖音.exe", 0),
    ("哔哩哔哩", "bilibili.exe", 4),
    ("网易云音乐", "cloudmusic.exe", 5),
    ("QQ 音乐", "qqmusic.exe", 5),
    ("Spotify", "spotify.exe", 5),
    ("PotPlayer", "potplayermini64.exe", 3),
    ("VLC", "vlc.exe", 3),
    ("Kodi", "kodi.exe", 3),
    ("PowerPoint", "powerpnt.exe", 6),
];
pub fn site(title: &str) -> Option<(&'static str, usize)> {
    let lower = title.trim().to_lowercase();
    let page = [
        " - google chrome",
        " - microsoft edge",
        " — mozilla firefox",
        " - brave",
        " - opera",
        " - vivaldi",
        " - arc",
        " - 360极速浏览器",
        " - qq浏览器",
    ]
    .iter()
    .find_map(|s| lower.strip_suffix(s))
    .unwrap_or(&lower)
    .trim_end();
    if matches!(
        page,
        "抖音-记录美好生活"
            | "抖音 - 记录美好生活"
            | "抖音，记录美好生活"
            | "抖音精选-看见更大的世界"
    ) {
        return Some(("抖音", 0));
    }
    if page.ends_with("-动漫巴士") && crate::smart::episode_page(page){return Some(("动漫巴士",4));}
    for &(name, k, aliases) in SITES {
        for &alias in aliases {
            if let Some(prefix) = page.strip_suffix(alias) {
                if prefix.is_empty()
                    || [" - ", " · ", " | ", "_", " – ", " — "]
                        .iter()
                        .any(|s| prefix.ends_with(s))
                {
                    return Some((
                        name,
                        if name == "YouTube" && prefix.ends_with("shorts - ") {
                            0
                        } else {
                            k
                        },
                    ));
                }
            }
        }
    }
    None
}
pub fn playing_key(name: &str) -> String {
    format!("网站 · {name} · 播放中")
}
pub fn site_key(name: &str, full: bool) -> String {
    format!("网站 · {name}{}", if full { " · 全屏" } else { "" })
}
pub const NAV: usize = 0x3002;
pub const APP: usize = 0x3003;
pub const DEFAULT: [usize; 9] = [NAV, 26, flows::HOME, 19, 15, 18, 7, 8, 6];
const OPTIONS: &[usize] = &[
    NAV,
    26,
    flows::HOME,
    19,
    18,
    15,
    16,
    17,
    7,
    8,
    6,
    10,
    11,
    12,
    13,
    14,
    23,
    24,
];
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Tile {
    pub id: usize,
    pub name: String,
    pub path: String,
}
fn caption(c: &Config, id: usize) -> String {
    match id {
        NAV => "元素导航".into(),
        flows::HOME => "任务视图".into(),
        26 => "鼠标模式".into(),
        15 => "播放 / 暂停".into(),
        18 => "下一场景".into(),
        19 => "上一场景".into(),
        6 => "音量 ＋".into(),
        7 => "音量 −".into(),
        _ => c.label(id),
    }
}
fn tile(c: &Config, id: usize) -> Tile {
    Tile {
        id,
        name: caption(c, id),
        path: String::new(),
    }
}
const GRID:usize=0x3200;
fn page_tiles()->Vec<Tile>{
    let groups=[
        (60,["智能模式","全局模式","关闭 · 固定","显示桌面","鼠标模式","上一窗口","系统搜索","文件管理器","打开 MiScenes"]),
        (80,["启动项 1","启动项 2","启动项 3","启动项 4","启动项 5","启动项 6","启动项 7","启动项 8","启动项 9"]),
        (100,["随应用 1","随应用 2","随应用 3","随应用 4","随应用 5","随应用 6","随应用 7","随应用 8","随应用 9"]),
        (90,["音量 −","静音","音量 ＋","上一首","播放 / 暂停","下一首","快退","切换全屏","快进"]),
        (50,["快速设置","音频输出","通知中心","截图","剪贴板","投屏","任务管理器","系统设置","显示模式"]),
    ];
    groups.into_iter().flat_map(|(base,names)|names.into_iter().enumerate().map(move |(i,n)|Tile{id:GRID+base+i,name:n.into(),path:String::new()})).collect()
}
fn all_defaults(c:&Config)->Vec<Tile>{
    DEFAULT.map(|id|tile(c,id)).into_iter().chain(page_tiles().into_iter().take(36)).collect()
}
pub fn pages(c:&Config,p:&settings::Prefs)->Vec<Tile>{
    let mut out=layout(c,p);
    for (i,default) in page_tiles().into_iter().take(36).enumerate(){
        out.push(p.panel.get(i+9).filter(|t|supported(c,t)).cloned().unwrap_or(default));
    }
    out
}
fn supported(c: &Config, t: &Tile) -> bool {
    if (GRID..GRID+109).contains(&t.id){return page_tiles().contains(t)}
    if t.id == APP {
        return !t.name.trim().is_empty()
            && t.name.chars().count() <= 32
            && !t.name.chars().any(char::is_control)
            && t.path.len() <= 4096
            && !t.path.chars().any(char::is_control)
            && (std::path::Path::new(&t.path).is_absolute()
                && t.path.to_ascii_lowercase().ends_with(".exe"));
    }
    (OPTIONS.contains(&t.id) || c.flows.contains_key(&t.id)) && *t == tile(c, t.id)
}
pub fn layout(c: &Config, p: &settings::Prefs) -> Vec<Tile> {
    DEFAULT
        .iter()
        .enumerate()
        .map(|(i, &id)| {
            if let Some(t) = p.panel.get(i) {
                if supported(c, t) {
                    return t.clone();
                }
            } else if i >= 6 {
                let legacy = p.tiles[i - 6];
                if c.flows
                    .get(&legacy)
                    .is_some_and(|f| f.name == p.tile_names[i - 6])
                {
                    return tile(c, legacy);
                }
            }
            tile(c, id)
        })
        .collect()
}
fn catalog() -> Vec<(String, String, usize)> {
    let mut rows = PROGRAMS
        .iter()
        .map(|&(name, exe, k)| (exe.to_owned(), name.to_owned(), k))
        .collect::<Vec<_>>();
    for &(name, k, _) in SITES {
        rows.push((site_key(name, false), name.into(), k));
        if matches!(k, 0 | 4) {
            rows.push((playing_key(name), format!("{name} · 播放中"), k));
            rows.push((
                site_key(name, true),
                format!("{name} · 全屏"),
                if k == 0 { 0 } else { 1 },
            ))
        }
    }
    rows
}
fn valid_exe(s: &str) -> bool {
    s.len() > 4
        && s.len() <= 240
        && s.ends_with(".exe")
        && s == s.to_lowercase()
        && !s
            .chars()
            .any(|ch| ch.is_control() || "\\/:*?\"<>|".contains(ch))
}
#[derive(Deserialize)]
struct Change {
    key: String,
    scene: i32,
}
const CHAT: &str = "聊天阅读";
fn chat_template() -> Scene {
    let mut keys = [[0; 3]; 12];
    keys[0] = [20, 0, 20];
    keys[1] = [21, 0, 21];
    keys[6] = [0, 0, 26];
    keys[8] = [15, 0, 0];
    keys[9] = [6, 0, 16];
    keys[10] = [7, 0, 17];
    Scene { policy: Default::default(),
        name: CHAT.into(),
        kind: None,
        apps: vec![],
        keys,
    }
}
fn offer_template(c: &Config) -> bool {
    c.scenes.len() < 43 && !c.scenes.iter().any(|s| s.name == CHAT)
}
fn apply(c: &Config, changes: Vec<Change>) -> Result<Config, &'static str> {
    let mut next = c.clone();
    if offer_template(c) && changes.iter().any(|r| r.scene == c.scenes.len() as i32) {
        next.scenes.push(chat_template());
    }
    let rows = catalog();
    for Change { key, scene } in changes {
        if !(valid_exe(&key) || rows.iter().any(|r| r.0 == key))
            || scene < -1
            || scene >= next.scenes.len() as i32
        {
            return Err("关联内容无效");
        }
        for s in &mut next.scenes {
            s.apps.retain(|a| a != &key)
        }
        if scene >= 0 {
            next.scenes[scene as usize].apps.push(key)
        }
    }
    if !next.valid() {
        return Err("配置校验失败");
    }
    Ok(next)
}
impl App {
    pub(super) unsafe fn open_center(&mut self, panel: bool) {
        if flows::editing() || self.author_busy || self.test || self.learn.is_some() {
            return;
        }
        let info = editor_data(&self.c, &self.prefs);
        self.begin_center(panel, info.to_string());
    }
}
fn editor_data(source: &Config, prefs: &settings::Prefs) -> serde_json::Value {
    let mut expanded = source.clone();
    if offer_template(source) {
        let mut s = chat_template();
        s.name = format!("{CHAT}（新建）");
        expanded.scenes.push(s);
    }
    let c = &expanded;
    let mut rows = catalog();
    for s in &c.scenes {
        for key in &s.apps {
            if valid_exe(key) && !rows.iter().any(|r| r.0 == *key) {
                rows.push((key.clone(), key.clone(), 2))
            }
        }
    }
    let apps=rows.iter().map(|(key,name,k)|json!({"key":key,"name":name,
          "scene":c.scenes.iter().position(|s|s.apps.contains(key)).map_or(-1,|n|n as i32),
          "suggest":if matches!(key.as_str(),"weixin.exe"|"wechat.exe"|"doubao.exe"|"网站 · 豆包"|"网站 · ChatGPT") && (offer_template(source)||source.scenes.iter().any(|s|s.name==CHAT)) {
              source.scenes.iter().position(|s|s.name==CHAT).unwrap_or(source.scenes.len()) as i32
          } else {c.scenes.iter().position(|s|s.kind==Some(*k)).map_or(-1,|n|n as i32)}})).collect::<Vec<_>>();
    let options = OPTIONS
        .iter()
        .chain(c.flows.keys())
        .map(|&id| tile(c, id))
        .chain(page_tiles())
        .collect::<Vec<_>>();
    json!({"apps":apps,"automatic":c.auto,"disabled":prefs.disable_desk,
            "scenes":c.scenes.iter().map(|s|&s.name).collect::<Vec<_>>(),
            "keys":c.scenes.iter().map(|s|s.keys.iter().enumerate().filter_map(|(i,a)|{
                let labels=a.iter().enumerate().filter(|(_,v)|**v!=0).map(|(j,&v)|format!("{} {}",["单击","双击","长按"][j],c.label(v))).collect::<Vec<_>>();
                (!labels.is_empty()).then(||format!("{}　{}",KEYS[i],labels.join("　")))
            }).collect::<Vec<_>>()).collect::<Vec<_>>(),
            "launchers":prefs.launchers,"layout":pages(c,prefs),"defaults":all_defaults(c),"options":options})
}
impl App {
    pub(super) unsafe fn save_center(
        &mut self,
        panel: bool,
        msg: &str,
    ) -> Result<(), &'static str> {
        if msg.trim().is_empty() {
            return Ok(());
        }
        if panel {
            #[derive(Deserialize)]
            struct Panel {
                layout: Vec<Tile>,
                #[serde(default)] launchers:Vec<Tile>,
                disabled: bool,
            }
            let data: Panel = serde_json::from_str(msg).map_err(|_| "面板数据无效")?;
            if !matches!(data.layout.len(),9|45) || !data.layout.iter().all(|t| supported(&self.c, t)) {
                return Err("面板操作无效，请重新选择");
            }
            let mut p = self.prefs.clone();
            if !data.launchers.is_empty(){
                if data.launchers.len()!=9 || data.launchers.iter().any(|t| t.name.trim().is_empty() || t.name.chars().count()>40 || t.path.len()>2048 || t.path.chars().chain(t.name.chars()).any(char::is_control)){
                    return Err("启动页数据无效");
                }
                p.launchers=data.launchers;
            }
            p.panel = data.layout;
            p.disable_desk = data.disabled;
            p.save(&self.path.with_file_name("settings.json"))
                .map_err(|_| "面板保存失败")?;
            self.prefs = p;
            self.text(18, "快捷面板已保存");
            view::update(self);
        } else {
            let changes = serde_json::from_str(msg).map_err(|_| "关联数据无效")?;
            let c = apply(&self.c, changes)?;
            if c != self.c {
                self.commit(c)
            }
        }
        Ok(())
    }
}
#[test]
fn additional_video_sites() {
    for (title, expected) in [
        ("示例 - 优酷视频 - Google Chrome", "优酷"),
        ("示例_西瓜视频 - Microsoft Edge", "西瓜视频"),
        ("示例 - YouTube — Mozilla Firefox", "YouTube"),
        ("示例_腾讯视频 - Google Chrome", "腾讯视频"),
        ("示例 - 爱奇艺 - Google Chrome", "爱奇艺"),
    ] {
        assert_eq!(site(title), Some((expected, 4)));
    }
    assert_eq!(site("西瓜视频 - 百度搜索 - Google Chrome"), None);
}
#[test]
fn site_priority_and_fallback() {
    assert_eq!(site("抖音教程 - 百度搜索 - Google Chrome"), None);
    assert_eq!(
        site("猫_哔哩哔哩_bilibili - Microsoft Edge"),
        Some(("哔哩哔哩", 4))
    );
    assert_eq!(
        site("abc - YouTube Music — Mozilla Firefox"),
        Some(("YouTube Music", 5))
    );
    assert_eq!(site("NotYouTube - Chrome"), None);
    let mut c = Config::default();
    c.upgrade();
    c.auto = true;
    let old = c.clone();
    c = apply(
        &c,
        vec![
            Change {
                key: site_key("YouTube", false),
                scene: 2,
            },
            Change {
                key: "weixin.exe".into(),
                scene: 3,
            },
        ],
    )
    .unwrap();
    let mut ctx = smart::Context {
        exe: "chrome.exe".into(),
        kind: Some(4),
        site: Some("YouTube"),
        ..Default::default()
    };
    assert_eq!(c.target(&ctx), Some(2));
    c = apply(
        &c,
        vec![Change {
            key: playing_key("YouTube"),
            scene: 3,
        }],
    )
    .unwrap();
    ctx.playing = true;
    assert_eq!(c.target(&ctx), Some(3));
    ctx.playing = false;
    assert_eq!(c.target(&ctx), Some(2));
    ctx.site = Some("哔哩哔哩");
    assert_eq!(c.target(&ctx), Some(4));
    ctx.site = Some("YouTube");
    ctx.kind = Some(1);
    assert_eq!(c.target(&ctx), Some(1));
    c.auto = false;
    c.selected = 0;
    assert_eq!(c.target(&ctx), Some(0));
    assert_eq!(c.scenes[2].keys, old.scenes[2].keys);
    assert!(apply(
        &c,
        vec![Change {
            key: "x.exe".into(),
            scene: 99
        }]
    )
    .is_err());
}
#[test]
fn five_pages_roundtrip(){
    let c=Config::default();
    let mut p=settings::Prefs::default();
    p.panel=layout(&c,&p);
    p.panel.swap(0,1);
    let mut grid=pages(&c,&p);
    assert_eq!(grid.len(),45);
    assert_eq!(grid[1].id,NAV);
    assert_eq!(grid[13].id,GRID+64);
    assert_eq!(grid[22].id,GRID+84);
    for i in 0..5{grid[9*i+4]=tile(&c,8);}
    p.panel=grid.clone();
    let restored:settings::Prefs=serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
    assert_eq!(pages(&c,&restored),grid);
    p.panel[31].id=GRID+109;
    assert_eq!(pages(&c,&p)[31].id,GRID+104);
}
#[test]
fn panel_fallback() {
    let c = Config::default();
    let mut p = settings::Prefs::default();
    assert_eq!(
        layout(&c, &p).iter().map(|x| x.id).collect::<Vec<_>>(),
        DEFAULT
    );
    p.panel = layout(&c, &p);
    p.panel.swap(0, 4);
    p.panel[1].id = 999999;
    let next = layout(&c, &p);
    assert_eq!(next[4].id, NAV);
    assert_eq!(next[1].id, 26);
}

#[test]
fn chat_opt_in_and_editor_roundtrip() {
    let mut c = Config::default();
    c.upgrade();
    c.direct_upgrade();
    c.add_chat();
    c.auto = true;
    let data = editor_data(&c, &settings::Prefs::default());
    std::fs::create_dir_all(".build").unwrap();
    std::fs::write(".build/center-test.json", data.to_string()).unwrap();
    assert_eq!(data["apps"][0]["suggest"], c.scenes.len());
    assert_eq!(apply(&c, vec![]).unwrap(), c);
    let changes = ["weixin.exe", "doubao.exe"].map(|key| Change {
        key: key.into(),
        scene: c.scenes.len() as i32,
    });
    let new = apply(&c, Vec::from(changes)).unwrap();
    assert_eq!(new.scenes.len(), c.scenes.len() + 1);
    assert_eq!(new.scenes.last().unwrap().keys[4], [0; 3]);
    let mut g = Gesture::default();
    let a = new.scenes.last().unwrap().keys[0];
    assert_eq!(g.input(0, Some(true), a, false), Some(20));
    assert_eq!(g.input(450, None, a, false), Some(20));
    assert_eq!(g.input(500, Some(false), a, false), None);
    assert_eq!(g.input(1000, None, a, false), None);
}
#[test]
fn legacy_tile_and_removed_flow() {
    let mut c = Config::default();
    let mut p = settings::Prefs::default();
    let flow: flows::Flow = serde_json::from_str(
        r#"{"name":"示例","steps":[{"kind":"delay","value":"350","app":""}]}"#,
    )
    .unwrap();
    p.tiles[0] = flows::BASE;
    p.tile_names[0] = flow.name.clone();
    c.flows.insert(flows::BASE, flow);
    assert_eq!(layout(&c, &p)[6].id, flows::BASE);
    p.panel = layout(&c, &p);
    c.flows.clear();
    assert_eq!(layout(&c, &p)[6].id, 7);
}
