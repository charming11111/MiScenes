use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};
use windows_sys::Win32::Storage::FileSystem::*;
pub const KEYS: [&str; 12] = [
    "上",
    "下",
    "左",
    "右",
    "确定",
    "话筒",
    "主页",
    "返回",
    "菜单",
    "音量 +",
    "音量 −",
    "电源",
];
pub const ACT: [&str; 39] = [
    "不追加动作",
    "播放 / 暂停（空格）",
    "上一条（↑）",
    "下一条（↓）",
    "快退（←）",
    "快进（→）",
    "系统音量 +",
    "系统音量 −",
    "静音",
    "全屏（F）",
    "退出（Esc）",
    "上翻页",
    "下翻页",
    "网页后退",
    "网页前进",
    "媒体播放 / 暂停",
    "上一首",
    "下一首",
    "下一个场景",
    "上一个场景",
    "滚轮向上",
    "滚轮向下",
    "确认（Enter）",
    "浏览器全屏（F11）",
    "播放器全屏（Alt + Enter）",
    "智能全屏",
    "切换鼠标模式",
    "打开作者作品（抖音）",
    "按住听写（Codex）",
    "确认发送（听写后）",
    "左栏上一项",
    "左栏下一项",
    "显示或隐藏侧栏",
    "下一待处理对话",
    "打开入口或切换项目",
    "听写退格（按住连删）",
    "鼠标左键",
    "鼠标右键",
    "鼠标中键",
];
pub const VK: [u16; 39] = [
    0, 32, 38, 40, 37, 39, 175, 174, 173, 70, 27, 33, 34, 166, 167, 179, 177, 176, 0, 0, 0, 0, 13,
    122, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Scene {
    // 0 preserves global-first behavior, 1 local only, 2 disabled.
    #[serde(default)]
    pub policy: [[u8;3];12],
    #[serde(default)]
    pub kind: Option<usize>,
    #[serde(default)]
    pub apps: Vec<String>,
    pub name: String,
    pub keys: [[usize; 3]; 12],
}
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Config {
    #[serde(default)]
    pub universal: crate::universal::Rules,
    #[serde(default)]
    pub global:[[usize;3];12],
    #[serde(default)]
    pub flows:std::collections::BTreeMap<usize,crate::flows::Flow>,
    #[serde(default)]
    pub auto: bool,
    #[serde(default)]
    pub uniform: bool,
    #[serde(default)]
    pub smart_ready: bool,
    #[serde(default)]
    pub tencent_ready: bool,
    #[serde(default)]
    pub messenger_ready: bool,
    #[serde(default)]
    pub calibrated: bool,
    #[serde(default)]
    pub fullscreen_added: bool,
    #[serde(default)]
    pub direct_ready: bool,
    #[serde(default)]
    pub pointer_ready: bool,
    #[serde(default)]
    pub author_menu_ready: bool,
    #[serde(default)]
    pub manual_wheel: bool,
    #[serde(default)]
    pub chat_ready: bool,
    #[serde(default)]
    pub confirm_voice_ready: bool,
    #[serde(default)]
    pub erase_voice_ready: bool,
    #[serde(default)]
    pub chat_media_ready: bool,
    #[serde(default)]
    pub chat_play_ready: bool,
    #[serde(default)]
    pub chat_nav: bool,
    #[serde(default)]
    pub folder_nav: bool,
    #[serde(default)]
    pub distinct_keys: bool,
    pub selected: usize,
    pub scenes: Vec<Scene>,
    pub codes: [u16; 12],
}
impl Default for Config {
    fn default() -> Self {
        let mut keys = [[0; 3]; 12];
        keys[5] = [8, 19, 18];
        keys[4] = [1, 9, 0];
        let video = Scene { policy: Default::default(),
            kind: None,
            apps: vec![],
            name: "抖音".into(),
            keys,
        };
        keys[4] = [12, 11, 23];
        keys[2][2] = 13;
        keys[3][2] = 14;
        let web = Scene { policy: Default::default(),
            kind: None,
            apps: vec![],
            name: "网页阅读".into(),
            keys,
        };
        keys[4] = [15, 9, 0];
        keys[2][2] = 16;
        keys[3][2] = 17;
        keys[5] = [8, 19, 18];
        let media = Scene { policy: Default::default(),
            kind: None,
            apps: vec![],
            name: "影音播放".into(),
            keys,
        };
        Self {
            fullscreen_added: true,
            direct_ready: false,
            pointer_ready: false,
            author_menu_ready: false,
            manual_wheel: false,
            chat_ready: false,
            confirm_voice_ready: false,
            erase_voice_ready: false,
            chat_media_ready: false,
            chat_play_ready: false,
            chat_nav: false,
            folder_nav: false,
            distinct_keys: false,
            auto: true,
            uniform: false,
            smart_ready: false,
            tencent_ready: false,
            messenger_ready: false,
            calibrated: false,
            selected: 0,
            universal:Default::default(),global:Default::default(),flows:Default::default(),
            scenes: vec![video, Self::fullscreen(), web, media],
            codes: [38, 40, 37, 39, 13, 93, 36, 166, 0, 175, 174, 95],
        }
    }
}
impl Config {
    pub fn fullscreen() -> Scene {
        let mut keys = [[0; 3]; 12];
        keys[4] = [1, 9, 10];
        keys[5] = [8, 19, 18];
        keys[7] = [10, 0, 0];
        keys[2][2] = 16;
        keys[3][2] = 17;
        Scene { policy: Default::default(),
            kind: None,
            apps: vec![],
            name: "视频全屏".into(),
            keys,
        }
    }
    pub fn valid(&self) -> bool {
        self.selected < self.scenes.len()
            && self.flows.len()<=1476 && self.flows.iter().all(|(id,f)| (crate::flows::BASE..crate::flows::BASE+2048).contains(id)&&f.valid())
            && self.global.iter().flatten().all(|&a| a==0 || self.flows.contains_key(&a) || shortcut(a).is_some() || matches!(a,1..=17|20..=26|36..=38))
            && self.universal.valid() && self.scenes.len() <= 43
            && self.scenes.iter().enumerate().all(|(i, s)| {
                s.policy.iter().flatten().all(|v|*v<=2) && !s.name.trim().is_empty()
                    && s.name.chars().count() <= 24
                    && !s.name.chars().any(char::is_control)
                    && !self.scenes[..i].iter().any(|a| a.name == s.name)
                    && s.keys
                        .iter()
                        .flatten()
                        .all(|&a| a < ACT.len() || shortcut(a).is_some() || self.flows.contains_key(&a))
            })
            && self
                .codes
                .iter()
                .enumerate()
                .all(|(i, &v)| v == 0 || !self.codes[..i].contains(&v))
    }
    pub fn can_delete(&self, index: usize) -> bool {
        self.scenes.len() > 1 && self.scenes.get(index).is_some_and(|s| s.kind.is_none())
    }
    pub fn remove_custom(&mut self, index: usize) {
        if !self.can_delete(index) { return; }
        self.scenes.remove(index);
        if self.selected > index { self.selected -= 1; }
        self.selected = self.selected.min(self.scenes.len() - 1);
    }
    pub fn choose_scene(&mut self, index: usize) {
        if index < self.scenes.len() { self.selected = index; }
    }
    pub fn add_scene(&mut self, name: String, copy_keys: bool) {
        let keys = if copy_keys { self.scenes[self.selected].keys } else { [[0; 3]; 12] };
        self.scenes.push(Scene { policy: if copy_keys {self.scenes[self.selected].policy} else {Default::default()}, name, kind: None, apps: vec![], keys });
        self.selected = self.scenes.len() - 1;
    }
    pub fn cycle(&mut self, forward: bool) {
        let n = self.scenes.len();
        self.selected = (self.selected + if forward { 1 } else { n - 1 }) % n;
    }
    pub fn save(&self, p: &Path) -> io::Result<()> {
        if !self.valid() {
            return Err(io::Error::other(
                "请使用唯一的场景名称（1–24 字），最多 40 个场景",
            ));
        }
        if serde_json::to_vec_pretty(self)?.len()>1024*1024{return Err(io::Error::other("映射超过 1 MB"));}
        save_json(self, p)
    }
}
pub fn save_json<T: Serialize>(value: &T, p: &Path) -> io::Result<()> {
    let tmp = p.with_extension("json.tmp");
    fs::write(&tmp, serde_json::to_vec_pretty(value)?)?;
    let w = |v: &Path| v.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
    use std::os::windows::ffi::OsStrExt;
    if unsafe {
        MoveFileExW(
            w(&tmp).as_ptr(),
            w(p).as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
pub fn remote(path: &str) -> bool {
    let s = path.to_ascii_uppercase();
    s.contains("VID&012717_PID&32B8") || s.contains("VID_2717&PID_32B8")
}
#[derive(Default, Clone, Copy)]
pub struct Gesture {
    pub voice_followup: bool,
    down: Option<u64>,
    pending: Option<u64>,
    held: bool,
    repeat_at: Option<u64>,
}
pub fn nav_start(action:usize)->u64{match action{11|12=>450,20|21=>380,_=>300}}
pub fn repeat_wheel(a:[usize;3])->bool {
    matches!(a,[20,0,20]|[21,0,21])
}
impl Config {
    pub fn page_hold(&self,k:usize,keys:[usize;3])->bool {
        k<2 && matches!(self.scenes[self.selected].kind,Some(2|7))
            && keys==[11+k,0,0] && self.nav_repeat(k,keys)
    }
    pub fn nav_repeat(&self,k:usize,keys:[usize;3])->bool{
        if k>=4 || !matches!(keys,[2..=5|11|12|20|21,0,0]) {return false;}
        let scene=&self.scenes[self.selected];
        if scene.policy[k][2]!=0{return false;}
        match scene.kind{
            Some(0|1|3|4|6|8|9)=>false,
            Some(5)=>matches!(keys[0],2|3),
            _=>true,
        }
    }
}
impl Gesture {
    pub fn page_input(&mut self,t:u64,edge:Option<bool>,k:usize)->Option<usize> {
        match edge {
            Some(true) if self.down.is_none() => {
                self.down=Some(t);
                self.repeat_at=Some(t+300);
            }
            Some(false) => {
                let tap=self.down.is_some_and(|d|t.saturating_sub(d)<1000) && !self.held;
                *self=Self::default();
                return tap.then_some(11+k);
            }
            None if self.repeat_at.is_some_and(|at|t>=at) => {
                if t.saturating_sub(self.down?)>=15000 {*self=Self::default();return None;}
                self.held=true;
                self.repeat_at=Some(t+staged_ms(t.saturating_sub(self.down?),[65,55,45,35]));
                return Some(2+k);
            }
            _=>{}
        }
        None
    }
    pub fn video_input(&mut self,t:u64,edge:Option<bool>,k:usize)->Option<usize>{
        self.nav_input(t,edge,20+k).map(|a|if edge==Some(true){2+k}else{a})
    }
    pub fn nav_input(&mut self,t:u64,edge:Option<bool>,action:usize)->Option<usize>{
        match edge{
            Some(false)=>*self=Self::default(),
            Some(true) if self.down.is_none()=>{
                self.down=Some(t);
                self.repeat_at=Some(t+nav_start(action));
                return Some(action);
            }
            None if self.repeat_at.is_some_and(|at| t>=at)=>{
                let elapsed=t.saturating_sub(self.down?);
                if elapsed>=15000{*self=Self::default();return None;}
                self.held=true;
                let gap=match action{
                    11|12=>staged_ms(elapsed,[370,300,230,180]),
                    20|21=>staged_ms(elapsed,[115,90,65,45]),
                    _ if elapsed<700=>repeat_ms(105),
                    _=>staged_ms(elapsed,[75,60,48,35]),
                };
                self.repeat_at=Some(t+gap);
                return Some(action);
            }
            _=>{}
        }
        None
    }
    pub fn input(
        &mut self,
        t: u64,
        edge: Option<bool>,
        a: [usize; 3],
        volume: bool,
    ) -> Option<usize> {
        self.input_with_acceleration(t,edge,a,volume,false)
    }
    pub fn input_with_acceleration(&mut self,t:u64,edge:Option<bool>,a:[usize;3],volume:bool,accelerate:bool)->Option<usize>{
        if matches!(a, [2..=5 | 30 | 31, 0, 0]) {
            match edge {
                Some(false) => *self = Self::default(),
                Some(true) if self.down.is_none() => {
                    self.down = Some(t);
                    self.repeat_at = Some(t + 300);
                    return Some(a[0]);
                }
                None if self.repeat_at.is_some_and(|at| t >= at) => {
                    let elapsed = t.saturating_sub(self.down?);
                    if elapsed >= 15000 {
                        *self = Self::default();
                        return None;
                    }
                    self.repeat_at = Some(t + if elapsed<650 {repeat_ms(90)} else {staged_ms(elapsed,[60,52,44,35])});
                    return Some(a[0]);
                }
                _ => {}
            }
            return None;
        }
        if is_seek(a) {
            if edge == Some(false) && self.held {
                *self = Self::default();
                return None;
            }
            if edge == Some(true) && self.down.is_none() {
                self.repeat_at = Some(t + 450);
                if a[1] == 0 {
                    self.down = Some(t);
                    self.held = true;
                    return Some(a[0]);
                }
            }
            if let Some(start) = self.down {
                if t - start >= 6000 {
                    *self = Self::default();
                    return None;
                }
                if edge.is_none() && self.repeat_at.is_some_and(|n| t >= n) {
                    self.pending = None;
                    self.held = true;
                    let gaps=if accelerate {[240,175,125,90]} else {[300,235,170,125]};
                    let gap=staged_ms(t.saturating_sub(start),gaps).max(90);
                    self.repeat_at=Some(t+gap);
                    return Some(a[0]);
                }
            }
            return self.step(t, edge, a);
        }
        let volume = volume || repeat_wheel(a);
        let scroll = matches!(a, [20 | 21, 0, 0]) || repeat_wheel(a);
        if !volume || !(scroll || matches!(a, [6 | 7, 0, 0])) {
            return self.step(t, edge, a);
        }
        match edge {
            Some(true) if self.down.is_none() => {
                self.down = Some(t);
                self.repeat_at = Some(t + if scroll { 420 } else { 450 });
                return Some(a[0]);
            }
            Some(false) => *self = Self::default(),
            None if self.repeat_at.is_some_and(|next| t >= next) => {
                if self
                    .down
                    .is_some_and(|start| t - start >= if scroll { 4000 } else { 1800 })
                {
                    *self = Self::default();
                    return None;
                }
                self.repeat_at = Some(t + if scroll {staged_ms(t.saturating_sub(self.down?),[125,95,70,45])} else {repeat_ms(165)});
                return Some(a[0]);
            }
            _ => {}
        }
        None
    }

    pub fn step(&mut self, t: u64, edge: Option<bool>, a: [usize; 3]) -> Option<usize> {
        let mut out = None;
        if let Some(start) = self.down {
            if !self.held
                && a[2] != 0
                && t - start
                    >= if self.voice_followup && a == [29, 0, 28] {
                        350
                    } else {
                        gesture_hold(a)
                    }
            {
                self.held = true;
                self.pending = None;
                out = Some(a[2]);
            }
        } else if self.pending.is_some_and(|x| t - x >= if a==[1,25,0] && double_ms()==300 {420}else{double_ms()}) {
            self.pending = None;
            out = Some(a[0]);
        }
        match edge {
            Some(true) if self.down.is_none() => {
                self.down = Some(t);
                self.held = false;
            }
            Some(false) if self.down.take().is_some() && !self.held => {
                if a[1] == 0 {
                    out = Some(a[0]);
                } else if self.pending.take().is_some() {
                    out = Some(a[1]);
                } else {
                    self.pending = Some(t);
                }
            }
            _ => {}
        }
        out.filter(|&a| a != 0)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn page_or_scroll() {
        for k in 0..2 {
            let mut g=Gesture::default();
            assert_eq!(g.page_input(0,Some(true),k),None);
            assert_eq!(g.page_input(230,Some(false),k),Some(11+k));
            assert_eq!(g.page_input(500,Some(true),k),None);
            assert_eq!(g.page_input(799,None,k),None);
            assert_eq!(g.page_input(800,None,k),Some(2+k));
            assert_eq!(g.page_input(840,None,k),None);
            assert_eq!(g.page_input(920,None,k),Some(2+k));
            assert_eq!(g.page_input(950,Some(false),k),None);
            assert_eq!(g.page_input(1500,None,k),None);
            assert_eq!(g.page_input(1600,Some(false),k),None);
            assert_eq!(g.page_input(2000,Some(true),k),None);
            assert_eq!(g.page_input(2300,Some(false),k),Some(11+k));
        }
    }
    #[test]
    fn navigation_repeat_matrix() {
        let mut c=Config::default();
        c.selected=0;
        for (kind,key,expected) in [(2,11,true),(7,12,true),(10,2,true),(11,3,true),(12,5,true),(0,21,false),(6,12,false),(8,4,false),(9,2,false)] {
            c.scenes[0].kind=Some(kind);
            assert_eq!(c.nav_repeat(1,[key,0,0]),expected);
        }
        c.scenes[0].kind=Some(2);
        for keys in [[11,0,3],[11,3,0],[16,0,0]] {assert!(!c.nav_repeat(1,keys));}
        for p in [1,2] {
            c.scenes[0].policy[1][2]=p;
            assert!(!c.nav_repeat(1,[11,0,0]));
        }
    }
    #[test]
    fn navigation_release_and_timeout() {
        for key in [2,3,4,5,11,12,20,21] {
            let mut g=Gesture::default();
            let first=nav_start(key);
            assert_eq!(g.nav_input(0,Some(true),key),Some(key));
            assert_eq!(g.nav_input(1,Some(true),key),None);
            assert_eq!(g.nav_input(first-1,None,key),None);
            assert_eq!(g.nav_input(first,None,key),Some(key));
            assert_eq!(g.nav_input(first+1,Some(false),key),None);
            assert_eq!(g.nav_input(2000,None,key),None);
            assert_eq!(g.nav_input(3000,Some(true),key),Some(key));
            assert_eq!(g.nav_input(18000,None,key),None);
            assert!(g.down.is_none());
        }
    }
    #[test]
    fn clicks() {
        let a = [8, 19, 18];
        let mut g = Gesture::default();
        for (t, e, want) in [
            (0, Some(true), None),
            (20, Some(false), None),
            (320, None, Some(8)),
            (400, Some(true), None),
            (420, Some(false), None),
            (500, Some(true), None),
            (550, Some(false), Some(19)),
            (800, Some(true), None),
            (880, Some(true), None),
            (1400, None, Some(18)),
            (1500, Some(false), None),
            (2000, None, None),
        ] {
            assert_eq!(g.step(t, e, a), want);
        }
    }
    #[test]
    fn profiles() {
        let mut c = Config::default();
        c.cycle(false);
        assert_eq!(c.selected, 3);
        c.cycle(true);
        assert_eq!(c.selected, 0);
        let p = std::env::temp_dir().join(format!("miscenes-{}.json", std::process::id()));
        c.save(&p).unwrap();
        c.selected = 1;
        c.save(&p).unwrap();
        assert_eq!(
            serde_json::from_slice::<Config>(&fs::read(&p).unwrap()).unwrap(),
            c
        );
        c.scenes[1].name = "抖音".into();
        assert!(c.save(&p).is_err());
        fs::remove_file(p).unwrap();
    }
    #[test]
    fn fullscreen_actions() {
        let c = Config::default();
        assert_eq!(c.scenes[1].keys[4], [1, 9, 10]);
        let mut g = Gesture::default();
        let a = c.scenes[1].keys[4];
        assert_eq!(g.step(10, Some(true), a), None);
        assert_eq!(g.step(610, None, a), Some(10));
        assert_eq!(g.step(611, Some(false), a), None);
        assert_eq!(VK[a[1]], 70);
    }
    #[test]
    fn filter() {
        assert!(remote("HID#DEV_VID&012717_PID&32B8_REV&0004"));
        assert!(!remote("HID#VID_1234&PID_32B8"));
    }
}
impl Gesture {
    pub fn busy(&self) -> bool {
        self.down.is_some() || self.pending.is_some()
    }
}

thread_local! {static TIMING:std::cell::Cell<[usize;3]>=const{std::cell::Cell::new([0;3])};}
pub fn set_timing(double: usize, hold: usize, repeat: usize) {
    TIMING.set([double, hold, repeat]);
}
pub fn double_ms() -> u64 {
    [300, 220, 400][TIMING.get()[0]]
}
pub fn gesture_hold(a: [usize; 3]) -> u64 {
    if a[2] == 28 || a[2] == crate::TYPE_START {
        150
    } else {
        hold_ms()
    }
}
#[test]
fn voice_followup_timing() {
    for duration in [100, 247, 262, 310, 349] {
        let mut g = Gesture {
            voice_followup: true,
            ..Default::default()
        };
        let a = [29, 0, 28];
        assert_eq!(g.input(0, Some(true), a, false), None);
        assert_eq!(g.input(duration - 1, None, a, false), None);
        assert_eq!(g.input(duration, Some(false), a, false), Some(29));
        assert_eq!(g.input(600, Some(true), a, false), None);
        assert_eq!(g.input(950, None, a, false), Some(28));
        assert_eq!(g.input(1500, Some(false), a, false), None);
    }
}
#[test]
fn voice_timing() {
    let mut g = Gesture::default();
    let a = [29, 0, 28];
    assert_eq!(g.step(0, Some(true), a), None);
    assert_eq!(g.step(149, None, a), None);
    assert_eq!(g.step(150, None, a), Some(28));
    assert_eq!(g.step(900, Some(false), a), None);
    assert_eq!(g.step(1100, Some(true), a), None);
    assert_eq!(g.step(1200, Some(false), a), Some(29));
    assert_eq!(gesture_hold([0, 0, 26]), 600);
}
pub fn hold_ms() -> u64 {
    [600, 480, 800][TIMING.get()[1]]
}
// Choose a bounded interval from the current press only. Never replay missed ticks.
pub fn staged_ms(elapsed:u64, gaps:[u64;4])->u64 {
    let stage=match elapsed {0..=999=>0,1000..=1799=>1,1800..=2799=>2,_=>3};
    repeat_ms(gaps[stage]).max(35)
}
pub fn repeat_ms(base: u64) -> u64 {
    base * [100, 75, 130][TIMING.get()[2]] / 100
}
pub fn safe_keys(i: usize) -> [usize; 3] {
    match i {
        4 => [15, 17, 16],
        8 => [6, 7, 8],
        9 => [6, 0, 0],
        10 => [7, 0, 0],
        5 => [0, 0, 8],
        _ => [0; 3],
    }
}
impl Config {
    pub fn calibrate(&mut self) {
        if self.calibrated {
            return;
        }
        self.calibrated = true;
        if self.codes[4] == 13 && self.codes[3] == 39 {
            self.codes[3] = 0;
            self.codes[4] = 39;
        }
        if self.codes[8] == 0 && !self.codes.contains(&234) {
            self.codes[8] = 234;
            for s in &mut self.scenes {
                if s.keys[8] == [0; 3] {
                    s.keys[8] = safe_keys(8);
                }
            }
        }
        self.auto = true;
    }
}
#[test]
fn calibrate_real_remote() {
    let mut c = Config::default();
    c.upgrade();
    c.calibrate();
    assert!(c.valid());
    assert_eq!(c.codes[4], 39);
    assert_eq!(c.codes[8], 234);
    let mut g = Gesture::default();
    let keys = safe_keys(8);
    assert_eq!(g.step(0, Some(true), keys), None);
    assert_eq!(g.step(140, Some(false), keys), None);
    assert_eq!(g.step(388, Some(true), keys), None);
    assert_eq!(g.step(598, Some(false), keys), Some(7));
    c.codes[4] = 66;
    c.calibrate();
    assert_eq!(c.codes[4], 66);
}

#[test]
fn volume_hold() {
    let mut g = Gesture::default();
    let a = [6, 0, 0];
    assert_eq!(g.input(0, Some(true), a, true), Some(6));
    assert_eq!(g.input(400, None, a, true), None);
    assert_eq!(g.input(450, None, a, true), Some(6));
    assert_eq!(g.input(460, None, a, true), None);
    assert_eq!(g.input(470, Some(false), a, true), None);
    assert!(!g.busy());
    g.input(500, Some(true), a, true);
    assert_eq!(g.input(2300, None, a, true), None);
    assert!(!g.busy());
    assert_eq!(g.input(3000, Some(true), [6, 0, 8], true), None);
    assert_eq!(g.input(3601, None, [6, 0, 8], true), Some(8));
}

pub fn is_seek(a: [usize; 3]) -> bool {
    matches!(a[0], 4 | 5) && a[0] == a[2]
}
#[test]
fn sidebar_hold() {
    for key in [30, 31] {
        let mut g = Gesture::default();
        let a = [key, 0, 0];
        assert_eq!(g.input(0, Some(true), a, false), Some(key));
        assert_eq!(g.input(100, Some(false), a, false), None);
        assert!(!g.busy());
        assert_eq!(g.input(500, None, a, false), None);
        assert_eq!(g.input(600, Some(true), a, false), Some(key));
        assert_eq!(g.input(899, None, a, false), None);
        for t in [900, 1020, 1140, 1260, 1335, 1410, 1485] {
            assert_eq!(g.input(t, None, a, false), Some(key));
            assert_eq!(g.input(t + 1, None, a, false), None);
        }
        assert_eq!(g.input(2230, Some(false), a, false), None);
        assert_eq!(g.input(3000, None, a, false), None);
        assert!(!g.busy());
        assert_eq!(g.input(3100, Some(true), a, false), Some(key));
        assert_eq!(g.input(18100, None, a, false), None);
        assert!(!g.busy());
    }
}
#[test]
fn seek_hold() {
    for a in [[4, 0, 4], [5, 0, 5], [4, 16, 4], [5, 17, 5]] {
        let mut g = Gesture::default();
        assert_eq!(
            g.input(0, Some(true), a, false),
            (a[1] == 0).then_some(a[0])
        );
        assert_eq!(g.input(449, None, a, false), None);
        assert_eq!(g.input(450, None, a, false), Some(a[0]));
        assert_eq!(g.input(749, None, a, false), None);
        assert_eq!(g.input(750, None, a, false), Some(a[0]));
        assert_eq!(g.input(800, Some(false), a, false), None);
        assert_eq!(g.input(1200, None, a, false), None);
        assert!(!g.busy());
        g.input(1300, Some(true), a, false);
        g.input(1400, Some(false), a, false);
        if a[1] != 0 {
            g.input(1500, Some(true), a, false);
            assert_eq!(g.input(1550, Some(false), a, false), Some(a[1]));
        }
        assert!(!g.busy());
        g.input(2000, Some(true), a, false);
        assert_eq!(g.input(8000, None, a, false), None);
        assert!(!g.busy());
    }
}

#[test]
fn tuned_response() {
    for (index, double, hold, repeat) in
        [(0, 300, 600, 300), (1, 220, 480, 225), (2, 400, 800, 390)]
    {
        set_timing(index, index, index);
        let mut g = Gesture::default();
        let a = [8, 19, 18];
        assert_eq!(g.step(0, Some(true), a), None);
        assert_eq!(g.step(50, Some(false), a), None);
        assert_eq!(g.step(49 + double, None, a), None);
        assert_eq!(g.step(50 + double, None, a), Some(8));
        assert_eq!(g.step(500, Some(true), a), None);
        assert_eq!(g.step(500 + hold, None, a), Some(18));
        assert_eq!(g.step(501 + hold, Some(false), a), None);
        assert_eq!(repeat_ms(300), repeat);
        let mut g = Gesture::default();
        assert_eq!(g.input(0, Some(true), [5, 0, 5], false), Some(5));
        assert_eq!(g.input(450, None, [5, 0, 5], false), Some(5));
        assert_eq!(g.input(449 + repeat, None, [5, 0, 5], false), None);
        assert_eq!(g.input(450 + repeat, None, [5, 0, 5], false), Some(5));
        assert_eq!(g.input(451 + repeat, Some(false), [5, 0, 5], false), None);
        assert!(!g.busy());
    }
    set_timing(0, 0, 0);
}
// 0x1MKK: Ctrl/Alt/Shift mask + virtual key. Other values remain preset IDs.
pub fn shortcut(a: usize) -> Option<Vec<u16>> {
    if a==0x1853 {return Some(vec![91,83])}
    if !(0x1000..=0x17ff).contains(&a) {
        return None;
    }
    let vk = (a & 255) as u16;
    if !matches!(vk,8|9|13|27|32..=40|45|46|48..=57|65..=90|96..=107|109..=123|186..=192|219..=222) {
        return None;
    }
    let mut keys = Vec::new();
    for (mask, k) in [(256, 17), (512, 18), (1024, 16)] {
        if a & mask != 0 {
            keys.push(k);
        }
    }
    keys.push(vk);
    Some(keys)
}
pub fn action_name(a: usize) -> String {
    if let Some(name) = ACT.get(a) {
        return name.to_string();
    }
    let Some(keys) = shortcut(a) else {
        return "未设置".into();
    };
    keys.into_iter()
        .map(|k| {
            match k {
                91 => "Win",
                8 => "Backspace",
                9 => "Tab",
                13 => "Enter",
                16 => "Shift",
                17 => "Ctrl",
                18 => "Alt",
                27 => "Esc",
                32 => "Space",
                33 => "PgUp",
                34 => "PgDn",
                35 => "End",
                36 => "Home",
                37 => "←",
                38 => "↑",
                39 => "→",
                40 => "↓",
                45 => "Ins",
                46 => "Del",
                48..=57 | 65..=90 => return (k as u8 as char).to_string(),
                96..=105 => return format!("Num{}", k - 96),
                106 => "Num*",
                107 => "Num+",
                109 => "Num-",
                110 => "Num.",
                111 => "Num/",
                112..=123 => return format!("F{}", k - 111),
                186 => ";",
                187 => "=",
                188 => ",",
                189 => "-",
                190 => ".",
                191 => "/",
                192 => "`",
                219 => "[",
                220 => "\\",
                221 => "]",
                222 => "'",
                _ => "?",
            }
            .to_string()
        })
        .collect::<Vec<_>>()
        .join("+")
}
#[test]
fn deletion_protects_builtin_even_after_rename() {
    let mut c = Config::default();
    c.upgrade();
    for i in 0..c.scenes.len() {
        c.selected = i;
        c.scenes[i].name = format!("已改名{i}");
        assert!(!c.can_delete(c.selected));
    }
    c.add_scene("复制".into(), true);
    assert!(c.can_delete(c.selected));
    c.add_scene("空白".into(), false);
    assert!(c.can_delete(c.selected));
    c.remove_custom(c.selected - 1);
    assert_eq!(c.scenes[c.selected].name, "空白");
    let before = c.clone();
    c.remove_custom(0);
    assert_eq!(c, before);
}
#[test]
fn new_and_copy_scene() {
    for copy in [false, true] {
        let mut c = Config::default();
        c.auto = true;
        c.scenes[c.selected].apps.push("demo.exe".into());
        let old = c.scenes.clone();
        let keys = old[c.selected].keys;
        c.add_scene("自定义测试".into(), copy);
        assert!(c.valid() && c.auto);
        assert_eq!(c.selected, old.len());
        assert_eq!(&c.scenes[..c.selected], &old);
        let added = &c.scenes[c.selected];
        assert!(added.kind.is_none() && added.apps.is_empty());
        assert_eq!(added.keys, if copy { keys } else { [[0; 3]; 12] });
        c.add_scene("自定义测试".into(), false);
        assert!(!c.valid());
    }
}
#[test]
fn custom_roundtrip() {
    let mut c = Config::default();
    c.scenes[0].keys[0] = [36, 0x1554, 0x177b];
    assert!(c.valid());
    assert_eq!(action_name(0x1554), "Ctrl+Shift+T");
    assert_eq!(shortcut(0x177b), Some(vec![17, 18, 16, 123]));
    assert_eq!(
        serde_json::from_slice::<Config>(&serde_json::to_vec(&c).unwrap()).unwrap(),
        c
    );
    for a in [39, 0x1000, 0x1010, 0x1851, usize::MAX] {
        c.scenes[0].keys[0][0] = a;
        assert!(!c.valid())
    }
}

pub fn scene_top(top: usize, count: usize, selected: usize) -> usize {
    top.min(selected).max(selected.saturating_sub(9)).min(count.saturating_sub(10))
}
#[test]
fn scroll_follows_selection_and_preserves_mode() {
    assert_eq!(scene_top(2, 19, 10), 2);
    assert_eq!(scene_top(2, 19, 1), 1);
    assert_eq!(scene_top(0, 40, 39), 30);
    assert_eq!(scene_top(10, 11, 10), 1);
    assert_eq!(scene_top(4, 5, 3), 0);
    for auto in [true, false] {
        let mut c = Config::default();
        c.auto = auto;
        c.add_scene("测试".into(), false);
        assert_eq!(c.auto, auto);
        c.choose_scene(1);
        assert_eq!(c.selected, 1);
        assert_eq!(c.auto, auto);
    }
}

#[test]
fn video_tap_then_continuous_scroll(){
    for k in 0..2{
        let mut g=Gesture::default();
        assert_eq!(g.video_input(0,Some(true),k),Some(2+k));
        assert_eq!(g.video_input(100,Some(false),k),None);
        assert_eq!(g.video_input(500,None,k),None);
        assert_eq!(g.video_input(600,Some(true),k),Some(2+k));
        assert_eq!(g.video_input(979,None,k),None);
        assert_eq!(g.video_input(980,None,k),Some(20+k));
        assert_eq!(g.video_input(1200,None,k),Some(20+k));
        assert_eq!(g.video_input(1210,Some(false),k),None);
        assert_eq!(g.video_input(1800,None,k),None);
    }
}

#[test]
fn video_double_ok(){
    let mut g=Gesture::default();
    let keys=[1,25,0];
    for (t,e) in [(0,Some(true)),(90,Some(false)),(410,None),(470,Some(true))]{
        assert_eq!(g.input(t,e,keys,false),None);
    }
    assert_eq!(g.input(550,Some(false),keys,false),Some(25));
    assert_eq!(g.input(1000,None,keys,false),None);
}

#[test]
fn video_seek_hold_and_release(){
    for action in [4,5] {
        for (double,gap) in [(0,240),(0,300),(action+12,300)] {
            let mut g=Gesture::default();
            let mut fire=|t,edge|g.input_with_acceleration(t,edge,[action,double,action],false,gap==240);
            assert_eq!(fire(0,Some(true)),(double==0).then_some(action));
            assert_eq!(fire(449,None),None);
            assert_eq!(fire(450,None),Some(action));
            assert_eq!(fire(450+gap-1,None),None);
            assert_eq!(fire(450+gap,None),Some(action));
            assert_eq!(fire(450+2*gap,None),Some(action));
            assert_eq!(fire(451+2*gap,Some(false)),None);
            assert_eq!(fire(1800,None),None);
        }
    }
}

#[test]
fn douyin_accelerates_then_resets(){
    for key in [4,5] {
        let mut g=Gesture::default();
        let mut press=|t,e|g.input_with_acceleration(t,e,[key,0,key],false,true);
        assert_eq!(press(0,Some(true)),Some(key));
        for (at,interval) in [(450,240),(1000,175),(1800,125),(2800,90)]{
            assert_eq!(press(at,None),Some(key));
            assert_eq!(press(at+interval-1,None),None);
            assert_eq!(press(at+interval,None),Some(key));
        }
        assert_eq!(press(2900,Some(false)),None);
        assert_eq!(press(3100,None),None);
        assert_eq!(press(3200,Some(true)),Some(key));
        assert_eq!(press(3650,None),Some(key));
        assert_eq!(press(3889,None),None);
        assert_eq!(press(3890,None),Some(key));
        assert_eq!(press(9200,None),None);
    }
}

#[test]
fn graded_navigation(){
    for key in [2,3,4,5,11,12,20,21] {
        let mut g=Gesture::default();
        assert_eq!(g.nav_input(0,Some(true),key),Some(key));
        let mut last=u64::MAX;
        for t in [500,1000,1800,2800]{
            assert_eq!(g.nav_input(t,None,key),Some(key));
            let gap=g.repeat_at.unwrap()-t;
            assert!(gap<last && gap>=35);
            last=gap;
        }
        assert_eq!(g.nav_input(2850,Some(false),key),None);
        assert_eq!(g.nav_input(3200,None,key),None);
    }
}
