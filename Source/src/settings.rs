use super::*;
use std::io;
use windows_sys::Win32::System::Registry::*;
#[derive(Clone, Debug, Default, serde::Deserialize, serde::Serialize, PartialEq)]
#[serde(default)]
pub struct Prefs {
    pub tray: bool,
    pub exit: bool,
    pub speed: usize,
    pub hide_osd: bool,
    pub hud_pos:usize,
    pub hud_large:bool,
    pub hud_alpha:usize,
    pub duration: usize,
    #[serde(default = "default_theme")]
    pub theme: usize,
    pub double: usize,
    pub hold: usize,
    pub repeat: usize,
    pub allow_edit: bool,
    pub quiet_battery: bool,
    pub drag: bool,
    pub disable_lock: bool,
    pub no_field_voice: bool,
    pub disable_voice: bool,
    pub computer_mic: bool,
    pub silent_mic: bool,
    pub home_codex:bool,
    pub home_task:bool,
    pub disable_desk:bool,
    pub snap:bool,
    pub mouse_hold:bool,
    pub accel:usize,
    pub panel:Vec<center::Tile>,
    pub launchers:Vec<center::Tile>,
    pub tiles:[usize;3],
    pub tile_names:[String;3],
    pub quiet_ops:bool,
    pub quiet_mode:bool,
    pub quiet_voice:bool,
    pub voice_codex:bool,
    pub codex_windows:bool,
    pub disable_updates: bool,
}
fn default_theme() -> usize {
    1
}
impl Prefs {
    pub fn apply(&self) {
        model::set_timing(self.double, self.hold, self.repeat);
        view::set_theme(self.theme);
        view::osd::style(self.hud_pos,self.hud_large,self.hud_alpha);
    }
    pub fn load(p: &std::path::Path) -> io::Result<Self> {
        if !p.exists() {
            return Ok(Self {
                theme: 1,
                ..Default::default()
            });
        }
        let v: Self = serde_json::from_slice(&fs::read(p)?)?;
        if [v.speed, v.duration, v.theme, v.double, v.hold, v.repeat]
            .into_iter()
            .any(|i| i > 2)
        {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "设置值超出范围"));
        }
        Ok(v)
    }
    pub fn save(&self, p: &std::path::Path) -> io::Result<()> {
        model::save_json(self, p)
    }
}
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const ENTRY: &str = "MiScenes";
fn command() -> io::Result<String> {
    Ok(format!(
        "\"{}\" --login",
        std::env::current_exe()?.display()
    ))
}
pub fn startup() -> io::Result<bool> {
    let mut buf = [0u16; 2048];
    let mut len = size_of::<[u16; 2048]>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w(RUN).as_ptr(),
            w(ENTRY).as_ptr(),
            RRF_RT_REG_SZ,
            nil(),
            buf.as_mut_ptr().cast(),
            &mut len,
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(false);
    }
    if status != 0 {
        return Err(io::Error::from_raw_os_error(status as i32));
    }
    if buf[..(len as usize / 2)] != w(&command()?) {
        return Err(io::Error::other("已有其他同名启动项，已保留"));
    }
    Ok(true)
}
fn apply_startup(enable: bool) -> io::Result<()> {
    if startup()? == enable {
        return Ok(());
    }
    let cmd = w(&command()?);
    let status = unsafe {
        if enable {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                w(RUN).as_ptr(),
                w(ENTRY).as_ptr(),
                REG_SZ,
                cmd.as_ptr().cast(),
                (cmd.len() * 2) as u32,
            )
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, w(RUN).as_ptr(), w(ENTRY).as_ptr())
        }
    };
    if status != 0 {
        return Err(io::Error::from_raw_os_error(status as i32));
    }
    if startup()? != enable {
        return Err(io::Error::other("无法确认启动项状态"));
    }
    Ok(())
}
impl App {
    pub(super) unsafe fn preference(&mut self, id: usize) {
        if id == 70 {
            self.settings = !self.settings;
            self.page_settings = 0;
            self.autostart = startup().ok();
            self.text(
                18,
                if self.settings {
                    "更改自动保存 · 按 Esc 返回"
                } else {
                    "已返回遥控场景"
                },
            );
            view::update(self);
            return;
        }
        if !self.settings && id != 306 && id != 307 && !matches!(id,308|330|331) {
            return;
        }
        if id == 308 || id == 310 {
            use std::os::windows::process::CommandExt;
            if std::process::Command::new(self.path.with_file_name("MiVoice.exe"))
                .env("MI_DIRECT", if self.direct {"1"}else{"0"})
                .env("MI_MIC_OFF",if self.prefs.computer_mic {"1"}else{"0"})
                .env("MI_KEYS",if self.raw_count>0 {"1"}else{"0"})
                .arg(if id==310 {"--volume"}else{"--apps"})
                .creation_flags(0x08000000)
                .spawn()
                .is_err()
            {
                alert(self.h, "未能打开语音中心，请检查 MiVoice.exe。");
            }
            return;
        }
        if id == 71 {
            let result = startup().and_then(|active| apply_startup(!active));
            self.autostart = startup().ok();
            if let Err(e) = result {
                alert(self.h, &e.to_string());
            }
            view::update(self);
            return;
        }
        if (312..=318).contains(&id) {
            self.about_action(id);
            return;
        }
        if id==329 {
            if self.field.running || self.author_busy || self.stream_pending.is_some() {
                alert(self.h,"请先结束语音输入。");return;
            }
            if MessageBoxW(self.h,w("将暂时退出 MiScenes 以检查设备。完成或取消后重新启动。继续吗？").as_ptr(),w("配置向导与环境修复").as_ptr(),MB_YESNO|MB_ICONQUESTION)!=IDYES{return;}
            let Some(root)=self.path.parent().and_then(|p|p.parent()) else{return;};
            if std::process::Command::new(root.join("BindRemote.exe")).arg("--manage")
                .arg(std::process::id().to_string()).spawn().is_ok() {
                self.cmd(63,0);
            } else {alert(self.h,"向导缺失，请重新运行完整安装包。");}
            return;
        }
        if id==327 {self.open_universal();return;}
        if id==326 {self.find_mappings();return;}
        if id==325 {self.page_settings=4;view::update(self);return;}
        if (84..=86).contains(&id) || id == 319 {
            self.page_settings = if id==319 {3} else {id - 84};
            view::update(self);
            return;
        }
        if id==323||id==324 {self.open_center(id==324);return;}
        if id==322 {self.toolbox();return;}
        if (300..=303).contains(&id) {
            self.manage(id);
            return;
        }
        let mut next = self.prefs.clone();
        match id {
            87..=89 => next.double = id - 87,
            90..=92 => next.hold = id - 90,
            93..=95 => next.repeat = id - 93,
            96..=98 => next.theme = id - 96,
            99 => next.allow_edit = !next.allow_edit,
            304 => next.quiet_battery = !next.quiet_battery,
            320=>{
                (next.home_task,next.home_codex)=match (next.home_task,next.home_codex){
                    (true,_) => (false,true),
                    (false,true) => (false,false),
                    _ => (true,false),
                };
            },
            330|331=>next.codex_windows=id==331,
            328=>next.no_field_voice=!next.no_field_voice,
            321=>next.voice_codex=!next.voice_codex,
            311 => next.disable_updates = !next.disable_updates,
            307 => { if next.disable_voice {next.no_field_voice=false;} next.disable_voice=false;next.computer_mic = !next.computer_mic; },
            309 => next.silent_mic = !next.silent_mic,
            306 => next.disable_lock = !next.disable_lock,
            305 => next.drag = !next.drag,
            72 => next.tray = !next.tray,
            73 => next.exit = !next.exit,
            332 => {
                let mut items=Vec::new();
                for (i,label) in ["顶部居中","左上角","右上角","底部居中","标准字号","大字号","标准透明度","更透明","不透明"].iter().enumerate(){
                    let selected=i==next.hud_pos.min(3)||i==4+next.hud_large as usize||i==6+next.hud_alpha.min(2);
                    items.push(format!("{} {}",if selected {"✓"}else{"　"},label));
                }
                match share::menu(self.h,&items){
                    n @ 1..=4=>next.hud_pos=n-1,
                    n @ 5..=6=>next.hud_large=n==6,
                    n @ 7..=9=>next.hud_alpha=n-7,
                    _=>return,
                }
            }
            74 => next.hide_osd = !next.hide_osd,
            75..=77 => next.speed = id - 75,
            78..=80 => next.duration = id - 78,
            _ => return,
        }
        if let Err(e) = next.save(&self.path.with_file_name("settings.json")) {
            alert(self.h, &format!("设置未保存。{e}"));
            return;
        }
        if (75..=77).contains(&id) {
            self.pointer.speed = next.speed;
        }
        if self.prefs.drag && !next.drag {
            self.end_drag();
        }
        self.g = Default::default();
        self.prefs = next;
        if id==311 && !self.prefs.disable_updates { self.check_version(false); }
        self.prefs.apply();
        view::chrome(self.h);
        view::osd::set_duration(self.prefs.duration);
        if !self.prefs.hide_osd && (id == 332 || id == 74 || (78..=80).contains(&id)) {
            view::osd::notice("操作提示预览");
        }
        view::update(self);
    }
}
#[test]
fn prefs_roundtrip() {
    let p = std::env::temp_dir().join(format!("miprefs-{}.json", std::process::id()));
    let mut v = Prefs::default();
    assert!(!v.tray && !v.exit && !v.hide_osd);
    assert!(!serde_json::from_str::<Prefs>("{}").unwrap().codex_windows);
    v.codex_windows=true;
    v.tray = true;
    v.duration = 2;
    v.speed = 2;
    v.save(&p).unwrap();
    assert_eq!(Prefs::load(&p).unwrap(), v);
    v.speed = 5;
    v.save(&p).unwrap();
    assert!(Prefs::load(&p).is_err());
    fs::remove_file(p).unwrap();
    assert!(command().unwrap().ends_with("\" --login"));
}

pub fn read_scenes(p: &std::path::Path) -> io::Result<Config> {
    if fs::metadata(p)?.len() > 1024 * 1024 {
        return Err(io::Error::other("场景文件过大"));
    }
    let c: Config = serde_json::from_slice(&fs::read(p)?)?;
    if !c.valid()
        || c.scenes.iter().any(|s| {
            s.apps
                .iter()
                .any(|x| x.len() > 512 || x.chars().any(char::is_control))
        })
    {
        return Err(io::Error::other("无效场景文件"));
    }
    Ok(c)
}
pub(super) unsafe fn choose(h: HWND, save: bool) -> Option<PathBuf> {
    use windows_sys::Win32::UI::Controls::Dialogs::*;
    let mut file = [0u16; 4096];
    if save {
        let s = w("MiScenes-场景备份.json");
        file[..s.len()].copy_from_slice(&s);
    }
    let filter = w("场景配置 (*.json)\0*.json\0");
    let ext = w("json");
    let mut dlg: OPENFILENAMEW = zeroed();
    dlg.lStructSize = size_of::<OPENFILENAMEW>() as u32;
    dlg.hwndOwner = h;
    dlg.lpstrFile = file.as_mut_ptr();
    dlg.nMaxFile = file.len() as _;
    dlg.lpstrFilter = filter.as_ptr();
    dlg.lpstrDefExt = ext.as_ptr();
    dlg.Flags = OFN_EXPLORER
        | OFN_NOCHANGEDIR
        | OFN_PATHMUSTEXIST
        | if save {
            OFN_OVERWRITEPROMPT
        } else {
            OFN_FILEMUSTEXIST
        };
    let result = if save {
        GetSaveFileNameW(&mut dlg)
    } else {
        GetOpenFileNameW(&mut dlg)
    };
    if result == 0 {
        return None;
    }
    use std::os::windows::ffi::OsStringExt;
    Some(std::ffi::OsString::from_wide(&file[..file.iter().position(|&n| n == 0)?]).into())
}
impl App {
    unsafe fn manage(&mut self, id: usize) {
        if id == 303 {
            let lines = self.recent.iter().cloned().collect::<Vec<_>>().join("\n");
            alert(self.h,&format!("最近的应用    {}\n当前场景    {}\n已接收按键    {} 次\n\n最近 6 次按键（启动后秒数 · 场景 · 按键）\n{}\n\n仅保存在内存中，退出时清空。",self.last_app,self.c.scenes[self.c.selected].name,self.raw_count,lines));
            return;
        }
        if self.pointer.active || self.learn.is_some() || self.test {
            alert(self.h, "请先退出鼠标模式、按键检测或学习。");
            return;
        }
        let path = if id == 302 {
            self.path.with_file_name("scenes.previous.json")
        } else if let Some(p) = choose(self.h, id == 300) {
            p
        } else {
            return;
        };
        if id == 300 {
            if path.file_name().is_some_and(|s| {
                [
                    "settings.json",
                    "remote.json",
                    "scenes.json",
                    "scenes.previous.json",
                ]
                .iter()
                .any(|n| s.eq_ignore_ascii_case(n))
            }) {
                alert(self.h, "请使用独立的备份文件名。");
                return;
            }
            match self.c.save(&path) {
                Ok(()) => alert(self.h, "已导出场景、应用关联及按键配置。"),
                Err(e) => alert(self.h, &e.to_string()),
            }
            return;
        }
        match read_scenes(&path) {
            Ok(mut c) => {
                if !c.flows.is_empty() && MessageBoxW(self.h,w("此配置包含能启动程序和发送快捷键的自动操作。仅导入你信任并已检查的配置。继续吗？").as_ptr(),w("自动操作").as_ptr(),MB_YESNO|MB_DEFBUTTON2|MB_ICONWARNING)!=IDYES{return}
                if self.direct {
                    c.codes = self.c.codes;
                    c.ensure_universal();
                }
                if MessageBoxW(
                    self.h,
                    w(&format!(
                        "载入 {} 个场景并替换当前映射？\n更改前会自动备份，可按 Ctrl+Z 撤销。",
                        c.scenes.len()
                    ))
                    .as_ptr(),
                    w("恢复场景").as_ptr(),
                    MB_YESNO | MB_DEFBUTTON2,
                ) != IDYES
                {
                    return;
                }
                self.commit(c);
            }
            Err(e) => alert(self.h, &format!("无法载入场景，已保留当前配置。{e}")),
        }
    }
}

#[test]
fn import_guard() {
    let p = std::env::temp_dir().join(format!("miimport-{}.json", std::process::id()));
    let c = Config::default();
    c.save(&p).unwrap();
    assert_eq!(read_scenes(&p).unwrap(), c);
    let mut bad = c.clone();
    bad.scenes[0].keys[0][0] = ACT.len();
    model::save_json(&bad, &p).unwrap();
    assert!(read_scenes(&p).is_err());
    fs::write(&p, b"{").unwrap();
    assert!(read_scenes(&p).is_err());
    fs::remove_file(p).unwrap();
    let old: Prefs = serde_json::from_str(r#"{"tray":false,"speed":1}"#).unwrap();
    assert_eq!(old.speed, 1);
    assert_eq!(old.theme, 1);
    assert!(!old.drag);
    assert!(!old.computer_mic);
    assert!(!old.disable_updates);
}

#[test]
fn remote_mic_default_and_persistence() {
    let mut prefs = Prefs::default();
    assert!(!prefs.computer_mic);
    for off in [true, false] {
        prefs.computer_mic = off;
        let json = serde_json::to_string(&prefs).unwrap();
        let saved: Prefs = serde_json::from_str(&json).unwrap();
        assert_eq!(saved.computer_mic, off);
    }
}
