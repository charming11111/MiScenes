// One active hold. The input thread never waits on audio decoding or UI Automation.
use std::{
    fs::File,
    io::Write,
    os::windows::io::AsRawHandle,
    process::ChildStdin,
    sync::{
        mpsc::{sync_channel, SyncSender},
        Mutex,
    },
    time::{Duration, Instant},
};
#[path = "voice_wire.rs"]
mod wire;
static FEED: Mutex<Option<SyncSender<Vec<u8>>>> = Mutex::new(None);
pub fn arm(mut pipe: ChildStdin) {
    let (tx, rx) = sync_channel::<Vec<u8>>(200);
    *FEED.lock().unwrap() = Some(tx);
    std::thread::spawn(move || {
        while let Ok(data) = rx.recv() {
            if pipe.write_all(&data).is_err() {
                break;
            }
        }
    });
}
pub fn finish(release: bool) {
    if let Some(tx) = FEED.lock().unwrap().take() {
        if release {
            let _ = tx.try_send(vec![1]);
        }
    }
}
#[link(name = "kernel32")]
extern "system" {
    fn PeekNamedPipe(h: isize, b: usize, n: u32, c: usize, a: *mut u32, left: usize) -> i32;
}
pub struct Session {
    held: Option<Instant>,
    active: bool,
    id: u64,
    last: Instant,
    on_ms: u128,
    first_ms: u128,
    count: usize,
    gaps: usize,
    prev: Option<u8>,
}
impl Session {
    pub fn new() -> Self {
        Self {
            held: None,
            active: false,
            id: 1,
            last: Instant::now(),
            on_ms: 0,
            first_ms: 0,
            count: 0,
            gaps: 0,
            prev: None,
        }
    }
    fn command(&mut self, f: &mut File, on: bool) -> std::io::Result<()> {
        self.id += 1;
        wire::send(f, self.id, on)?;
        if on {
            self.on_ms = self.held.map_or(0, |t| t.elapsed().as_millis());
            self.count = 0;
            self.gaps = 0;
            self.first_ms = 0;
            self.prev = None;
        } else if let Some(dir) = std::env::var_os("LOCALAPPDATA") {
            let path = std::path::PathBuf::from(dir).join("MiScenes");
            let _ = std::fs::create_dir_all(&path);
            let _ = std::fs::write(
                path.join("transport-status.txt"),
                format!(
                    "commandMs={} firstFrameMs={} frames={} sequenceBreaks={}",
                    self.on_ms, self.first_ms, self.count, self.gaps
                ),
            );
        }
        self.active = on;
        self.last = Instant::now();
        Ok(())
    }
    fn stop(&mut self, f: &mut File) -> std::io::Result<()> {
        self.held = None;
        if self.active {
            self.command(f, false)?;
        }
        Ok(())
    }
    pub fn read(&mut self, f: &mut File) -> std::io::Result<Vec<u8>> {
        while let Some(start) = self.held {
            let requested = FEED.lock().unwrap().is_some();
            if start.elapsed() > Duration::from_secs(60)
                || (self.active
                    && (!requested || self.last.elapsed() > Duration::from_millis(1500)))
            {
                finish(false);
                self.stop(f)?;
                break;
            }
            if !self.active && requested {
                self.command(f, true)?;
            }
            let mut avail = 0;
            if unsafe { PeekNamedPipe(f.as_raw_handle() as _, 0, 0, 0, &mut avail, 0) } == 0 {
                return Err(std::io::Error::last_os_error());
            }
            if avail < 4 {
                std::thread::sleep(Duration::from_millis(3));
                continue;
            }
            break;
        }
        let b = super::next_report(f)?;
        match b.as_slice() {
            [5, 1, tail @ ..] if tail.len() == 19 && tail.iter().all(|x| *x == 0) => {
                if self.held.is_none() {
                    self.held = Some(Instant::now())
                }
            }
            [5, 0, ..] | [1, 0, 0, 0, 0, 0, 0, 0, 0] => {
                if self.active {
                    finish(true);
                }
                self.stop(f)?;
            }
            _ if self.active => {
                if let Some(frame) = wire::audio(&b) {
                    if self.count == 0 {
                        self.first_ms = self.held.map_or(0, |t| t.elapsed().as_millis());
                    }
                    let seq = match b[2] {
                        8 => 0,
                        56 => 1,
                        200 => 2,
                        _ => 3,
                    };
                    if self.prev.is_some_and(|p| (p + 1) % 4 != seq) {
                        self.gaps += 1;
                    }
                    self.prev = Some(seq);
                    self.count += 1;
                    self.last = Instant::now();
                    let failed = FEED
                        .lock()
                        .unwrap()
                        .as_ref()
                        .map_or(true, |tx| tx.try_send(frame.to_vec()).is_err());
                    if failed {
                        finish(false);
                        self.stop(f)?
                    }
                }
            }
            _ => (),
        }
        Ok(b)
    }
}
