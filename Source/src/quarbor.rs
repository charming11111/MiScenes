use std::{
    fs::{File, OpenOptions},
    io::{self, Read, Write},
    os::windows::fs::OpenOptionsExt,
};
type R<T> = io::Result<T>;
fn bad() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "Quarbor frame or device mismatch",
    )
}
fn take<'a>(p: &mut &'a [u8], n: usize) -> R<&'a [u8]> {
    if n > p.len() {
        return Err(bad());
    }
    let (a, b) = p.split_at(n);
    *p = b;
    Ok(a)
}
fn var(p: &mut &[u8]) -> R<u64> {
    let mut v = 0;
    for shift in (0..64).step_by(7) {
        let b = take(p, 1)?[0];
        if shift == 63 && b > 1 {
            return Err(bad());
        }
        v |= ((b & 127) as u64) << shift;
        if b < 128 {
            return Ok(v);
        }
    }
    Err(bad())
}
fn field(mut p: &[u8], num: u64) -> R<(u64, &[u8])> {
    while !p.is_empty() {
        let tag = var(&mut p)?;
        let val = match tag & 7 {
            0 => (var(&mut p)?, &[][..]),
            1 => (0, take(&mut p, 8)?),
            2 => {
                let n = var(&mut p)?;
                (0, take(&mut p, n as usize)?)
            }
            5 => (0, take(&mut p, 4)?),
            _ => return Err(bad()),
        };
        if tag >> 3 == num {
            return Ok(val);
        }
    }
    Ok((0, &[]))
}
fn frame(f: &mut File) -> R<Vec<u8>> {
    let mut size = [0; 4];
    f.read_exact(&mut size)?;
    let n = u32::from_le_bytes(size);
    if !(1..=66048).contains(&n) {
        return Err(bad());
    }
    let mut b = vec![0; n as usize];
    f.read_exact(&mut b)?;
    Ok(b)
}
struct DeviceProfile{
    name:&'static str,
    prefix:Option<&'static str>,
    keys:Option<&'static [u16;12]>,
    voice:bool,
}
const DEVICES:&[DeviceProfile]=&[
    DeviceProfile{name:"D79C100127AC5",prefix:Some(r"BTHLEDEVICE\{00001812-0000-1000-8000-00805F9B34FB}_DEV_VID&012717_PID&32B8_REV&0004_"),keys:Some(&CODES),voice:true},
    DeviceProfile{name:"Xiaomi 2 Pro",prefix:None,keys:None,voice:false},
    DeviceProfile{name:"Chromecast",prefix:None,keys:None,voice:false},
];
fn profile(id:&str)->Option<&'static DeviceProfile>{
    DEVICES.iter().find(|d|d.prefix.is_some_and(|p|id.strip_prefix(p).is_some_and(|s|{
        let Some((address,instance))=s.split_once('\\') else{return false};
        address.len()==12&&address.bytes().all(|b|b.is_ascii_hexdigit())&&!instance.is_empty()&&instance.bytes().all(|b|b.is_ascii_hexdigit()||b==b'&')
    })))
}
#[test]
fn only_verified_remote(){
    let id=format!("{}0123456789AB\\1&2",DEVICES[0].prefix.unwrap());
    assert!(profile(&id).is_some());
    assert!(profile(&id.replace("REV&0004","REV&0005")).is_none());
    assert!(profile(&id.replace("89AB","89ZZ")).is_none());
    assert!(profile("Chromecast").is_none());
}
pub fn connect(path: &std::path::Path) -> R<File> {
    let info: serde_json::Value = serde_json::from_slice(&std::fs::read(path)?)?;
    let id = info["InstanceId"]
        .as_str()
        .ok_or_else(bad)?
        .to_ascii_uppercase();
    let d=profile(&id).ok_or_else(bad)?;
    if d.name!="D79C100127AC5"||!d.voice||d.keys!=Some(&CODES){return Err(bad())}
    let hash = id
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .fold(14695981039346656037u64, |h, b| {
            (h ^ b as u64).wrapping_mul(1099511628211)
        });
    let mut f = OpenOptions::new()
        .access_mode(0x80000002)
        .share_mode(0)
        .security_qos_flags(0x10000)
        .open(format!(
            r"\\.\pipe\Quarbor.UniversalKeyboard.v1.{hash:016X}"
        ))?;
    let h = frame(&mut f)?;
    let hello = field(&h, 20)?.1;
    if field(&h, 1)?.0 != 0 || field(hello, 1)?.0 != 2 || field(hello, 2)?.0 != 66048 {
        return Err(bad());
    }
    f.write_all(&[4, 0, 0, 0, 8, 1, 82, 0])?;
    for _ in 0..32 {
        let b = frame(&mut f)?;
        if field(&b, 1)?.0 != 1 {
            continue;
        }
        let basic = field(&b, 21)?.1;
        if field(basic, 1)?.1 != b"QuarborUniversalKeyboardDriver"
            || !field(basic, 3)?.1.eq_ignore_ascii_case(id.as_bytes())
        {
            return Err(bad());
        }
        return Ok(f);
    }
    Err(bad())
}
#[allow(dead_code)]
pub fn report(f: &mut File) -> R<Vec<u8>> {
    loop {
        let b = next_report(f)?;
        if !b.is_empty() {
            return Ok(b);
        }
    }
}
fn next_report(f: &mut File) -> R<Vec<u8>> {
    let b = frame(f)?;
    let r = field(&b, 22)?.1;
    if !r.is_empty() && field(&b, 1)?.0 == 0 {
        return Ok(field(r, 3)?.1.to_vec());
    }
    Ok(Vec::new())
}

pub const CODES: [u16; 12] = [
    0x152, 0x151, 0x150, 0x14f, 0x128, 0x13e, 0x14a, 0x1f1, 0x165, 0x180, 0x181, 0x166,
];
pub fn key(b: &[u8]) -> Option<u16> {
    match b {
        [1, 0, 0, k, 0, 0, 0, 0, 0] => Some(if *k == 0 { 0 } else { 0x100 + *k as u16 }),
        _ => None,
    }
}
#[path = "remote_audio.rs"]
pub mod remote_audio;

static LINK_EPOCH: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub fn link_lost() {
    LINK_EPOCH.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}
fn address(id: &str) -> Option<u64> {
    let prefix = profile(id)?.prefix?;
    u64::from_str_radix(id.strip_prefix(prefix)?.split_once('\\')?.0,16).ok()
}
#[test]
fn bound_address_only() {
    assert_eq!(address(&format!("{}0123456789AB\\1&2", DEVICES[0].prefix.unwrap())),Some(0x0123456789AB));
    assert_eq!(address("UNKNOWN_0123456789AB\\1&2"),None);
}
pub fn watch_link(path: std::path::PathBuf, mut notify: impl FnMut(bool) -> bool) {
    use windows::{Devices::Bluetooth::{BluetoothLEDevice,BluetoothConnectionStatus},Foundation::TypedEventHandler};
    let Some(addr) = std::fs::read(path).ok()
        .and_then(|b|serde_json::from_slice::<serde_json::Value>(&b).ok())
        .and_then(|v|address(&v["InstanceId"].as_str()?.to_ascii_uppercase())) else {return};
    let mut last=None;
    loop {
        let mut watch = || -> windows::core::Result<bool> {
            let device=BluetoothLEDevice::FromBluetoothAddressAsync(addr)?.get()?;
            let (tx,rx)=std::sync::mpsc::sync_channel(1);
            let token=device.ConnectionStatusChanged(&TypedEventHandler::new(move |_,_|{
                let _=tx.try_send(());
                Ok(())
            }))?;
            let again=loop {
                let Ok(status)=device.ConnectionStatus() else {break true};
                let online=status==BluetoothConnectionStatus::Connected;
                if last!=Some(online) {
                    if !notify(online){break false}
                    last=Some(online);
                }
                if let Err(std::sync::mpsc::RecvTimeoutError::Disconnected)=rx.recv_timeout(std::time::Duration::from_secs(60)){break true}
            };
            let _=device.RemoveConnectionStatusChanged(token);
            let _=device.Close();
            Ok(again)
        };
        if matches!(watch(),Ok(false)){return}
        std::thread::sleep(std::time::Duration::from_secs(30));
    }
}
fn retry_after_connection(retry: usize, lifetime: std::time::Duration) -> usize {
    if lifetime >= std::time::Duration::from_secs(5) { 0 } else { retry }
}

#[test]
fn short_connections_preserve_backoff() {
    use std::time::Duration;
    for retry in 0..=3 {
        assert_eq!(retry_after_connection(retry, Duration::from_millis(4999)), retry);
        assert_eq!(retry_after_connection(retry, Duration::from_secs(5)), 0);
    }
}

pub fn listen(path: std::path::PathBuf, mut emit: impl FnMut(usize, isize) -> bool) {
    let mut waiting = false;
    let mut retry = 0usize;
    loop {
        if let Ok(mut f) = connect(&path) {
            if !emit(0, 1) {
                return;
            }
            let connected = std::time::Instant::now();
            let mut last = 0;
            let mut epoch = LINK_EPOCH.load(std::sync::atomic::Ordering::Relaxed);
            let mut stream = remote_audio::Session::new();
            while let Ok(b) = stream.read(&mut f) {
                if b.first() != Some(&1) {
                    continue;
                }
                let current = LINK_EPOCH.load(std::sync::atomic::Ordering::Relaxed);
                if epoch != current {
                    last = 0;
                    epoch = current;
                }
                let now = key(&b).unwrap_or(0);
                if last == now {
                    continue;
                }
                if last != 0 && !emit(last as usize, 0) {
                    return;
                }
                if now != 0 && !emit(now as usize, 1) {
                    return;
                }
                last = now;
            }
            remote_audio::finish(false);
            waiting = false;
            retry = retry_after_connection(retry, connected.elapsed());
        }
        if !waiting && !emit(0, 0) {
            return;
        }
        waiting = true;
        std::thread::sleep(std::time::Duration::from_millis(
            [250, 500, 1000, 2000][retry],
        ));
        retry = (retry + 1).min(3);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn measured() {
        for c in CODES {
            assert_eq!(key(&[1, 0, 0, c as u8, 0, 0, 0, 0, 0]), Some(c))
        }
        assert_eq!(key(&[1, 0, 0, 0, 0, 0, 0, 0, 0]), Some(0));
        assert_eq!(key(&[5, 1, 0, 0, 0, 0, 0, 0, 0]), None);
    }
    #[test]
    fn malformed() {
        assert!(field(&[0x52, 12, 1], 10).is_err());
        assert!(field(&[0xff; 10], 20).is_err());
    }
}
