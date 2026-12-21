#[allow(dead_code)]
mod q {
    include!("../quarbor.rs");
    pub fn next(f: &mut File) -> R<Option<Vec<u8>>> {
        let b = frame(f)?;
        let id = field(&b, 1)?.0;
        if id != 0 {
            let w = field(&b, 26)?.1;
            let status = field(w, 1)?.1;
            let nt = if status.len() == 4 {
                u32::from_le_bytes(status.try_into().unwrap())
            } else {
                0
            };
            println!("ack id={} status={:08x}", id, nt);
            return Ok(None);
        }
        let r = field(&b, 22)?.1;
        Ok(Some(field(r, 3)?.1.to_vec()))
    }
}
#[path = "../voice_wire.rs"]
mod wire;
use std::{
    fs::File,
    io,
    os::windows::io::AsRawHandle,
    thread,
    time::{Duration, Instant},
};
#[link(name = "kernel32")]
extern "system" {
    fn PeekNamedPipe(h: isize, b: usize, n: u32, c: usize, avail: *mut u32, left: usize) -> i32;
}
fn ready(f: &File) -> io::Result<bool> {
    let mut a = 0;
    if unsafe { PeekNamedPipe(f.as_raw_handle() as _, 0, 0, 0, &mut a, 0) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(a >= 4)
}
fn main() -> io::Result<()> {
    let mut f = q::connect(std::path::Path::new("便携版/直连版/remote.json"))?;
    println!("ready");
    let t = Instant::now();
    let mut active = false;
    let mut n = 0;
    let mut end = Duration::from_secs(180);
    let mut sent = false;
    let result = (|| -> io::Result<()> {
        while t.elapsed() < end {
            if !ready(&f)? {
                thread::sleep(Duration::from_millis(3));
                continue;
            }
            let Some(b) = q::next(&mut f)? else {
                continue;
            };
            if wire::audio(&b).is_some() {
                n += 1;
                if n == 1 || n % 100 == 0 {
                    println!("frames {n}");
                }
                continue;
            }
            if b.first() == Some(&5) && b.len() == 21 {
                println!("mic {} {:?}", b[1], t.elapsed());
                if b[1] == 1 && !sent {
                    sent = true;
                    active = true;
                    end = t.elapsed() + Duration::from_secs(8);
                    wire::send(&mut f, 2, true)?;
                } else if b[1] == 0 && active {
                    wire::send(&mut f, 3, false)?;
                    active = false;
                    end = t.elapsed() + Duration::from_secs(1);
                }
            } else if b.first() == Some(&1) {
                println!("key event");
            } else {
                println!("id {:?} size {}", b.first(), b.len());
            }
        }
        Ok(())
    })();
    if active {
        wire::send(&mut f, 4, false)?;
        thread::sleep(Duration::from_millis(150));
    }
    println!("total {n}");
    result
}
