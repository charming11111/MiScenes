fn rounded(x: f32, y: f32, w: f32, h: f32, r: f32) -> bool {
    let a = (x.abs() - w + r).max(0.);
    let b = (y.abs() - h + r).max(0.);
    a * a + b * b <= r * r
}
fn paint(x: f32, y: f32, small: bool) -> Option<[f32; 3]> {
    if !rounded(x, y, 48., 48., 22.) {
        return None;
    }
    let t = (0.49 + x * 0.004 + y * 0.007).clamp(0., 1.);
    let mut bg = [30. + 54. * t, 160. - 102. * t, 251. - 21. * t];
    let u = x * 0.954 + y * 0.3;
    let v = y * 0.954 - x * 0.3;
    let wide = if small { 20. } else { 18. };
    let shadow =
        ((u - 2.).abs() - wide + 13.).max(0.).powi(2) + ((v - 4.).abs() - 23.).max(0.).powi(2);
    let shade = 1. - ((300. - shadow) / 300.).clamp(0., 1.) * 0.36;
    for a in &mut bg {
        *a *= shade
    }
    if !rounded(u, v, wide, 36., 13.) {
        return Some(bg);
    }
    let white = [255. - t * 21., 255. - t * 14., 255.];
    let navy = [26., 50., 130.];
    let d = u * u + (v + 16.) * (v + 16.);
    if d < if small { 174. } else { 146. } {
        return Some(if d < if small { 28. } else { 21. } {
            [110., 228., 255.]
        } else {
            navy
        });
    }
    if small {
        if rounded(u, v - 13., 4., 10., 4.) {
            return Some(navy);
        }
    } else {
        if rounded(u.abs() - 6., v - 6., 3.2, 3.2, 3.2) {
            return Some(if u < 0. {
                [46., 97., 223.]
            } else {
                [255., 102., 80.]
            });
        }
        if rounded(u, v - 21., 8.5, 3.3, 3.3) {
            return Some(navy);
        }
    }
    Some(white)
}
fn render(n: usize) -> Vec<u8> {
    let mask_stride = n.div_ceil(32) * 4;
    let mut mask = vec![0; n * mask_stride];
    let mut image = vec![];
    for i in [
        40u32,
        n as u32,
        2 * n as u32,
        0x200001,
        0,
        (n * n * 4) as u32,
        0,
        0,
        0,
        0,
    ] {
        image.extend(i.to_le_bytes())
    }
    for y in 0..n {
        for x in 0..n {
            let mut rgb = [0.; 3];
            let mut count = 0;
            let samples = if n < 64 { 12 } else { 6 };
            for j in 0..samples {
                for i in 0..samples {
                    let norm = |a| (a as f32 + 0.5) * 100. / (n * samples) as f32 - 50.;
                    if let Some(c) = paint(norm(x * samples + i), -norm(y * samples + j), n <= 24) {
                        for k in 0..3 {
                            rgb[k] += c[k];
                        }
                        count += 1;
                    }
                }
            }
            if count == 0 {
                mask[y * mask_stride + x / 8] |= 128 >> (x % 8)
            }
            for k in [2, 1, 0] {
                image.push((rgb[k] / count.max(1) as f32).round() as u8);
            }
            image.push(((count * 255 + samples * samples / 2) / (samples * samples)) as u8);
        }
    }
    image.extend(mask);
    image
}
fn main() {
    let sizes = [
        16, 20, 24, 28, 32, 36, 40, 48, 60, 64, 72, 80, 96, 120, 128, 192, 256,
    ];
    let mut header = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut data = vec![];
    for n in sizes {
        let frame = render(n);
        header.extend([n as u8, n as u8, 0, 0, 1, 0, 32, 0]);
        header.extend((frame.len() as u32).to_le_bytes());
        header.extend(((6 + 16 * sizes.len() + data.len()) as u32).to_le_bytes());
        data.extend(frame);
    }
    header.extend(data);
    std::fs::write("assets/MiScenes.ico", header).unwrap();
}
