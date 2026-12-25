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
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
// EOF closes a session. Send the release byte only after all queued audio.
struct Feed {
    slot:usize,
    tx: SyncSender<Vec<u8>>,
    released: Arc<AtomicBool>,
}
fn drain(mut pipe: impl Write, rx: std::sync::mpsc::Receiver<Vec<u8>>, released: Arc<AtomicBool>) {
    for data in rx {
        if pipe.write_all(&data).is_err() {
            return;
        }
    }
    if released.load(Ordering::Acquire) {
        let _ = pipe.write_all(&[1]);
    }
}
static FEED: Mutex<Option<Feed>> = Mutex::new(None);
pub fn arm(slot:usize,pipe: ChildStdin) {
    let (tx, rx) = sync_channel::<Vec<u8>>(200);
    let released = Arc::new(AtomicBool::new(false));
    *FEED.lock().unwrap() = Some(Feed {
        slot,
        tx,
        released: released.clone(),
    });
    std::thread::spawn(move || drain(pipe, rx, released));
}
impl Feed {
    fn close(self, release: bool) {
        self.released.store(release, Ordering::Release);
    }
}
pub fn finish(release: bool) {
    if let Some(tx) = FEED.lock().unwrap().take() {
        tx.close(release);
    }
}
#[link(name = "kernel32")]
extern "system" {
    fn PeekNamedPipe(h: isize, b: usize, n: u32, c: usize, a: *mut u32, left: usize) -> i32;
}
pub fn finish_slot(slot:usize,release:bool){
    let mut feed=FEED.lock().unwrap();
    if feed.as_ref().is_some_and(|f|f.slot==slot){
        if let Some(f)=feed.take(){f.close(release);}
    }
}
pub struct Session {
    slot:usize,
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
    pub fn new(slot:usize) -> Self {
        Self {
            slot, held: None,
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
            let requested = FEED.lock().unwrap().as_ref().is_some_and(|f|f.slot==self.slot);
            if start.elapsed() > Duration::from_secs(60)
                || (self.active
                    && (!requested || self.last.elapsed() > Duration::from_millis(1500)))
            {
                finish_slot(self.slot,false);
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
                    finish_slot(self.slot,true);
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
                        .map_or(true, |tx| tx.slot!=self.slot || tx.tx.try_send(frame.to_vec()).is_err());
                    if failed {
                        finish_slot(self.slot,false);
                        self.stop(f)?
                    }
                }
            }
            _ => (),
        }
        Ok(b)
    }
}

#[test]
fn inactive_remote_cannot_release_recording(){
    let (tx,rx)=sync_channel(1);
    let released=Arc::new(AtomicBool::new(false));
    *FEED.lock().unwrap()=Some(Feed{slot:1,tx,released:released.clone()});
    finish_slot(0,false);
    assert!(matches!(rx.try_recv(),Err(std::sync::mpsc::TryRecvError::Empty)));
    finish_slot(1,true);
    assert!(released.load(Ordering::Acquire));
    assert!(matches!(rx.try_recv(),Err(std::sync::mpsc::TryRecvError::Disconnected)));
}
#[test]
fn release_after_full_queue_and_abort() {
    for manual in [false, true] {
        let (tx, rx) = sync_channel(1);
        let released = Arc::new(AtomicBool::new(false));
        let feed = Feed {
            slot:0,
            tx,
            released: released.clone(),
        };
        feed.tx.try_send(vec![2, 3]).unwrap();
        assert!(feed.tx.try_send(vec![1]).is_err());
        feed.close(manual);
        let mut output = Vec::new();
        drain(&mut output, rx, released);
        assert_eq!(output, if manual { vec![2, 3, 1] } else { vec![2, 3] });
    }
}
