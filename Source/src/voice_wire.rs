use std::{
    fs::File,
    io::{self, Write},
};
pub fn send(f: &mut File, id: u64, on: bool) -> io::Result<()> {
    let data = encode(id, on);
    f.write_all(&data)
}
pub fn encode(mut id: u64, on: bool) -> Vec<u8> {
    let mut a = vec![0, 0, 0, 0, 8];
    while id >= 128 {
        a.push((id as u8) | 128);
        id >>= 7;
    }
    a.push(id as u8);
    a.extend_from_slice(&[0x82, 1, 25, 8, 3, 18, 21, 4, 0, 0, 0, 128, on as u8]);
    a.extend_from_slice(&[0; 15]);
    let n = (a.len() - 4) as u32;
    a[..4].copy_from_slice(&n.to_le_bytes());
    a
}
pub fn audio(b: &[u8]) -> Option<&[u8]> {
    if b.len() == 61
        && matches!(b[0], 6..=8)
        && b[1] == 1
        && matches!(b[2], 8 | 56 | 200 | 248)
        && b[3..6] == [173, 0, 0]
    {
        Some(&b[3..60])
    } else {
        None
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn protocol() {
        for on in [true, false] {
            let a = encode(2, on);
            assert_eq!(a.len(), 34);
            assert_eq!(&a[0..6], &[30, 0, 0, 0, 8, 2]);
            assert_eq!(&a[13..19], &[4, 0, 0, 0, 128, on as u8]);
            assert_eq!(&a[19..], &[0; 15]);
        }
        assert_eq!(encode(128, true)[5..7], [128, 1]);
    }
    #[test]
    fn payload() {
        let mut a = [0; 61];
        a[..4].copy_from_slice(&[7, 1, 56, 173]);
        assert_eq!(audio(&a).unwrap().len(), 57);
        assert!(audio(&a[1..]).is_none());
    }
}
