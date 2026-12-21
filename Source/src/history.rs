use super::Config;
use std::{io, path::Path};
#[derive(Default)]
pub struct History {
    undo: Vec<Config>,
    redo: Vec<Config>,
}
impl History {
    pub fn available(&self) -> [bool; 2] {
        [!self.undo.is_empty(), !self.redo.is_empty()]
    }
    pub fn record(&mut self, old: &Config, new: &Config) {
        if old == new {
            return;
        }
        if self.undo.len() == 20 {
            self.undo.remove(0);
        }
        self.undo.push(old.clone());
        self.redo.clear();
    }
    pub fn restore(&mut self, redo: bool, path: &Path, current: &mut Config) -> io::Result<bool> {
        let (src, dst) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        let Some(next) = src.last() else {
            return Ok(false);
        };
        next.save(path)?;
        dst.push(std::mem::replace(current, src.pop().unwrap()));
        Ok(true)
    }
}
#[test]
fn edits() {
    let mut h = History::default();
    let mut c = Config::default();
    let original = c.clone();
    c.scenes.remove(1);
    h.record(&original, &c);
    let dir = std::env::temp_dir().join(format!("MiScenes-history-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let p = dir.join("settings.json");
    assert!(h.restore(false, &dir.join("missing/x"), &mut c).is_err());
    assert_eq!(h.available(), [true, false]);
    assert!(h.restore(false, &p, &mut c).unwrap());
    assert_eq!(c, original);
    assert!(h.restore(true, &p, &mut c).unwrap());
    assert_ne!(c, original);
    h.restore(false, &p, &mut c).unwrap();
    c.auto = !c.auto;
    h.record(&original, &c);
    assert_eq!(h.available(), [true, false]);
    for _ in 0..25 {
        h.record(&original, &c)
    }
    assert_eq!(h.undo.len(), 20);
    std::fs::remove_file(p).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
