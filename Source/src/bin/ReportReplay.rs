//! Offline test adapter for the two HID input report layouts exposed by
//! the 3.6.0.4 remote. Input is a complete report including its report ID.
//! It does not open a keyboard or send keystrokes.
use std::collections::BTreeSet;
use std::io::{self, BufRead};
fn decode(report: &[u8]) -> Result<BTreeSet<&'static str>, &'static str> {
    let mut keys = BTreeSet::new();
    match report {
        [1, 0, 0, codes @ ..] if codes.len() == 6 => {
            for &k in codes {
                let name = match k {
                    0 => continue,
                    0x28 => "确定",
                    0x4f => "右",
                    0x50 => "左",
                    0x51 => "下",
                    0x52 => "上",
                    0x3e => "话筒",
                    0x4a => "主页",
                    0x65 | 0x76 => "菜单",
                    0x66 => "电源",
                    0x80 => "音量+",
                    0x81 => "音量-",
                    0xf1 => "返回",
                    _ => return Err("未知键盘用法，需用实测报告校准"),
                };
                keys.insert(name);
            }
        }
        [0xf1, lo, mid, hi, pad @ ..]
            if (pad.is_empty() || pad.len() == 5) && pad.iter().all(|&x| x == 0) =>
        {
            let mut mask = u32::from_le_bytes([*lo, *mid, *hi, 0]);
            for (bit, name) in [(7, "音量+"), (8, "音量-"), (18, "主页"), (19, "返回")] {
                if mask & (1 << bit) != 0 {
                    keys.insert(name);
                    mask &= !(1 << bit);
                }
            }
            if mask != 0 {
                return Err("其他媒体用途，不能确定物理按键");
            }
        }
        _ => return Err("报告 ID、长度或修饰位不符"),
    }
    Ok(keys)
}
fn main() {
    let mut last = BTreeSet::new();
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        let bytes: Result<Vec<_>, _> = line
            .split_whitespace()
            .map(|word| u8::from_str_radix(word, 16))
            .collect();
        match bytes
            .map_err(|_| "需要空格分隔的十六进制字节")
            .and_then(|v| decode(&v))
        {
            Ok(now) => {
                for name in last.difference(&now) {
                    println!("松开 {name}");
                }
                for name in now.difference(&last) {
                    println!("按下 {name}");
                }
                last = now;
            }
            Err(e) => eprintln!("{e}"),
        }
    }
}
#[test]
fn layout() {
    let mut seen = BTreeSet::new();
    for code in [
        0x28, 0x4f, 0x50, 0x51, 0x52, 0x3e, 0x4a, 0x65, 0x66, 0x80, 0x81, 0xf1,
    ] {
        let k = decode(&[1, 0, 0, code, 0, 0, 0, 0, 0]).unwrap();
        assert_eq!(k.len(), 1);
        seen.extend(k);
    }
    assert_eq!(seen.len(), 12);
    assert_eq!(
        decode(&[0xf1, 128, 0, 0]).unwrap(),
        BTreeSet::from(["音量+"])
    );
    assert_eq!(decode(&[0xf1, 0, 1, 0]).unwrap(), BTreeSet::from(["音量-"]));
    assert_eq!(decode(&[0xf1, 0, 0, 8]).unwrap(), BTreeSet::from(["返回"]));
    assert!(decode(&[1, 0, 0, 0, 0, 0, 0, 0, 0]).unwrap().is_empty());
    assert!(decode(&[1, 0, 0]).is_err());
    assert!(decode(&[0xf1, 1, 0, 0]).is_err());
}
