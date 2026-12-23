use super::*;
impl Canvas {
    pub(super) unsafe fn gradient(&self, r: [i32; 4], corner: i32, a: u32, b: u32) {
        let [x, y, w, h] = r;
        let old = SaveDC(self.dc);
        let fill = GetStockObject(DC_BRUSH);
        for i in 0..w {
            let q = (corner as f32 - (i.min(w - 1 - i) as f32 + 0.5)).max(0.);
            let cut = (corner as f32 - ((corner * corner) as f32 - q * q).sqrt()).round() as i32;
            SetDCBrushColor(self.dc, color(mix(a, b, i as f32 / w as f32)));
            FillRect(
                self.dc,
                &RECT {
                    left: x + i,
                    top: y + cut,
                    right: x + i + 1,
                    bottom: y + h - cut,
                },
                fill,
            );
        }
        RestoreDC(self.dc, old);
    }
    pub(super) unsafe fn icon(&self, rect: [i32; 4], s: &str, sz: i32, c: u32) {
        self.label(rect, s, sz, false, c, true)
    }
    pub(super) unsafe fn action(
        &self,
        v: &mut View,
        id: usize,
        r: [i32; 4],
        text: &str,
        icon: &str,
        primary: bool,
    ) {
        let [x, y, w, h] = r;
        let hover = v.hover == id;
        v.hits.push((id, r));
        if primary {
            self.gradient(
                r,
                10,
                if hover { 0x467fff } else { 0x3266ed },
                if hover { 0x8a66ff } else { 0x7048ec },
            );
        } else {
            self.rect(r, 10, if hover { duo(0x99adff, 0x617bf4) } else { LINE });
            self.rect(
                [x + 1, y + 1, w - 2, h - 2],
                9,
                if hover { TINT } else { duo(0xffffff, 0x1c263b) },
            );
        }
        let c = if primary { WHITE } else { INK };
        if icon.is_empty() {
            self.label(r, text, 14, true, c, true);
            return;
        }
        let start = x + (w - 24 - text.chars().count() as i32 * 14) / 2;
        self.icon(
            [start, y, 19, h],
            icon,
            16,
            if primary {
                WHITE
            } else {
                duo(0x4961a7, 0xb2c5ff)
            },
        );
        self.label([start + 24, y, w - 22, h], text, 14, true, c, false);
    }
    pub(super) unsafe fn title_controls(&self, v: &mut View) {
        let sel = v.c.selected;
        let main = if v.mouse {
            "鼠标模式"
        } else if v.blocked && v.c.auto {
            match v.exe.as_str(){"searchhost.exe"|"searchapp.exe"=>"Windows 搜索","startmenuexperiencehost.exe"=>"开始菜单",_=>"未匹配"}
        } else {
            &v.c.scenes[sel].name
        };
        self.txt(234, 13, 180, main, 24, INK, true);
        let status = if v.reconnecting {
            "正在重连".into()
        } else if !v.online {
            "未连接".into()
        } else if v.test {
            "按键检测中".into()
        } else if v.paused {
            "映射暂停".into()
        } else if v.mouse {
            "长按主页退出".into()
        } else if !v.c.auto {
            "已固定场景".into()
        } else if v.blocked {
            "未匹配应用".into()
        } else if v.c.uniform { "统一使用通用控制".into() } else if v.exe.is_empty() {
            "智能模式 · 编辑中".into()
        } else {
            format!("自动匹配  ·  {}", v.exe.trim_end_matches(".exe"))
        };
        let dot = if v.online && !v.paused {
            duo(0x08a978, 0x45e3b6)
        } else {
            0xf2a650
        };
        self.rect([235, 53, 8, 8], 4, dot);
        self.txt(251, 42, 167, &status, 13, SOFT, false);
        self.rect([414,22,159,40],11,WHITE);
        let mode=if !v.c.auto{462}else if v.c.uniform{461}else{35};
        for (i,(id,name)) in [(35,"智能"),(461,"全局"),(462,"关闭")].into_iter().enumerate(){
            let r=[417+i as i32*51,25,51,34];
            v.hits.push((id,r));
            self.rect(r,9,if id==mode{BLUE}else if v.hover==id{TINT}else{WHITE});
            self.label(r,name,14,true,if id==mode{0xffffff}else{INK},true);
        }
        self.action(
            v,
            42,
            [582, 22, 148, 40],
            if v.mouse {
                "退出鼠标模式"
            } else {
                "鼠标模式"
            },
            "@\u{e962}",
            v.mouse,
        );
        self.action(
            v,
            16,
            [741, 22, 142, 40],
            if v.paused {
                "恢复映射"
            } else {
                "暂停映射"
            },
            if v.paused { "@\u{e768}" } else { "@\u{e769}" },
            v.paused,
        );
    }
    pub(super) unsafe fn binding(&self, v: &mut View) {
        let k = v.key;
        let s = v.c.selected;
        let r = [473, 86, 410, 422];
        self.rect(r, 18, LINE);
        self.rect([474, 87, 408, 420], 17, WHITE);
        let title = match k {
            0..=3 => format!("方向键 · {}", KEYS[k]),
            9 | 10 => KEYS[k].to_string(),
            _ => format!("{}键", KEYS[k]),
        };
        let code = v.c.codes[k];
        let info = if code == 0 {
            "未绑定".to_owned()
        } else if v.direct {
            format!("HID   0x{:02X}", code & 255)
        } else {
            format!("VK   0x{code:02X}")
        };
        self.txt(495, 104, 156, &title, 22, INK, true);
        self.txt(496, 131, 135, &info, 12, SOFT, false);
        if v.c.scenes[s].kind == Some(0) {
            let wheel = v.c.scenes[s].keys[0][0] == 20;
            self.btn(
                v,
                41,
                [641, 112, 110, 34],
                if wheel && !v.c.manual_wheel {
                    "智能滚轮"
                } else if wheel {
                    "普通滚轮"
                } else {
                    "方向键翻页"
                },
                TINT,
                BLUE,
            );
        }
        self.btn(
            v,
            14,
            [759, 112, 102, 34],
            if v.learn {
                "取消学习"
            } else {
                "学习按键"
            },
            BG,
            INK,
        );
        self.rect([495, 170, 366, 1], 0, LINE);
        let keys = v.c.mapped(k);
        let repeat = v.direct && matches!(k, 9 | 10) && matches!(keys, [6 | 7 | 20 | 21, 0, 0]);
        let lock = k == 11 && keys == [0; 3] && !v.prefs.disable_lock && v.direct;
        let nav=v.direct && v.c.nav_repeat(k,keys);
        let page_hold=v.direct && v.c.page_hold(k,keys);
        let start = if page_hold {300} else if nav {nav_start(keys[0])} else if keys == [35, 0, 0] {
            340
        } else if lock {
            crate::LOCK_MS as u64
        } else if repeat && keys[0] >= 20 {
            420
        } else if repeat || is_seek(keys) {
            450
        } else {
            gesture_hold(keys)
        };
        let hints = [
            if keys[1] != 0 {
                "松开后判定"
            } else if page_hold {"松开即翻页"} else if keys == [35, 0, 0] || repeat || smart::immediate(k, keys) || is_seek(keys) {
                "按下即触发"
            } else {
                "松开即触发"
            }
            .to_string(),
            format!("{} ms 内", double_ms()),
            format!("{} ms 起", start),
        ];
        for (i, (name, icon, accent)) in [
            ("单击", "@\u{ee01}", duo(0x365cf3, 0x86a9ff)),
            ("双击", "@\u{ee02}", duo(0x8553e0, 0xc39bff)),
            ("长按", "@\u{ee03}", duo(0x087e91, 0x57dbc8)),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 187 + i as i32 * 72;
            let id = 10 + i;
            let hover = v.hover == id;
            let row = [492, y, 372, 62];
            v.hits.push((id, row));
            self.rect(
                row,
                12,
                if hover {
                    accent
                } else {
                    duo(0xe7ecf7, 0x2a3650)
                },
            );
            self.rect(
                [493, y + 1, 370, 60],
                11,
                if hover { TINT } else { duo(0xf6f8fe, 0x1c263b) },
            );
            self.rect(
                [504, y + 13, 36, 36],
                11,
                mix(duo(0xffffff, 0x131d33), accent, 0.16),
            );
            self.icon([504, y + 13, 36, 36], icon, 22, accent);
            self.txt(552, y + 6, 80, name, 15, INK, true);
            self.txt(552, y + 28, 88, &hints[i], 12, SOFT, false);
            let a = keys[i];
            let policy=v.c.scenes[v.c.selected].policy[k][i];
            let custom = if policy==0 && v.c.global[k][i]!=0{format!("全局 · {}",v.c.label(a))}else{v.c.label(a)};
            let text = match (i, a) {
                _ if policy==2=>"已禁用",
                _ if policy==1 || v.c.global[k][i]!=0=>&custom,
                (2,0) if page_hold=>"匀速滚动",
                (2,0) if nav=>match keys[0]{11|12=>"连续翻页",20|21=>"连续滚动",_=>"连续移动"},
                (2,0) if k==8 && !v.prefs.disable_desk=>"快捷面板",
                (0,0) if k==6 && v.prefs.home_task=>"任务视图 (Win+Tab)",
                (0,0) if k==6 && v.prefs.home_codex=>"唤起 Codex",
                (0, _)
                    if k == 11 && v.direct && keys == [0; 3] =>
                {
                    "静音 / 恢复"
                }
                (2, _) if keys == [35, 0, 0] => "按住连续退格",
                (2, _) if lock => "按满 2 秒锁屏",
                (2, _) if repeat => {
                    if keys[0] >= 20 {
                        "连续滚动"
                    } else {
                        "连续调节"
                    }
                }
                (2, _) if is_seek(keys) => {
                    if a == 4 {
                        "连续快退"
                    } else {
                        "连续快进"
                    }
                }
                (_, 0) => "未设置",
                (_, 27) => "打开作者作品",
                (_, 1) => "播放 / 暂停",
                _ => &custom,
            };
            let c = if a == 0 && !repeat { SOFT } else { INK };
            self.label([638, y + 1, 187, 60], text, 14, true, c, true);
            self.icon(
                [830, y + 1, 25, 60],
                "@\u{e76c}",
                13,
                if hover { accent } else { SOFT },
            );
        }
        self.rect([495, 413, 366, 1], 0, LINE);
        self.action(
            v,
            36,
            [492, 440, 112, 40],
            if v.test {
                "结束检测"
            } else {
                "按键检测"
            },
            "@\u{ee04}",
            true,
        );
        self.action(
            v,
            37,
            [611, 440, 107, 40],
            if v.c.scenes[s].apps.contains(&v.exe) {
                "解除关联"
            } else {
                "关联应用"
            },
            "@\u{e71b}",
            false,
        );
        self.btn(v, 33, [723, 440, 60, 40], "清空", WHITE, SOFT);
        for (j, icon) in ["@\u{e7a7}", "@\u{e7a6}"].into_iter().enumerate() {
            let id = 44 + j;
            let r = [786 + j as i32 * 41, 440, 36, 40];
            let ok = v.history[j] && !v.test && !v.learn;
            if ok {
                v.hits.push((id, r))
            }
            self.rect(r, 10, if ok && v.hover == id { TINT } else { BG });
            self.icon(r, icon, 17, if ok { BLUE } else { duo(0x9ca8c2, 0x5c6b8b) });
        }
    }
}

const GROUPS: [&[usize]; 3] = [
    &[0, 22, 2, 3, 4, 5, 11, 12, 13, 14, 30, 31, 36],
    &[1, 15, 16, 17, 6, 7, 8, 9, 25, 10, 32, 33, 37],
    &[18, 19, 20, 21, 23, 24, 26, 27, 28, 29, 34, 35, 38],
];
#[derive(Clone, Copy)]
pub struct Picker {
    pub global:bool,
    pub slot: usize,
    pub recording: bool,
    pub pending: Option<usize>,
    pub action: usize,
}
impl Picker {
    pub fn new(slot: usize, action: usize) -> Self {
        Self {
            slot,global:false,
            action: if action >= ACT.len() { 0 } else { action },
            recording: false,
            pending: None,
        }
    }
    pub fn capturing(&self) -> bool { self.recording || self.pending.is_some() }
    pub fn preview(&mut self, action: usize) {
        if self.recording && (matches!(action,20|21|36..=38) || shortcut(action).is_some()) {
            self.pending = Some(action);
            self.recording = false;
        }
    }
    pub fn navigate(&mut self, key: usize) {
        let Some(mut col) = GROUPS.iter().position(|g| g.contains(&self.action)) else {
            return;
        };
        let list = GROUPS[col];
        let mut row = list.iter().position(|&n| n == self.action).unwrap();
        match key {
            37 => col = (col + 2) % 3,
            39 => col = (col + 1) % 3,
            38 => row = (row + list.len() - 1) % list.len(),
            40 => row = (row + 1) % list.len(),
            _ => return,
        }
        self.action = GROUPS[col][row.min(GROUPS[col].len() - 1)];
    }
}
impl Canvas {
    pub(super) unsafe fn picker(&self, v: &mut View, p: Picker) {
        if p.capturing() {
            let scene = &v.c.scenes[v.c.selected];
            let old=v.c.label(if p.global{v.c.global[v.key][p.slot]}else{scene.keys[v.key][p.slot]});
            self.txt(240,20,220,"录制映射",23,INK,true);
            self.txt(241,53,624,&format!("{}   /   仅在本窗口录制一组操作，按 Esc 取消",if p.global{"全局"}else{&scene.name}),14,SOFT,false);
            self.rect([238,102,641,347],19,WHITE);
            self.txt(263,122,278,"目标按键",14,SOFT,true);
            self.txt(263,160,270,&format!("{}键",KEYS[v.key]),21,INK,true);
            self.rect([736,143,114,41],12,TINT);
            self.label([736,143,114,41],["单击","双击","长按"][p.slot],16,true,BLUE,true);
            self.rect([263,211,590,1],0,LINE);
            self.txt(264,226,584,&format!("当前映射    {old}"),14,SOFT,false);
            let zone = [264,273,588,148];
            self.rect(zone,15,TINT);
            if let Some(action)=p.pending {
                self.label([270,296,576,46],&action_name(action),24,true,BLUE,true);
                self.label([270,355,576,30],"已录制  ·  确认目标和操作后保存",14,false,SOFT,true);
                self.action(v,451,[555,474,144,44],"重新录制","",false);
                self.action(v,453,[711,474,166,44],"保存映射","@\u{e73e}",true);
            } else {
                v.hits.push((454,zone));
                self.label([270,290,576,40],"按下键盘快捷键，或在此处操作鼠标",18,true,BLUE,true);
                self.label([270,341,576,28],"支持 Ctrl / Alt / Shift 组合键、单键",14,false,INK,true);
                self.label([270,373,576,28],"鼠标左键、右键、中键、滚轮上滑或下滑",14,false,SOFT,true);
            }
            self.action(v,450,[239,474,120,44],"取消","",false);
            return;
        }
        self.txt(
            234,
            11,
            470,
            &format!("{}  ·  {}", KEYS[v.key], ["单击", "双击", "长按"][p.slot]),
            22,
            INK,
            true,
        );
        let old=if p.global{v.c.global[v.key][p.slot]}else{v.c.scenes[v.c.selected].keys[v.key][p.slot]};
        self.txt(235,42,238,&format!("当前 · {}",v.c.label(old)),13,SOFT,false);
        self.btn(v,455,[461,20,108,40],"启动应用",TINT,BLUE);
        self.btn(v,456,[576,20,108,40],"组合操作",TINT,BLUE);
        self.btn(v,451,[691,20,108,40],"录制映射",TINT,BLUE);
        self.btn(v,450,[806,20,75,40],"返回",TINT,BLUE);
        for (col, group) in GROUPS.iter().enumerate() {
            let x = 232 + col as i32 * 221;
            let accent = [
                duo(0x395bde, 0x92b0ff),
                duo(0x8453d6, 0xc29aff),
                duo(0x007d78, 0x69e3cc),
            ][col];
            self.rect([x, 86, 210, 426], 15, WHITE);
            self.rect([x + 15, 104, 4, 16], 2, accent);
            self.txt(
                x + 29,
                97,
                157,
                ["按键与导航", "播放与音量", "场景与工具"][col],
                15,
                accent,
                true,
            );
            for (row, &idx) in group.iter().enumerate() {
                if (p.global && !matches!(idx,0..=17|20..=26|36..=38)) || (idx == 35 && (v.key != 7 || p.slot != 0))
                    || (idx == 29 && (v.key != 5 || p.slot != 0))
                    || idx == 28 && (v.key != 5 || p.slot != 2)
                {
                    continue;
                }
                let y = 130 + row as i32 * 29;
                let r = [x + 9, y, 192, 29];
                let id = 400 + idx;
                v.hits.push((id, r));
                if p.action == idx {
                    self.gradient(r, 8, 0x3169ee, 0x7046e8)
                } else if v.hover == id {
                    self.rect(r, 8, TINT)
                }
                let c = if p.action == idx { WHITE } else { INK };
                self.label(
                    [x + 19, y, 162, 29],
                    if idx == 0 {
                        "不设置动作"
                    } else {
                        ACT[idx]
                    },
                    13,
                    idx == old,
                    c,
                    false,
                );
                if idx == old {
                    self.icon([x + 178, y, 20, 29], "@\u{e73e}", 14, c);
                }
            }
        }
        self.btn(v,457,[232,519,165,36],if p.global{"编辑范围 · 全局"}else{"编辑范围 · 当前场景"},TINT,BLUE);
        if p.global {
            self.txt(407,528,476,"仅覆盖继承全局的手势 · 选择不追加动作可取消全局设置",13,SOFT,false);
        } else {
            let policy=v.c.scenes[v.c.selected].policy[v.key][p.slot];
            for (j,text) in ["继承全局","仅用本场景","禁用手势"].iter().enumerate(){
                let active=policy as usize==j;
                self.btn(v,458+j,[407+j as i32*158,519,150,36],text,if active{BLUE}else{TINT},if active{WHITE}else{BLUE});
            }
        }
    }
}
#[test]
fn all_actions() {
    let mut a: Vec<_> = GROUPS.into_iter().flatten().copied().collect();
    a.sort();
    assert_eq!(a, (0..ACT.len()).collect::<Vec<_>>());
    let mut p = Picker::new(0, 14);
    p.navigate(37);
    assert_eq!(p.action, 29);
    p.navigate(40);
    assert_eq!(p.action, 34);
    p.navigate(40);
    assert_eq!(p.action, 35);
    p.navigate(40);
    assert_eq!(p.action, 38);
    p.navigate(40);
    assert_eq!(p.action, 18);
}

impl Canvas {
    pub(super) unsafe fn setting_badge(&self, y: i32, icon: &str) {
        self.rect([258, y + 12, 36, 36], 11, TINT);
        self.icon([258, y + 12, 36, 36], icon, 18, BLUE);
    }
    pub(super) unsafe fn switch(&self, v: &View, id: usize, y: i32, on: bool) {
        let c = match (on, v.hover == id) {
            (true, true) => 0x7086ff,
            (true, false) => BLUE,
            (false, true) => 0x7586a9,
            (false, false) => duo(0xa0abc0, 0x4a5775),
        };
        self.rect([804, y + 17, 49, 26], 13, c);
        self.rect([if on { 830 } else { 807 }, y + 20, 20, 20], 10, 0xfefefe);
    }
}

#[test]
fn recording_requires_explicit_confirmation() {
    let mut p = Picker::new(2, 7);
    p.recording = true;
    p.preview(0x1010);
    assert!(p.pending.is_none());
    p.preview(0x1554);
    assert_eq!(p.pending, Some(0x1554));
    assert!(!p.recording);
    p.preview(20);
    assert_eq!(p.pending, Some(0x1554));
    for action in [20,21,36,37,38] {
        p.recording = true;
        p.preview(action);
        assert_eq!(p.pending,Some(action));
    }
}
