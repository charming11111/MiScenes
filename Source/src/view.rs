#[path = "glyph.rs"]
mod glyph;
#[path = "handset.rs"]
mod handset;
thread_local! {static DPI:std::cell::Cell<i32>=const{std::cell::Cell::new(96)};}
pub fn set_dpi(d: u32) {
    DPI.set(d.clamp(96, 384) as i32);
}
pub fn px(n: i32) -> i32 {
    (n * DPI.get() + 48) / 96
}
pub fn logical(lp: isize) -> isize {
    let d = DPI.get();
    let f = |n: i16| ((n as i32 * 96 + d / 2) / d) as u16 as isize;
    f(lp as i16) | (f((lp >> 16) as i16) << 16)
}
use super::*;
use std::cell::RefCell;
const WHITE: u32 = 0xffffff;
const BLUE: u32 = 0x475ce4;
const INK: u32 = 0x1d1e23;
const SOFT: u32 = 0x676b76;
const LINE: u32 = 0xe1e5ef;
const BG: u32 = 0xf3f5fa;
const TINT: u32 = 0xe0e7ff;
fn duo(light: u32, dark: u32) -> u32 {
    if DARK.get() {
        dark
    } else {
        light
    }
}
fn mix(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0., 1.);
    let one = |s: u32| {
        let x = ((a >> s) & 255) as f32;
        let y = ((b >> s) & 255) as f32;
        ((x + (y - x) * t).round() as u32) << s
    };
    one(0) | one(8) | one(16)
}
#[path = "studio.rs"]
mod studio;
pub use studio::Picker;
pub unsafe fn chrome(h: HWND) {
    use windows_sys::Win32::Graphics::Dwm::*;
    let dark = DARK.get() as u32;
    let caption = color(duo(0xffffff, 0x101420));
    let _ = DwmSetWindowAttribute(
        h,
        DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
        (&dark as *const u32).cast(),
        4,
    );
    let _ = DwmSetWindowAttribute(
        h,
        DWMWA_CAPTION_COLOR as u32,
        (&caption as *const u32).cast(),
        4,
    );
}
#[derive(Default)]
struct View {
    scene_menu: Option<usize>,
    remote: bool,
    picker: Option<Picker>,
    settings: bool,
    release: updates::Status,
    page_settings: usize,
    prefs: settings::Prefs,
    autostart: Option<bool>,
    battery: Option<u8>,
    scene_top: usize,
    history: [bool; 2],
    seen: u16,
    reconnecting: bool,
    c: Config,
    key: usize,
    online: bool,
    direct: bool,
    mouse: bool,
    speed: usize,
    overview: bool,
    test: bool,
    guard: bool,
    focused: bool,
    exe: String,
    blocked: bool,
    paused: bool,
    learn: bool,
    edit: usize,
    note: String,
    hover: usize,
    hits: Vec<(usize, [i32; 4])>,
}
thread_local! {static UI:RefCell<View>=RefCell::new(View::default());}
pub unsafe fn edit(h: HWND) {
    let e = CreateWindowExW(
        0,
        w("EDIT").as_ptr(),
        nil(),
        WS_CHILD | ES_AUTOHSCROLL as u32,
        px(21),
        px(409),
        px(140),
        px(24),
        h,
        5 as HMENU,
        nil(),
        nil(),
    );
    let f = CreateFontW(
        -px(15),
        0,
        0,
        0,
        400,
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
    SendMessageW(e, WM_SETFONT, f as usize, 1);
    SendMessageW(e, 0xc5, 48, 0);
}
pub unsafe fn update(a: &App) {
    UI.with_borrow_mut(|v| {
        v.scene_menu = a.scene_menu;
        v.picker = a.picker;
        v.settings = a.settings;
        v.release = a.updates.status.clone();
        v.page_settings = a.page_settings;
        v.prefs = a.prefs.clone();
        v.autostart = a.autostart;
        v.battery = a.battery;
        v.scene_top = a.scene_top;
        v.history = a.history.available();
        v.seen = a.seen;
        v.reconnecting = a.reconnecting;
        v.c = a.c.clone();
        v.key = a.key_id;
        v.direct = a.direct;
        v.mouse = a.pointer.active;
        v.speed = a.pointer.speed;
        v.overview = a.overview;
        v.online = a.direct || !a.dev.is_empty();
        v.exe = if a.ctx.window == 0 { String::new() } else { a.ctx.exe.clone() };
        v.blocked = a.blocked;
        v.test = a.test;
        v.guard = a.guard.is_some();
        v.paused = a.paused;
        v.edit = a.editing;
        v.learn = a.learn.is_some();
    });
    InvalidateRect(a.h, nil(), 0);
}
pub unsafe fn status(h: HWND, s: &str) {
    UI.with_borrow_mut(|v| v.note = s.into());
    InvalidateRect(h, nil(), 0);
}
pub fn hit(lp: isize) -> usize {
    let (x, y) = (lp as i16 as i32, (lp >> 16) as i16 as i32);
    UI.with_borrow(|v| {
        if v.remote {
            if let Some(k) = handset::hit(x, y) {
                return 200 + k;
            }
        }
        v.hits
            .iter()
            .rev()
            .find(|(_, r)| x >= r[0] && y >= r[1] && x < r[0] + r[2] && y < r[1] + r[3])
            .map_or(0, |x| x.0)
    })
}
pub unsafe fn hover(h: HWND, b: isize) {
    let id = hit(b);
    if id != 0 {
        SetCursor(LoadCursorW(nil(), IDC_HAND));
    }
    UI.with_borrow_mut(|v| {
        if v.hover != id {
            v.hover = id;
            InvalidateRect(h, nil(), 0);
        }
    })
}
thread_local! {static DARK:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
pub fn dark_mode()->bool { DARK.get() }
pub fn set_theme(index: usize) {
    let dark = match index {
        1 => true,
        2 => unsafe {
            use windows_sys::Win32::System::Registry::*;
            let mut light = 1u32;
            RegGetValueW(
                HKEY_CURRENT_USER,
                w(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize").as_ptr(),
                w("AppsUseLightTheme").as_ptr(),
                RRF_RT_REG_DWORD,
                nil(),
                (&mut light as *mut u32).cast(),
                &mut 4,
            );
            light == 0
        },
        _ => false,
    };
    DARK.set(dark);
}
fn tint(c: u32, text: bool) -> u32 {
    if !DARK.get() {
        return if text && c==BLUE {0x3553d6} else {c};
    }
    match c {
        WHITE if !text => 0x1a2030,
        BLUE if text => 0xa3b5ff,
        BLUE => 0x475ce4,
        BG => 0x101420,
        LINE => 0x2a354e,
        INK => 0xf1f5ff,
        SOFT => 0x9baac9,
        TINT => 0x303e69,
        0x475671 => 0xc2cce2,
        0xdce6fc => 0x35496b,
        0xf9fafe => 0x252d40,
        0xe6eaf3 => 0x10141d,
        _ => c,
    }
}
fn battery_tint(level: Option<u8>) -> u32 {
    match level {
        Some(0..=20) => 0xffe6ea,
        Some(21..=79) => 0xfff7c5,
        Some(_) => 0xe1faeb,
        None => 0xf4f7fa,
    }
}
fn battery_colors(level: Option<u8>) -> (u32, u32, u32) {
    match level {
        None => (0x94a3b8, 0xf1f5f9, 0x53617a),
        Some(0..=20) => (0xf03443, 0xff7883, 0x810519),
        Some(21..=79) => (0xe6b300, 0xffdf3d, 0x614700),
        Some(_) => (0x0caf59, 0x57e68e, 0x003b21),
    }
}
#[test]
fn battery_bands() {
    for (n, color) in [
        (0, 0xf03443),
        (19, 0xf03443),
        (20, 0xf03443),
        (21, 0xe6b300),
        (50, 0xe6b300),
        (79, 0xe6b300),
        (80, 0x0caf59),
        (81, 0x0caf59),
        (100, 0x0caf59),
    ] {
        assert_eq!(battery_colors(Some(n)).0, color);
    }
    assert_eq!(battery_colors(None).0, 0x94a3b8);
}
fn color(c: u32) -> u32 {
    c.swap_bytes() >> 8
}
struct Caption {
    rect: [i32; 4],
    text: String,
    size: i32,
    bold: bool,
    color: u32,
    center: bool,
}
thread_local! {static CAPTIONS:RefCell<Vec<Caption>>=const{RefCell::new(Vec::new())};}
struct Canvas {
    dc: HDC,
}
impl Canvas {
    unsafe fn rect(&self, [x, y, width, height]: [i32; 4], r: i32, c: u32) {
        let brush = CreateSolidBrush(color(tint(c, false)));
        let old = SelectObject(self.dc, brush);
        RoundRect(self.dc, x, y, x + width + 1, y + height + 1, 2 * r, 2 * r);
        SelectObject(self.dc, old);
        DeleteObject(brush);
    }
    unsafe fn label(&self, rect: [i32; 4], s: &str, size: i32, bold: bool, c: u32, center: bool) {
        let c = tint(c, true);
        let icon = s.starts_with('@') && s.chars().count() == 2;
        if icon && glyph::glyph(self.dc, rect, s.chars().nth(1).unwrap(), size, c) {
            return;
        }
        CAPTIONS.with_borrow_mut(|list| {
            list.push(Caption {
                rect,
                text: s.to_owned(),
                size,
                bold,
                color: c,
                center,
            })
        });
    }
    unsafe fn paint_text(&self, item: &Caption) {
        let Caption {
            rect,
            text,
            size,
            bold,
            color: c,
            center,
        } = item;
        let [x, y, width, height] = *rect;
        let mut rect = [px(x), px(y), px(x + width) - px(x), px(y + height) - px(y)];
        let (bold, c, center) = (*bold, *c, *center);
        let s = text.as_str();
        let icon = s.starts_with('@') && s.chars().count() == 2;
        let f = CreateFontW(
            -px(*size),
            0,
            0,
            0,
            if bold { 650 } else { 400 },
            0,
            0,
            0,
            1,
            0,
            0,
            ANTIALIASED_QUALITY as u32,
            0,
            w(if icon {
                "Segoe MDL2 Assets"
            } else {
                "Microsoft YaHei UI"
            })
            .as_ptr(),
        );
        let old = SelectObject(self.dc, f);
        SetTextColor(self.dc, color(c));
        rect[2] += rect[0];
        rect[3] += rect[1];
        let mut r = RECT {
            left: rect[0],
            top: rect[1],
            right: rect[2],
            bottom: rect[3],
        };
        let mut t = w(if icon { &s[1..] } else { s });
        DrawTextW(
            self.dc,
            t.as_mut_ptr(),
            -1,
            &mut r,
            DT_SINGLELINE
                | DT_VCENTER
                | DT_NOPREFIX
                | DT_END_ELLIPSIS
                | if center { DT_CENTER } else { 0 },
        );
        SelectObject(self.dc, old);
        DeleteObject(f);
    }
    unsafe fn txt(&self, x: i32, y: i32, width: i32, s: &str, size: i32, c: u32, bold: bool) {
        self.label([x, y, width, 30], s, size, bold, c, false)
    }
    unsafe fn btn(&self, v: &mut View, id: usize, r: [i32; 4], s: &str, bg: u32, fg: u32) {
        v.hits.push((id, r));
        if bg == BLUE && v.hover != id {
            self.rect(r, 9, BLUE);
        } else {
            self.rect(
                r,
                9,
                if v.hover == id {
                    if bg == BLUE {
                        0x264ad5
                    } else {
                        0xdce6fc
                    }
                } else {
                    bg
                },
            );
        }
        self.label(
            r,
            s,
            14,
            true,
            if id == 4 && v.hover == 4 {
                0xf65368
            } else {
                fg
            },
            true,
        );
    }
    unsafe fn choice(
        &self,
        v: &mut View,
        y: i32,
        id: usize,
        title: &str,
        opts: [&str; 3],
        selected: usize,
    ) {
        self.setting_badge(
            y,
            match id {
                87 => "@\u{ee02}",
                90 => "@\u{ee03}",
                93 => "@\u{ee04}",
                96 => "@\u{e790}",
                75 => "@\u{e962}",
                _ => "@\u{e916}",
            },
        );
        self.txt(307, y + 15, 237, title, 15, INK, true);
        self.rect([549, y + 10, 309, 40], 11, BG);
        for (k, name) in opts.into_iter().enumerate() {
            self.btn(
                v,
                id + k,
                [553 + 101 * k as i32, y + 14, 99, 32],
                name,
                if selected == k { BLUE } else { BG },
                if selected == k { WHITE } else { SOFT },
            );
        }
    }
    unsafe fn option(&self, v: &mut View, y: i32, id: usize, title: &str, desc: &str, on: bool) {
        self.setting_badge(
            y,
            match id {
                99 => "@\u{ea18}",
                311 => "@\u{e72c}",
                304 => "@\u{ee05}",
                307 => "@\u{e720}",
                _ => "@\u{e962}",
            },
        );
        self.txt(307, y + 4, 385, title, 15, INK, true);
        self.txt(307, y + 26, 465, desc, 13, SOFT, false);
        v.hits.push((id, [250, y, 622, 59]));
        self.switch(v, id, y, on);
        if y < 456 {
            self.rect([266, y + 59, 588, 1], 0, LINE);
        }
    }
    unsafe fn settings_panel(&self, v: &mut View) {
        self.txt(234, 24, 200, "软件设置", 23, INK, true);
        self.action(v, 70, [749, 21, 134, 38], "返回遥控器", "@\u{e72b}", false);
        for (i, s) in ["常规", "操控", "管理", "关于", "入门"].into_iter().enumerate() {
            let sel = v.page_settings == i;
            self.btn(
                v,
                match i {3=>319,4=>325,_=>84+i},
                [353 + 78 * i as i32, 21, 72, 38],
                s,
                if sel { BLUE } else { WHITE },
                if sel { WHITE } else { SOFT },
            );
        }
        if v.page_settings == 4 {
            self.rect([244,80,635,84],16,TINT);
            self.txt(265,91,555,"开始使用 MiScenes",21,INK,true);
            self.txt(265,125,580,"按顺序检查连接、场景和语音。以后可在「设置 → 入门」重新打开。",14,SOFT,false);
            let rows=[
                (if v.direct {"遥控器已直连"}else{"检查遥控器连接"},"按方向键唤醒，在按键记录里核对按键名称。","按键记录",303),
                ("设置智能场景","按网站或应用自动切换。关闭智能模式即可固定场景。","应用适配",323),
                ("查找和修改映射","选择实体键，分别设置单击、双击和长按。可单独禁用手势。","搜索与冲突",326),
                ("测试语音输入","检查虚拟声卡并试录。按住话筒说话，松开后核对文字。","语音中心",308),
            ];
            for (i,(title,body,action,id)) in rows.into_iter().enumerate(){
                let y=177+80*i as i32;
                self.rect([244,y,635,72],14,WHITE);
                self.rect([258,y+19,34,34],10,TINT);
                self.label([258,y+19,34,34],&format!("{:02}",i+1),14,true,BLUE,true);
                self.txt(307,y+8,400,title,16,INK,true);
                self.txt(307,y+36,426,body,13,SOFT,false);
                self.btn(v,id,[741,y+16,124,40],action,TINT,BLUE);
            }
            self.btn(v,329,[244,507,245,42],"配置向导与环境修复",TINT,BLUE);
            self.btn(v,70,[679,507,200,42],"完成 · 返回遥控器",BLUE,WHITE);
            return;
        }
        if v.page_settings == 3 {
            self.rect([244,88,635,131],16,WHITE);
            DrawIconEx(self.dc,266,114,scene_icon(256),78,78,0,nil(),DI_NORMAL);
            self.txt(363,112,158,"MiScenes",25,INK,true);
            self.rect([506,112,111,30],9,TINT);
            self.label([506,112,111,30],updates::VERSION,14,true,BLUE,true);
            self.txt(364,151,179,"开发者   charming清风",14,INK,true);
            self.action(v,318,[555,149,175,36],"@charming11111","",false);
            self.rect([244,233,635,128],16,WHITE);
            self.option(v,233,311,"自动检查更新","每 24 小时检查一次 GitHub，仅提醒，不自动安装",!v.prefs.disable_updates);
            self.txt(265,311,430,&v.release.description(),14,SOFT,false);
            let area=[715,306,144,40];
            match &v.release {
                updates::Status::New(_) => {
                    v.hits.push((317,area));
                    let (left,right)=if v.hover==317 {(0x046044,0x075f60)}else{(0x08794e,0x00736e)};
                    self.gradient(area,10,left,right);
                    self.icon([747,306,19,40],"@\u{e896}",16,WHITE);
                    self.label([771,306,76,40],"立即升级",14,true,WHITE,false);
                }
                updates::Status::Checking | updates::Status::Downloading(_) => {
                    self.rect(area,10,TINT);
                    let label=if matches!(&v.release,updates::Status::Checking) {"检查中…"}else{"升级中…"};
                    self.label(area,label,14,true,SOFT,true);
                }
                _ => self.action(v,312,area,"检查更新","",true),
            }
            self.action(v,313,[244,377,310,48],"GitHub 项目主页","@\u{e8a7}",false);
            self.action(v,314,[569,377,310,48],"问题反馈","@\u{e939}",false);
            self.action(v,316,[244,435,310,48],"个人非商业使用许可","@\u{e8a5}",false);
            self.action(v,315,[569,435,310,48],"隐私与第三方声明","@\u{e943}",false);
            self.label([244,502,635,36],"© 2026 charming清风  ·  charming11111",13,false,SOFT,true);
            return;
        }
        if v.page_settings == 1 {
            self.txt(245, 72, 300, "按键响应", 15, SOFT, true);
            self.rect([244, 108, 635, 180], 16, WHITE);
            for (i, (title, opts, k)) in [
                ("双击间隔", ["300 ms", "220 ms", "400 ms"], v.prefs.double),
                ("长按识别", ["600 ms", "480 ms", "800 ms"], v.prefs.hold),
                ("连续滚动与快进", ["标准", "较快", "舒缓"], v.prefs.repeat),
            ]
            .into_iter()
            .enumerate()
            {
                self.choice(v, 108 + i as i32 * 60, 87 + i * 3, title, opts, k);
            }
            self.txt(245, 300, 300, "操作保护", 15, SOFT, true);
            self.rect([244, 336, 635, 180], 16, WHITE);
            self.option(
                v,
                336,
                99,
                "输入保护",
                "智能模式识别到文本光标时，暂停翻页、空格等按键",
                !v.prefs.allow_edit,
            );
            self.option(
                v,
                396,
                304,
                "低电量提醒",
                "电量降至 20% 时通过 Windows 提醒",
                !v.prefs.quiet_battery,
            );
            self.option(
                v,
                456,
                305,
                "鼠标拖动",
                "鼠标模式长按菜单开始拖动，按确定松开，最长 12 秒",
                v.prefs.drag,
            );
            self.txt(
                246,
                524,
                490,
                "电源键按满 2 秒立即锁屏 · 自定义电源键优先",
                13,
                SOFT,
                false,
            );
            self.btn(
                v,
                306,
                [740, 522, 135, 35],
                if v.prefs.disable_lock {
                    "锁屏已关闭"
                } else {
                    "锁屏已开启"
                },
                TINT,
                BLUE,
            );
            return;
        }
        if v.page_settings == 2 {
            self.txt(245, 72, 300, "窗口外观", 15, SOFT, true);
            self.rect([244, 108, 635, 60], 16, WHITE);
            self.choice(
                v,
                108,
                96,
                "界面主题",
                ["浅色", "深色", "跟随系统"],
                v.prefs.theme,
            );
            self.txt(245, 182, 300, "场景与键位", 15, SOFT, true);
            self.btn(v,327,[424,174,222,38],"通用控制与应用排除",TINT,BLUE);
            self.btn(v,322,[659,174,218,38],"场景分享与高级设置  ···",TINT,BLUE);
            self.rect([244, 218, 635, 180], 16, WHITE);
            for (i, (title, desc, action)) in [
                ("导出场景", "保存全部场景、按键映射及应用关联", "导出文件"),
                ("导入场景", "从 JSON 文件恢复，保留本机直连键码", "选择文件"),
                (
                    "恢复上次配置",
                    "修改场景时自动保存上一版，恢复前会再次确认",
                    "恢复备份",
                ),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 218 + 60 * i as i32;
                self.setting_badge(y, ["@\u{e74e}", "@\u{e896}", "@\u{e72c}"][i]);
                self.txt(307, y + 4, 380, title, 15, INK, true);
                self.txt(307, y + 26, 410, desc, 13, SOFT, false);
                self.btn(v, 300 + i, [731, y + 12, 126, 36], action, TINT, BLUE);
                if i != 2 {
                    self.rect([266, y + 59, 588, 1], 0, LINE);
                }
            }
            self.txt(245, 410, 300, "连接与诊断", 15, SOFT, true);
            self.btn(v,326,[660,404,217,36],"搜索映射与检查冲突",TINT,BLUE);
            self.rect([244, 446, 635, 70], 16, WHITE);
            self.txt(
                265,
                453,
                430,
                if v.direct {
                    "小米遥控器  ·  已直连"
                } else {
                    "遥控器状态"
                },
                16,
                INK,
                true,
            );
            self.txt(
                265,
                478,
                438,
                &format!(
                    "最近应用  ·  {}     当前场景  ·  {}",
                    v.exe, v.c.scenes[v.c.selected].name
                ),
                13,
                SOFT,
                false,
            );
            self.btn(v, 303, [731, 463, 126, 36], "按键记录", TINT, BLUE);
            self.txt(
                246,
                524,
                610,
                "仅记录最近 6 次遥控器按键，退出时自动清空。",
                13,
                SOFT,
                false,
            );
            return;
        }
        self.txt(245, 72, 200, "启动与窗口", 15, SOFT, true);
        self.btn(v,323,[526,64,175,36],"应用适配中心",TINT,BLUE);
        self.btn(v,324,[712,64,165,36],"自定义快捷面板",TINT,BLUE);
        self.rect([244, 108, 635, 180], 16, WHITE);
        self.btn(v,328,[244,287,194,29],if v.prefs.no_field_voice{"全局语音输入 · 关"}else{"全局语音输入 · 开"},TINT,BLUE);
        self.btn(v,320,[445,287,198,29],if v.prefs.home_task{"主页 · 任务视图"}else if v.prefs.home_codex{"主页 · 唤起 Codex"}else{"主页 · 关"},TINT,BLUE);
        self.btn(v,321,[650,287,226,29],if v.prefs.voice_codex{"长按话筒唤起 Codex · 开"}else{"长按话筒唤起 Codex · 关"},TINT,BLUE);
        self.rect([244, 318, 635, 240], 16, WHITE);
        for (i, (name, help, value)) in [
            ("开机自启", "登录当前 Windows 账户时启动", v.autostart),
            (
                "启动时收起到托盘",
                "双击桌面快捷方式可重新打开窗口",
                Some(v.prefs.tray),
            ),
            (
                "关闭窗口时退出程序",
                "关闭此项后，点 × 会收起到托盘",
                Some(v.prefs.exit),
            ),
            (
                "操作提示",
                "模式切换、语音状态和操作反馈",
                Some(!v.prefs.hide_osd),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let y = if i == 3 { 378 } else { 108 + i as i32 * 60 };
            self.setting_badge(y, ["@\u{e7e8}", "@\u{e921}", "@\u{e8bb}", "@\u{e7f4}"][i]);
            self.txt(307, y + 4, 400, name, 15, INK, true);
            self.txt(307, y + 26, 440, help, 13, SOFT, false);
            if let Some(on) = value {
                v.hits.push((71 + i, [250, y, 622, 59]));
                self.switch(v, 71 + i, y, on);
            } else {
                self.txt(772, y + 15, 98, "无法读取", 14, SOFT, false);
            }
            if i != 2 {
                self.rect([266, y + 59, 588, 1], 0, LINE);
            }
        }
        for (j, (label, opts, sel)) in [
            ("默认指针速度", ["标准", "精细", "快速"], v.prefs.speed),
            (
                "提示停留时间",
                ["1.5 秒", "0.9 秒", "2.5 秒"],
                v.prefs.duration,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 438 + j as i32 * 60;
            self.choice(v, y, 75 + j * 3, label, opts, sel);
        }
        self.option(
            v,
            318,
            307,
            "遥控器麦克风",
            if v.prefs.disable_voice {"语音已停用 · 点击启用"} else if v.prefs.computer_mic {
                "已关闭 · 使用电脑默认输入"
            } else {
                "按应用设置接通方式"
            },
            !v.prefs.computer_mic,
        );
        self.btn(v,332,[618,390,166,36],["顶部居中  ▾","左上角  ▾","右上角  ▾","底部居中  ▾"][v.prefs.hud_pos.min(3)],TINT,BLUE);
        self.btn(v,309,[513,330,98,36],if v.prefs.silent_mic {"提示音关"} else {"提示音开"},TINT,BLUE);
        self.btn(v,310,[617,330,70,36],"音量",TINT,BLUE);
        self.btn(v,308,[693,330,102,36],"语音中心",TINT,BLUE);
    }
    unsafe fn scene_popup(&self, v: &mut View) {
        let Some(id) = v.scene_menu else { return; };
        let add = id == 142;
        let idx = id.saturating_sub(500);
        let row = 118 + idx.saturating_sub(v.scene_top).min(9) as i32 * 31;
        let y = if add { 350 } else if row < 308 { row + 32 } else { row - 94 };
        v.remote = false;
        v.hits.clear();
        v.hits.push((580, [0,0,906,568]));
        CAPTIONS.with_borrow_mut(|items| items.retain(|item| {
            let [x, top, _, h] = item.rect;
            x >= 208 || top + h <= y || top >= y + 90
        }));
        self.rect([13, y + 3, 190, 92], 15, duo(0xdce2f2,0x090d18));
        self.rect([14, y, 188, 90], 14, LINE);
        self.rect([15, y+1, 186, 88], 13, WHITE);
        let items = if add {
            [(141,"新建场景","@\u{e710}"),(2,"复制场景","@\u{e8c8}")]
        } else {
            [(3,"重命名","@\u{e70f}"),(4,"删除","@\u{e74d}")]
        };
        for (j,(cmd,name,icon)) in items.into_iter().enumerate() {
            let top = y + 6 + j as i32 * 41;
            let r = [20, top, 176, 37];
            let enabled = cmd != 4 || v.c.can_delete(idx);
            if enabled { v.hits.push((cmd,r)); }
            let hover = enabled && v.hover == cmd;
            if hover { self.rect(r, 9, if cmd==4 {duo(0xffeeee,0x422332)} else {TINT}); }
            let accent = if !enabled { SOFT } else if cmd==4 {duo(0xcd374c,0xff8396)} else {BLUE};
            self.icon([32,top,24,37],icon,16,accent);
            self.label([65,top,125,37],name,14,true,if hover || cmd==4 {accent} else {INK},false);
        }
    }
    unsafe fn draw(&self, v: &mut View) {
        v.hits.clear();
        v.remote = false;
        if v.guard {
            self.rect([0, 0, 414, 194], 0, WHITE);
            self.rect(
                [19, 27, 10, 10],
                5,
                if v.focused { 0x1aba85 } else { 0xeb8b24 },
            );
            self.txt(
                38,
                16,
                255,
                if v.focused {
                    "防误触 · 前台控制中"
                } else {
                    "已失焦 · 点击此处恢复"
                },
                17,
                INK,
                true,
            );
            self.btn(v, 39, [302, 13, 94, 36], "返回设置", TINT, BLUE);
            self.rect([16, 62, 381, 83], 12, BG);
            self.txt(
                28,
                71,
                362,
                "确定键     播放 / 暂停   ·   双击下一首   ·   长按上一首",
                14,
                INK,
                true,
            );
            self.txt(
                28,
                105,
                362,
                "菜单键     音量加   ·   双击音量减   ·   长按静音",
                14,
                INK,
                true,
            );
            self.txt(
                21,
                153,
                376,
                if v.focused {
                    &v.note
                } else {
                    "原按键会传给前台应用，窗口失焦时请勿按键"
                },
                13,
                SOFT,
                false,
            );
            return;
        }
        self.rect([0, 0, 906, 568], 0, BG);
        self.rect([0,0,181,568],0,WHITE);
        let logo=scene_icon(108);
        if !logo.is_null(){DrawIconEx(self.dc,15,16,logo,30,30,0,nil(),DI_NORMAL);}
        self.txt(53,9,123,"MiScenes",17,INK,true);
        self.txt(53,27,123,if v.reconnecting{"正在重连"}else if v.paused{"已暂停"}else if v.online{"已连接 · 1 台"}else{"未连接"},11,if v.online&&!v.paused&&!v.reconnecting{duo(0x168340,0x67dda0)}else{SOFT},false);
        let n=v.battery;
        let (edge,_,ink)=battery_colors(n);
        let badge=duo(battery_tint(n),mix(0x1a2030,edge,0.15));
        let fg=duo(ink,mix(edge,0xffffff,0.5));
        self.rect([13,56,155,26],7,badge);
        self.rect([22,63,21,12],3,fg);
        self.rect([23,64,19,10],2,badge);
        self.rect([44,67,2,4],1,fg);
        if let Some(level @ 1..=100)=n {self.rect([24,65,(17*level as i32/100).max(1),8],1,edge);}
        self.txt(52,54,65,"遥控器",11,fg,true);
        self.label([117,56,48,26],&n.map_or("—".into(),|n|format!("{n}%")),12,true,fg,true);
        v.hits.push((83,[13,56,155,26]));
        self.txt(19,85,78,&format!("我的场景  {}",v.c.scenes.len()),11,SOFT,true);
        if v.c.scenes.len() > 10 && v.edit == 0 {
            let max = v.c.scenes.len()-10;
            for (id,x,enabled,icon) in [(46,93,v.scene_top>0,"@\u{e70e}"),(47,116,v.scene_top<max,"@\u{e70d}")] {
                if enabled { v.hits.push((id,[x,85,22,30])); }
                if enabled && v.hover == id { self.rect([x,87,22,26],6,TINT); }
                self.icon([x,85,22,30],icon,12,if enabled {BLUE} else {SOFT});
            }
            let size = 3080 / v.c.scenes.len() as i32;
            let y = 118 + (308-size)*v.scene_top.min(max) as i32/max as i32;
            self.rect([176,118,2,308],2,BG);
            self.rect([176,y,2,size],2,duo(0xaabce5,0x536892));
        }
        self.action(v,142,[143,87,26,26],"","@\u{e710}",false);
        let sel = v.c.selected;
        let first = if v.edit != 0 {
            v.edit.checked_sub(540).unwrap_or(sel).saturating_sub(6)
        } else {
            v.scene_top
        };
        for (j, i) in (first..v.c.scenes.len())
            .take(if v.edit == 0 { 10 } else { 7 })
            .enumerate()
        {
            let y = 118 + 31 * j as i32;
            let id = if i<40{100+i}else{560+i};
            let active = i == sel;
            let r = [11, y, 159, 29];
            v.hits.push((id, r));
            if active {
                self.rect(r, 9, TINT)
            } else if v.hover == id {
                self.rect(r, 9, duo(0xe9edf6,0x252d40))
            }
            let name = &v.c.scenes[i].name;
            let ico = match v.c.scenes[i]
                .kind
                .and_then(|k| smart::NAMES.get(k).copied())
                .unwrap_or(name.as_str())
            {
                "Codex 对话" => "@\u{ee10}",
                "在线长视频" => "@\u{e714}",
                "音乐控制" => "@\u{e189}",
                "幻灯放映" => "@\u{e7f4}",
                "文档翻页" => "@\u{e8a5}",
                "看图浏览" => "@\u{eb9f}",
                "抖音" => "@\u{e8d6}",
                "通用控制" => "@\u{e950}",
                "Windows 桌面" => "@\u{e7f4}",
                "文件资源管理器" => "@\u{e8b7}",
                "网页阅读" => "@\u{e774}",
                "影音播放" => "@\u{e8b2}",
                "视频全屏" => "@\u{e740}",
                _ => "@\u{e8a9}",
            };
            let fg = if active { BLUE } else { INK };
            let icon_col = if active { BLUE } else { SOFT };
            self.icon([17, y, 22, 29], ico, 15, icon_col);
            self.label([46, y, 100, 29], if name=="Codex 对话"{"Codex"}else{name}, 13, active, fg, false);
            if v.edit == 0 {
                let more = 500 + i;
                v.hits.push((more, [146, y, 24, 29]));
                if v.hover == more || v.scene_menu == Some(more) {
                    self.rect([146, y + 3, 22, 23], 7, if active { WHITE } else { TINT });
                }
                if v.hover==more || v.hover==id {for x in [152,157,162] {
                    self.rect([x - 1, y + 14, 3, 3], 1, if active { BLUE } else { SOFT });}
                }
            }
        }
        if v.edit == 0 {
            self.action(v,141,[13,451,73,29],"新建","@\u{e710}",false);
            self.action(v,2,[95,451,73,29],"复制","@\u{e8c8}",false);
            self.action(v,40,[13,489,155,29],if v.overview{"编辑键位"}else{"键位总览"},"@\u{e80a}",v.overview);
        } else {
            self.txt(
                24,
                358,
                176,
                if v.edit == 141 {
                    "新建空白场景"
                } else if v.edit == 2 {
                    "复制按键到新场景"
                } else {
                    "重命名场景"
                },
                14,
                INK,
                true,
            );
            self.rect([13, 400, 155, 40], 8, BLUE);
            self.rect([14, 401, 153, 38], 7, WHITE);
            self.btn(v, 30, [13, 449, 73, 34], "取消", BG, SOFT);
            self.btn(v, 31, [95, 449, 73, 34], "保存", BLUE, WHITE);
        }
        self.btn(v,32,[133,12,37,29],"···",WHITE,SOFT);
        self.action(v, 70, [13, 529, 80, 30], "设置", "@\u{e713}", v.settings);
        self.btn(v, 17, [94, 529, 39, 30], "收起", WHITE, SOFT);
        self.btn(v, 63, [134, 529, 39, 30], "退出", WHITE, SOFT);
        if let Some(p) = v.picker {
            self.picker(v, p);
            return;
        }
        if v.settings {
            self.settings_panel(v);
            return;
        }

        self.title_controls(v);
        if v.mouse {
            self.remote(v);
            self.rect([473, 86, 410, 422], 18, LINE);
            self.rect([474, 87, 408, 420], 17, WHITE);
            self.txt(495, 114, 180, "鼠标控制", 21, INK, true);
            self.btn(
                v,
                43,
                [691, 110, 170, 36],
                ["速度  ·  标准", "速度  ·  精细", "速度  ·  快速"][v.speed],
                TINT,
                BLUE,
            );
            for (i, (key, desc)) in [
                ("方向键", "轻按微调，长按加速移动"),
                ("确定", "左击，连按两次双击"),
                (
                    "菜单",
                    if v.prefs.drag {
                        "右击，长按拖动，确定松开"
                    } else {
                        "右击"
                    },
                ),
                ("音量 ＋ / −", "上下滚动，长按连续滚动"),
                ("话筒", "切换速度，长按 Esc"),
                ("主页", "轻按指针居中，长按退出"),
                ("返回", "退出鼠标模式"),
            ]
            .iter()
            .enumerate()
            {
                let y = 162 + i as i32 * 46;
                let icon = [
                    "@\u{ee06}",
                    "@\u{e962}",
                    "@\u{e700}",
                    "@\u{e995}",
                    "@\u{e720}",
                    "@\u{e80f}",
                    "@\u{e72b}",
                ][i];
                self.rect([493, y + 6, 32, 32], 10, TINT);
                self.icon([493, y + 6, 32, 32], icon, 17, BLUE);
                self.txt(534, y + 7, 106, key, 14, INK, true);
                self.txt(642, y + 7, 224, desc, 14, SOFT, false);
                if i < 6 {
                    self.rect([535, y + 45, 323, 1], 0, LINE);
                }
            }
            self.txt(
                473,
                516,
                405,
                &format!(
                    "退出后恢复「{}」 · 单次长按移动最多 5 秒",
                    v.c.scenes[sel].name
                ),
                14,
                SOFT,
                false,
            );
            return;
        }

        if v.overview {
            if v.c.scenes[sel].kind==Some(9){
                for (i,name) in ["Codex 原生","Windows 听写"].iter().enumerate(){
                    self.action(v,330+i,[328+i as i32*150,517,144,34],name,"",v.prefs.codex_windows==(i==1));
                }
            }else{self.txt(232,522,312,"点击任意一行编辑对应按键",13,SOFT,false);}
            self.action(v,39,[751,519,132,36],"前台防误触","@\u{ea18}",false);
        }else{
            self.rect([450,473,438,79],14,WHITE);
            if v.c.scenes[sel].kind==Some(9){
                self.action(v,39,[576,419,139,30],"前台防误触","@\u{ea18}",false);
                self.txt(467,476,114,"语音识别",13,INK,true);
                self.txt(595,476,142,if v.prefs.disable_voice{"语音已停用"}else if v.prefs.computer_mic{"电脑麦克风"}else{"遥控器麦克风"},12,SOFT,false);
                self.action(v,308,[765,480,109,24],"语音中心","@\u{ee04}",false);
                for (i,name) in ["Codex 原生","Windows 听写"].iter().enumerate(){
                    self.action(v,330+i,[464+208*i as i32,512,202,28],name,"",v.prefs.codex_windows==(i==1));
                }
            }else{
                self.txt(466,475,399,&v.note,12,SOFT,false);
                self.action(v,308,[464,511,202,29],"语音中心","@\u{ee04}",false);
                self.action(v,39,[672,511,202,29],"前台防误触","@\u{ea18}",false);
            }
        }
        if v.overview {
            self.rect([230, 86, 653, 422], 17, LINE);
            self.rect([231, 87, 651, 420], 16, WHITE);
            self.rect([244, 130, 624, 1], 0, LINE);
            for (x, name) in [(264, "按键"), (368, "单击"), (559, "双击"), (714, "长按")] {
                let accent = match x {
                    368 => BLUE,
                    559 => duo(0x8954dd, 0xc699ff),
                    714 => duo(0x008273, 0x61daca),
                    _ => SOFT,
                };
                self.txt(x, 94, 110, name, 14, accent, true);
            }
            for k in 0..12 {
                let y = 134 + k as i32 * 30;
                let r = [242, y, 628, 30];
                v.hits.push((200 + k, r));
                if v.hover == 200 + k || v.key == k {
                    self.rect(r, 8, TINT);
                    self.rect([247, y + 6, 3, 18], 2, BLUE)
                } else if k % 2 == 0 {
                    self.rect(r, 8, duo(0xf6f8fe, 0x1b2439))
                }
                self.txt(264, y, 96, KEYS[k], 14, BLUE, true);
                let actions = v.c.mapped(k);
                for (j, x) in [368, 559, 714].into_iter().enumerate() {
                    let act = actions[j];
                    let custom = v.c.label(act);
                    let repeat = v.direct
                        && j == 2
                        && matches!(k, 9 | 10)
                        && matches!(actions, [6 | 7 | 20 | 21, 0, 0]);
                    let chat=matches!(v.c.scenes[v.c.selected].kind,Some(13|14))
                        && v.c.scenes[v.c.selected].policy[k]==[0;3] && v.c.global[k]==[0;3];
                    let hint=match (k,j){
                        (0,0)=>"上一会话 / 上滚",(1,0)=>"下一会话 / 下滚",
                        (0|1,2)=>"连续切换 / 滚动",(2,0)=>"光标左移",(3,0)=>"阅读 / 光标右移",
                        (4,0)=>"编辑时发送",(5,0)=>"定位输入框",(5,2)=>"语音输入",
                        (7,0)=>"删除文字",(7,2)=>"连续删除",(8,0)=>"阅读 / 返回列表",
                        (8,2) if !v.prefs.disable_desk=>"快捷面板",_=>"",
                    };
                    let t = if chat && !hint.is_empty(){hint}else if k == 11
                        && j == 0
                        && v.direct
                        && actions == [0; 3]
                    {
                        "静音 / 恢复"
                    } else if j==2 && v.direct && v.c.page_hold(k,actions) {
                        "匀速滚动"
                    } else if j==2 && v.direct && v.c.nav_repeat(k,actions) {
                        match actions[0]{11|12=>"连续翻页",20|21=>"连续滚动",_=>"连续移动"}
                    } else if j == 2 && actions == [35, 0, 0] {
                        "连续退格"
                    } else if k == 11
                        && j == 2
                        && v.direct
                        && actions == [0; 3]
                        && !v.prefs.disable_lock
                    {
                        "锁屏 · 2 秒"
                    } else if j == 2 && is_seek(actions) {
                        if act == 4 {
                            "连续快退"
                        } else {
                            "连续快进"
                        }
                    } else if repeat {
                        if matches!(actions[0], 20 | 21) {
                            "连续滚动"
                        } else {
                            "连续调节"
                        }
                    } else if act == 0 {
                        "—"
                    } else {
                        &custom
                    };
                    self.txt(
                        x,
                        y,
                        if j == 0 { 182 } else { 147 },
                        t,
                        13,
                        if act == 0 && !repeat { SOFT } else { INK },
                        false,
                    );
                }
            }
            return;
        }
        self.remote(v);
        self.binding(v);
    }
}
pub unsafe fn paint(h: HWND) {
    let mut ps = zeroed();
    let dest = BeginPaint(h, &mut ps);
    UI.with_borrow_mut(|v| v.focused = GetForegroundWindow() == h);
    render(dest);
    EndPaint(h, &ps);
}
unsafe fn render(dest: HDC) {
    let guard = UI.with_borrow(|v| v.guard);
    let (w, h) = if guard { (414, 194) } else { (906, 568) };
    let (width, height) = (px(w), px(h));
    let (sw, sh) = (w * 3, h * 3);
    let dc = CreateCompatibleDC(dest);
    let bmp = CreateCompatibleBitmap(dest, sw, sh);
    let buffer = CreateCompatibleDC(dest);
    let frame = CreateCompatibleBitmap(dest, width, height);
    if !dc.is_null() && !bmp.is_null() && !buffer.is_null() && !frame.is_null() {
        let prev = SelectObject(dc, bmp);
        let old = SelectObject(buffer, frame);
        SetMapMode(dc, MM_ANISOTROPIC);
        SetWindowExtEx(dc, w, h, nil());
        SetViewportExtEx(dc, sw, sh, nil());
        SetBkMode(dc, TRANSPARENT as i32);
        SelectObject(dc, GetStockObject(NULL_PEN));
        CAPTIONS.with_borrow_mut(|v| v.clear());
        UI.with_borrow_mut(|v| {
            let canvas = Canvas { dc };
            canvas.draw(v);
            canvas.scene_popup(v);
        });
        SetMapMode(dc, MM_TEXT);
        // Rasterize labels and vector paths at the same resolution before downsampling.
        let dpi=DPI.replace(288);
        CAPTIONS.with_borrow_mut(|v|{
            let canvas=Canvas{dc};
            for item in v.drain(..){canvas.paint_text(&item)}
        });
        DPI.set(dpi);
        SetStretchBltMode(buffer,HALFTONE);
        SetBrushOrgEx(buffer,0,0,nil());
        StretchBlt(buffer,0,0,width,height,dc,0,0,sw,sh,SRCCOPY);
        BitBlt(dest, 0, 0, width, height, buffer, 0, 0, SRCCOPY);
        SelectObject(buffer, old);
        SelectObject(dc, prev);
    }
    DeleteObject(frame);
    DeleteDC(buffer);
    DeleteObject(bmp);
    DeleteDC(dc);
}

#[test]
fn render_and_check_targets() {
    unsafe {
        let dc = CreateCompatibleDC(nil());
        let mut b: BITMAPINFO = zeroed();
        b.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        b.bmiHeader.biWidth = 906;
        b.bmiHeader.biHeight = -568;
        b.bmiHeader.biPlanes = 1;
        b.bmiHeader.biBitCount = 32;
        let mut bits = nil();
        let bmp = CreateDIBSection(dc, &b, DIB_RGB_COLORS, &mut bits, nil(), 0);
        assert!(!bmp.is_null());
        let prev = SelectObject(dc, bmp);
        UI.with_borrow_mut(|v| {
            v.c.upgrade();
            v.c.calibrate();
            v.c.direct_upgrade();
            v.c.add_chat();
            v.direct = true;
            v.c.selected = 0;
            v.key = 4;
            v.c.upgrade_author();
            v.battery = Some(80);
            v.online = true;
            v.history = [true, true];
            v.note = "点击遥控器上的按键，设置对应动作".into();
        });
        render(dc);
        GdiFlush();
        assert_eq!(hit(317 + 232 * 65536), 204);
        assert_eq!(hit(100 + 69 * 65536), 83);
        assert_eq!(hit(92 + 161 * 65536), 101);
        assert_eq!(hit(765 + 300 * 65536), 11);
        fs::create_dir_all(".build").unwrap();
        fs::write(
            ".build/ui.bgra",
            std::slice::from_raw_parts(bits as *const u8, 906 * 568 * 4),
        )
        .unwrap();
        assert_eq!(hit(800 + 533 * 65536), 39);
        assert_eq!(hit(41 + 530 * 65536), 70);
        set_theme(1);
        UI.with_borrow_mut(|v| {
            v.prefs.theme = 1;
            v.settings = true;
            v.autostart = Some(false);
        });
        render(dc);
        GdiFlush();
        assert_eq!(hit(780 + 122 * 65536), 71);
        assert_eq!(hit(673+402*65536),332);
        assert_eq!(hit(580 + 80 * 65536),323);
        assert_eq!(hit(782 + 80 * 65536),324);
        assert_eq!(hit(540 + 301*65536),320);
        assert_eq!(hit(721 + 301*65536),321);
        assert_ne!(hit(317 + 232 * 65536), 204);
        fs::write(
            ".build/prefs.bgra",
            std::slice::from_raw_parts(bits as *const u8, 906 * 568 * 4),
        )
        .unwrap();
        assert_eq!(hit(610 + 40 * 65536),319);
        assert_eq!(hit(690 + 40 * 65536),325);
        for theme in [0,1] {
            set_theme(theme);
            UI.with_borrow_mut(|v| v.page_settings=4);
            render(dc);
            GdiFlush();
            for (y,id) in [(205,303),(290,323),(370,326),(450,308),(525,70)]{
                assert_eq!(hit(800+y*65536),id);
            }
            fs::write(format!(".build/start-{theme}.bgra"),std::slice::from_raw_parts(bits as *const u8,906*568*4)).unwrap();
            UI.with_borrow_mut(|v| v.page_settings=3);
            render(dc);
            GdiFlush();
            for (x,y,id) in [(612,165,318),(821,259,311),(750,320,312),(368,401,313),(651,401,314),(381,456,316),(690,456,315)]{
                assert_eq!(hit(x+y*65536),id);
            }
            for (status, expected) in [(updates::Status::Checking,0),(updates::Status::New("test".into()),317),(updates::Status::Downloading("test".into()),0),(updates::Status::Current,312)] {
                UI.with_borrow_mut(|v| v.release=status);
                render(dc);
                assert_eq!(hit(750+320*65536),expected);
                if expected!=0 {
                    let pixel=GetPixel(dc,730,326);
                    let green=(pixel>>8)&255;
                    let blue=(pixel>>16)&255;
                    if expected==317 {assert!(green>blue)}else{assert!(blue>green)}
                }
                assert_ne!(hit(608+320*65536),312);
            }
            fs::write(format!(".build/about-{theme}.bgra"),std::slice::from_raw_parts(bits as *const u8,906*568*4)).unwrap();
        }
        for (page, name, x, y, expected) in [
            (1, "control", 800, 362, 99),
            (2, "manage", 790, 242, 300),
            (3, "dark", 317, 232, 204),
        ] {
            set_theme(1);
            UI.with_borrow_mut(|v| {
                v.settings = page != 3;
                v.page_settings = page;
                v.exe = "chrome.exe".into()
            });
            render(dc);
            GdiFlush();
            assert_eq!(hit(x + y * 65536), expected);
            fs::write(
                format!(".build/{name}.bgra"),
                std::slice::from_raw_parts(bits as *const u8, 906 * 568 * 4),
            )
            .unwrap();
        }
        UI.with_borrow_mut(|v| {
            v.settings = false;
            v.picker = Some(Picker::new(0, 1));
        });
        render(dc);
        GdiFlush();
        assert_eq!(hit(533 + 146 * 65536), 401);
        for (x,id) in [(498,455),(650,456),(715,451),(840,450)]{assert_eq!(hit(x + 35 * 65536),id);}
        assert_eq!(hit(320+535*65536),457);
        assert_ne!(hit(317 + 232 * 65536), 204);
        fs::write(
            ".build/picker.bgra",
            std::slice::from_raw_parts(bits as *const u8, 906 * 568 * 4),
        )
        .unwrap();
        set_theme(1);
        UI.with_borrow_mut(|v| {
            v.settings = false;
            v.picker = None;
        });
        render(dc);
        assert_eq!(hit(72 + 504 * 65536), 40);
        assert_eq!(hit(812 + 433 * 65536), 44);
        assert_eq!(hit(850 + 433 * 65536), 45);
        UI.with_borrow_mut(|v| {
            let extra = v.c.scenes[0].clone();
            v.c.scenes.push(extra);
            v.scene_top = 1;
        });
        render(dc);
        assert_eq!(hit(45 + 125 * 65536), 101);
        assert_eq!(hit(45 + 404 * 65536), 110);
        assert_eq!(hit(55 + 465 * 65536), 141);
        assert_eq!(hit(154 + 465 * 65536), 2);
        assert_eq!(hit(102 + 94 * 65536), 46);
        assert_eq!(hit(155 + 128 * 65536), 501);
        UI.with_borrow_mut(|v| v.scene_menu = Some(142));
        render(dc);
        assert_eq!(hit(80 + 362 * 65536), 141);
        assert_eq!(hit(80 + 410 * 65536), 2);
        assert_eq!(hit(40 + 121 * 65536), 580);
        UI.with_borrow_mut(|v| v.scene_menu = None);
        UI.with_borrow_mut(|v| {
            v.c.scenes.pop();
            v.scene_top = 0;
        });
        render(dc);
        assert_eq!(hit(565 + 43 * 65536), 461);
        assert_eq!(hit(705 + 43 * 65536), 42);
        assert_eq!(hit(154 + 98 * 65536), 142);
        UI.with_borrow_mut(|v| v.scene_menu = Some(500));
        render(dc);
        assert_eq!(hit(75 + 168 * 65536), 3);
        assert_eq!(hit(75 + 209 * 65536), 580);
        UI.with_borrow_mut(|v| {
            v.scene_menu = Some(142);
            v.hover = 141;
        });
        render(dc);
        GdiFlush();
        fs::write(".build/add-menu.bgra",std::slice::from_raw_parts(bits as *const u8,906*568*4)).unwrap();
        UI.with_borrow_mut(|v| {
            v.scene_menu = None;
            v.hover = 0;
            let mut pick = Picker::new(0,0);
            pick.recording = true;
            v.picker = Some(pick);
        });
        set_theme(0);
        render(dc);
        assert_eq!(hit(515 + 342 * 65536), 454);
        assert_eq!(hit(800 + 162 * 65536), 0);
        GdiFlush();
        fs::write(".build/record-map.bgra",std::slice::from_raw_parts(bits as *const u8,906*568*4)).unwrap();
        UI.with_borrow_mut(|v| v.picker.as_mut().unwrap().preview(0x1554));
        render(dc);
        assert_eq!(hit(800 + 490 * 65536), 453);
        UI.with_borrow_mut(|v| v.picker = None);
        set_theme(1);
        UI.with_borrow_mut(|v| {
            v.mouse = true;
            v.c.auto = false;
        });
        render(dc);
        GdiFlush();
        assert_eq!(hit(765 + 140 * 65536), 43);
        fs::write(
            ".build/pointer.bgra",
            std::slice::from_raw_parts(bits as *const u8, 906 * 568 * 4),
        )
        .unwrap();
        UI.with_borrow_mut(|v| v.mouse = false);
        UI.with_borrow_mut(|v| {
            v.overview = true;
            v.direct = true;
            v.c.direct_upgrade()
        });
        render(dc);
        GdiFlush();
        assert_eq!(hit(480 + 145 * 65536), 200);
        assert_eq!(hit(480 + 475 * 65536), 211);
        let previous_scene=UI.with_borrow_mut(|v|{
            let old=(v.c.selected,v.key,v.prefs.codex_windows,v.c.clone());
            v.c.selected=v.c.scenes.iter().position(|s|s.kind==Some(9)).unwrap();
            v.key=4;
            v.c.scenes[v.c.selected].keys[4]=[34,0,0];
            old
        });
        for overview in [true,false]{
            UI.with_borrow_mut(|v|{v.overview=overview;v.prefs.codex_windows=overview;});
            render(dc);
            if overview{
                assert_eq!(hit(390+535*65536),330);
                assert_eq!(hit(540+535*65536),331);
            }else{
                assert_eq!(hit(540+526*65536),330);
                assert_eq!(hit(757+526*65536),331);
                assert_eq!(hit(802+490*65536),308);
                for theme in [1,0]{
                    set_theme(theme);
                    render(dc);
                    GdiFlush();
                    fs::write(format!(".build/codex-{theme}.bgra"),std::slice::from_raw_parts(bits as *const u8,906*568*4)).unwrap();
                }
            }
        }
        UI.with_borrow_mut(|v|{v.c=previous_scene.3;v.c.selected=previous_scene.0;v.key=previous_scene.1;v.prefs.codex_windows=previous_scene.2;v.overview=true;});
        render(dc);
        GdiFlush();
        fs::write(
            ".build/overview.bgra",
            std::slice::from_raw_parts(bits as *const u8, 906 * 568 * 4),
        )
        .unwrap();
        UI.with_borrow_mut(|v| v.overview = false);
        UI.with_borrow_mut(|v| {
            v.guard = true;
            v.focused = true;
            v.note = "仅在小窗处于前台时发送媒体指令".to_owned()
        });
        render(dc);
        GdiFlush();
        assert_eq!(hit(342 + 30 * 65536), 39);
        assert_ne!(hit(317 + 232 * 65536), 204);
        fs::write(
            ".build/guard.bgra",
            std::slice::from_raw_parts(bits as *const u8, 906 * 568 * 4),
        )
        .unwrap();
        SelectObject(dc, prev);
        DeleteObject(bmp);
        DeleteDC(dc);
    }
}
#[path = "osd.rs"]
pub(crate) mod osd;

#[test]
fn scaled_controls() {
    unsafe {
        set_dpi(120);
        let (width, height) = (px(906), px(568));
        let dc = CreateCompatibleDC(nil());
        let mut b: BITMAPINFO = zeroed();
        b.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        b.bmiHeader.biWidth = width;
        b.bmiHeader.biHeight = -height;
        b.bmiHeader.biPlanes = 1;
        b.bmiHeader.biBitCount = 32;
        let mut bits = nil();
        let bmp = CreateDIBSection(dc, &b, DIB_RGB_COLORS, &mut bits, nil(), 0);
        assert!(!bmp.is_null());
        let prev = SelectObject(dc, bmp);
        UI.with_borrow_mut(|v| {
            *v = View::default();
            v.c.upgrade();
            v.c.calibrate();
            v.c.direct_upgrade();
            v.c.upgrade_pointer();
            v.c.add_chat();
            v.c.selected = 9;
            v.key = 9;
            v.c.upgrade_author();
            v.battery = Some(80);
            v.online = true;
            v.direct = true;
            v.note = "按住音量键，连续浏览对话".into();
        });
        render(dc);
        GdiFlush();
        for (x, y, id) in [
            (317, 232, 204),
            (67, 405, 109),
            (850, 433, 45),
            (6, 6, 0),
            (565, 42, 461),
        ] {
            let lp = (px(x) + 65536 * px(y)) as isize;
            if id == 45 {
                assert_eq!(hit(logical(lp)), 0)
            } else {
                assert_eq!(hit(logical(lp)), id)
            }
        }
        fs::create_dir_all(".build").unwrap();
        fs::write(
            ".build/zoom125.bgra",
            std::slice::from_raw_parts(bits as *const u8, (width * height * 4) as usize),
        )
        .unwrap();
        let mut strip = vec![0u8; 86 * 6 * 60 * 4];
        for (col, n) in [Some(100), Some(80), Some(79), Some(21), Some(20), Some(5)]
            .into_iter()
            .enumerate()
        {
            UI.with_borrow_mut(|v| v.battery = n);
            render(dc);
            GdiFlush();
            let pixels =
                std::slice::from_raw_parts(bits as *const u8, (width * height * 4) as usize);
            for y in 20..80usize {
                let i = (y * width as usize + 181) * 4;
                let j = ((y - 20) * 6 + col) * 86 * 4;
                strip[j..j + 86 * 4].copy_from_slice(&pixels[i..i + 86 * 4]);
            }
        }
        fs::write(".build/batteries.bgra", strip).unwrap();
        SelectObject(dc, prev);
        DeleteObject(bmp);
        DeleteDC(dc);
        set_dpi(96);
    }
}
