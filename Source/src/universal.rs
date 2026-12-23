use super::*;
use serde::{Deserialize, Serialize};

pub const GENERAL: usize = 10;
pub const DESKTOP: usize = 11;
pub const FILES: usize = 12;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rules {
    pub enabled: bool,
    pub desktop: bool,
    pub files: bool,
    pub exclude: Vec<String>,
    pub volume_only: Vec<String>,
}
impl Default for Rules {
    fn default() -> Self {
        Self {
            enabled: true,
            desktop: true,
            files: true,
            exclude: vec![],
            volume_only: vec![],
        }
    }
}
impl Rules {
    pub fn valid(&self) -> bool {
        self.exclude.iter().chain(&self.volume_only).all(|n| {
            n.len() > 4
                && n.len() <= 255
                && n.ends_with(".exe")
                && !n.contains(['/', '\\', ':', '*', '?'])
                && !n.chars().any(char::is_control)
        }) && !self.exclude.iter().any(|n| self.volume_only.contains(n))
    }
    pub fn restricted(&self, exe: &str) -> bool {
        self.exclude
            .iter()
            .chain(&self.volume_only)
            .any(|n| n.eq_ignore_ascii_case(exe))
    }
}

fn system_kind(exe: &str, class: &str) -> Option<usize> {
    match (exe, class) {
        ("explorer.exe", "Progman" | "WorkerW") => Some(DESKTOP),
        ("explorer.exe", "CabinetWClass" | "ExploreWClass") => Some(FILES),
        ("explorer.exe", _) | ("", _) | (_, "" | "Shell_TrayWnd" | "#32770" | "#32768") => None,
        (
            "searchhost.exe"
            | "searchapp.exe"
            | "shellexperiencehost.exe"
            | "startmenuexperiencehost.exe"
            | "lockapp.exe"
            | "consent.exe"
            | "logonui.exe"
            | "credentialuibroker.exe",
            _,
        ) => None,
        _ => Some(GENERAL),
    }
}

pub unsafe fn classify(fg: HWND, exe: &str) -> Option<usize> {
    let mut b = [0u16; 128];
    let n = GetClassNameW(fg, b.as_mut_ptr(), b.len() as i32);
    system_kind(exe, &String::from_utf16_lossy(&b[..n.max(0) as usize]))
}
impl Config {
    pub fn ensure_universal(&mut self) -> bool {
        let old = self.scenes.len();
        for (kind, title) in [
            (GENERAL, "通用控制"),
            (DESKTOP, "Windows 桌面"),
            (FILES, "文件资源管理器"),
        ] {
            if self.scenes.len() >= 43 || self.scenes.iter().any(|s| s.kind == Some(kind)) {
                continue;
            }
            let mut name = title.to_owned();
            let mut i = 1;
            while self.scenes.iter().any(|s| s.name == name) {
                i += 1;
                name = format!("{title} {i}");
            }
            let mut keys = [[0; 3]; 12];
            for (n, row) in keys[..4].iter_mut().enumerate() {
                row[0] = 2 + n;
            }
            keys[4] = [22, 0, 0x1479]; // Shift+F10
            keys[5][0] = if kind == FILES { 0x1146 } else { 0x1853 };
            keys[6][2] = 26;
            keys[7] = if kind == FILES {
                [0x1225, 0, 0x1226]
            } else {
                [10, 0, 0x1209]
            };
            keys[8][0] = match kind {
                DESKTOP => 0x111b,
                FILES => 0x1332,
                _ => 15,
            };
            keys[9] = [6, 0, 16];
            keys[10] = [7, 0, 17];
            self.scenes.push(Scene {
                kind: Some(kind),
                name,
                keys,
                apps: vec![],
                policy: Default::default(),
            });
        }
        self.scenes.len() != old
    }
    pub fn allow_kind(&self, kind: usize) -> bool {
        match kind {
            GENERAL => self.universal.enabled,
            DESKTOP => self.universal.enabled && self.universal.desktop,
            FILES => self.universal.enabled && self.universal.files,
            _ => true,
        }
    }
    pub fn resolve_slot(&self, s: &Scene, k: usize, j: usize) -> usize {
        match s.policy[k][j] {
            2 => 0,
            0 if self.global[k][j] != 0 => self.global[k][j],
            _ => s.keys[k][j],
        }
    }
    pub fn system_scene(&self) -> bool {
        matches!(
            self.scenes[self.selected].kind,
            Some(GENERAL | DESKTOP | FILES)
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn routing_and_compatibility() {
        let mut c: Config = serde_json::from_str(include_str!("../../App/scenes.json")).unwrap();
        let old = c.clone();
        assert!(c.ensure_universal() && c.valid());
        assert!(!c.ensure_universal());
        assert_eq!(old.scenes, c.scenes[..old.scenes.len()]);
        let mut ctx = smart::Context {
            exe: "unknown.exe".into(),
            kind: Some(GENERAL),
            ..Default::default()
        };
        assert_eq!(c.target(&ctx), Some(old.scenes.len()));
        c.universal.enabled = false;
        assert_eq!(c.target(&ctx), None);
        c.universal.enabled = true;
        c.uniform = true;
        ctx.kind = Some(0);
        assert_eq!(c.target(&ctx), Some(old.scenes.len()));
        c.uniform = false;
        ctx.kind = Some(GENERAL);
        c.scenes[0].apps.push(ctx.exe.clone());
        assert_eq!(c.target(&ctx), Some(0));
        ctx.exe = "explorer.exe".into();
        ctx.kind = Some(FILES);
        assert_eq!(c.target(&ctx), Some(old.scenes.len() + 2));
        c.auto = false;
        c.selected = 2;
        assert_eq!(c.target(&ctx), Some(2));
        c.global[0][0] = 15;
        assert_eq!(c.mapped(0)[0], 15);
        c.scenes[2].policy[0][0] = 1;
        assert_eq!(c.mapped(0)[0], old.scenes[2].keys[0][0]);
        c.scenes[2].policy[0][0] = 2;
        assert_eq!(c.mapped(0)[0], 0);
        assert_eq!(
            serde_json::from_slice::<Config>(&serde_json::to_vec(&c).unwrap()).unwrap(),
            c
        );
    }
    #[test]
    fn preserves_full_config_and_names() {
        let mut c = Config::default();
        c.add_scene("通用控制".into(), false);
        while c.scenes.len() < 40 {
            c.add_scene(format!("自定义{}", c.scenes.len()), false);
        }
        let old = c.clone();
        assert!(c.ensure_universal() && c.valid());
        assert_eq!(c.scenes.len(), 43);
        assert_eq!(&c.scenes[..40], &old.scenes);
        assert_eq!(c.selected, old.selected);
        assert!(!c.can_delete(42));
    }
    #[test]
    fn repeat_stops_on_release() {
        for key in 2..=5 {
            let a = [key, 0, 0];
            let mut g = Gesture::default();
            assert_eq!(g.input(0, Some(true), a, false), Some(key));
            assert_eq!(g.input(310, None, a, false), Some(key));
            assert_eq!(g.input(320, Some(false), a, false), None);
            assert_eq!(g.input(640, None, a, false), None);
        }
    }
    #[test]
    fn selectors_never_fill_blank_special_slots() {
        let mut c: Config = serde_json::from_str(include_str!("../../App/scenes.json")).unwrap();
        c.ensure_universal();
        for (k, s) in c.scenes[..10].iter().enumerate() {
            let ctx = smart::Context {
                exe: "example.exe".into(),
                kind: Some(k),
                ..Default::default()
            };
            assert_eq!(c.target(&ctx), Some(k));
            for n in 0..12 {
                for j in 0..3 {
                    assert_eq!(c.resolve_slot(s, n, j), s.keys[n][j]);
                }
            }
        }
        for (id, keys) in [
            (0x111b, vec![17, 27]),
            (0x1479, vec![16, 121]),
            (0x1853, vec![91, 83]),
            (0x1209, vec![18, 9]),
        ] {
            assert_eq!(shortcut(id), Some(keys));
        }
    }
    #[test]
    fn shell_protection() {
        assert_eq!(system_kind("explorer.exe", "Progman"), Some(DESKTOP));
        assert_eq!(system_kind("explorer.exe", "CabinetWClass"), Some(FILES));
        assert_eq!(system_kind("explorer.exe", "Shell_TrayWnd"), None);
        assert_eq!(system_kind("app.exe", "#32770"), None);
        assert_eq!(system_kind("", "Other"), None);
        let mut rules = Rules::default();
        rules.exclude.push("game.exe".into());
        assert!(rules.restricted("GAME.EXE") && rules.valid());
        rules.volume_only.push("game.exe".into());
        assert!(!rules.valid());
    }
}
