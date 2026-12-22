use crate::{art::Art, farm::*};
use veyra::{Canvas, Color};
fn rect(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, k: u32) {
    c.fill_rect(x as _, y as _, w as _, h as _, Color::hex(k))
}
fn oval(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, k: u32) {
    for j in -h..=h {
        let d = (w as f32 * (1. - (j as f32 / (h as f32 + 0.25)).powi(2)).sqrt()).round() as i32;
        rect(c, x - d, y + j, 2 * d + 1, 1, k);
    }
}
fn rnd(i: i32) -> i32 {
    let v = (i as u32 + 1).wrapping_mul(2654435761);
    ((v ^ (v >> 16)) % 65536) as i32
}
fn coast(c: &mut Canvas, t: f32) {
    c.clear(Color::hex(0x228eae));
    for y in 0..240 {
        let dy = (y - 117) as f32 / 86.;
        let noise = (y as f32 * 0.12).sin() * 3.;
        let wave = (t * 2. + y as f32 * 0.24).sin() * 2.;
        for (n, k) in [
            (42, 0x24a4b9),
            (24, 0x30bcc2),
            (13, 0x54d6ca),
            (5, 0xa0f0d7),
            (2, 0xfaffd9),
            (0, 0xf6cb83),
        ] {
            let h = 1. + n as f32 * 0.009;
            let edge = (1. - (dy / h).abs().powf(3.2)).max(0.).powf(0.33) * (153. + n as f32);
            let r = (edge + noise + if n > 0 { wave } else { 0. }) as i32;
            if dy.abs() < h {
                rect(c, 208 - r, y, 2 * r, 1, k);
            }
        }
    }
    for i in 0..450 {
        let x = (rnd(i) + (t * 4.) as i32) % 432;
        let y = rnd(i + 650) % 240;
        if (x - 208).abs() > 146 || !(28..208).contains(&y) {
            let w = 1 + (2. + 2. * (t * 2. + i as f32).sin()) as i32;
            c.fill_rect(
                x as _,
                y as _,
                w as _,
                1.,
                Color::hex(0xccfff5).with_alpha(if i % 6 == 0 { 194 } else { 64 }),
            );
        }
    }
    for y in 38..199 {
        let dy = (y - 118) as f32 / 80.;
        let r = ((1. - dy.abs().powf(3.4)).max(0.).powf(0.32) * 146. + (y as f32 * 0.12).sin() * 3.)
            as i32;
        for (h, k) in [
            (7, 0xcb8353),
            (5, 0x995341),
            (3, 0xe29b54),
            (1, 0x49853a),
            (0, 0x80b940),
        ] {
            rect(c, 208 - r, y + h, 2 * r, 1, k);
        }
    }
    for i in 0..1900 {
        let x = rnd(i) % 290 + 63;
        let y = rnd(i + 334) % 159 + 38;
        if ((x - 208) as f32 / 144.).abs().powf(3.) + ((y - 118) as f32 / 77.).abs().powf(3.) < 1. {
            let k = [0x99c949, 0x72aa39, 0x8bc342, 0x6da63c][i as usize % 4];
            rect(c, x, y, 2 + i % 4, 1, k);
            if i % 4 == 0 {
                rect(c, x + 1, y - 2, 1, 2, k);
            }
        }
    }
    for x in 86..354 {
        let y = if x < 216 {
            115 + ((x - 86) as f32 * 0.036).sin().mul_add(10., 0.) as i32
        } else {
            116
        };
        rect(c, x, y - 6, 1, 15, 0xc58b50);
        rect(c, x, y - 7, 1, 14, 0xefbc70);
    }
    for y in 61..180 {
        rect(c, 209, y, 14, 1, 0xf1bd71);
    }
    for x in 115..315 {
        for y in [70, 171] {
            rect(c, x, y - 5, 1, 11, 0xf1bd71);
        }
    }
    for i in 0..125 {
        let x = 116 + rnd(i) % 198;
        let y = [70, 171][i as usize % 2] + rnd(i + 23) % 10 - 5;
        rect(c, x, y, 2, 1, 0xdda15c);
    }
}
fn beacon(c: &mut Canvas, t: f32) {
    oval(c, 95, 105, 19, 6, 0x578536);
    for i in 0..42 {
        let w = 8 + i / 7;
        let k = if (i + 3) / 10 % 2 == 0 {
            0xfff0cf
        } else {
            0xed5640
        };
        rect(c, 94 - w, 63 + i, 2 * w + 1, 1, 0x583743);
        rect(c, 95 - w, 63 + i, 2 * w - 1, 1, k);
        rect(
            c,
            90 + w,
            63 + i,
            4,
            1,
            if k == 0xed5640 { 0xb83c36 } else { 0xd6ac91 },
        );
    }
    rect(c, 79, 103, 31, 3, 0x583743);
    rect(c, 81, 102, 27, 2, 0xac6a4e);
    rect(c, 89, 93, 9, 12, 0x673e40);
    rect(c, 90, 94, 6, 10, 0x985140);
    rect(c, 94, 99, 1, 1, 0xffdd78);
    for y in [71, 82] {
        rect(c, 91, y, 5, 7, 0x57384a);
        rect(c, 92, y + 1, 2, 4, 0x6ccbd0);
    }
    rect(c, 82, 60, 25, 5, 0x49364a);
    rect(c, 83, 61, 23, 2, 0xe7633d);
    rect(c, 86, 48, 17, 12, 0x523648);
    rect(c, 88, 49, 13, 10, 0xffac43);
    rect(c, 90, 50, 8, 8, 0xffeb89);
    rect(c, 91, 51, 5, 6, 0xfffee1);
    for j in 0..9 {
        rect(c, 83 + j, 48 - j, 23 - 2 * j, 1, 0x613344);
        rect(c, 85 + j, 47 - j, 17 - 2 * j, 1, 0xe74c36);
    }
    rect(c, 94, 33, 1, 9, 0x513b51);
    rect(c, 95, 34, 8, 4, 0xff6647);
    let d = (t * 1.6).cos();
    for j in 0..70 {
        let h = 2 + j / 8;
        c.fill_rect(
            (94. + d * j as f32).round(),
            (54 - h) as _,
            1.,
            (2 * h) as _,
            Color::hex(0xffed8a).with_alpha(((70 - j) as f32 * d.abs()) as u8),
        );
    }
}
fn dock(c: &mut Canvas, f: &Farm) {
    for i in 0..9 {
        let x = 342 + i * 5;
        rect(c, x, 107, 5, 25, 0x744141);
        rect(c, x, 107, 4, 22, 0xc77844);
        rect(c, x, 108, 1, 20, 0xffb965);
    }
    for x in [343, 359, 379] {
        for y in [106, 127] {
            rect(c, x, y, 4, 7, 0x673b3b);
            rect(c, x, y, 4, 3, 0xffbc70);
        }
    }
    let x = 405 + ((1.5 - (f.voyage - 1.5).abs()) * 45.) as i32;
    let y = 120 + (f.time * 2.7).sin().round() as i32;
    oval(c, x, y + 7, 20, 4, 0x198c9b);
    rect(c, x - 1, y - 40, 2, 42, 0x633947);
    rect(c, x + 1, y - 39, 10, 4, 0xf65c48);
    for j in 0..25 {
        rect(
            c,
            x - 3 - j / 2,
            y - 31 + j,
            2 + j / 2,
            1,
            if j > 20 { 0xe7be96 } else { 0xfff4d6 },
        );
        rect(
            c,
            x + 2,
            y - 33 + j,
            1 + j * 2 / 3,
            1,
            if j / 5 % 2 == 0 { 0xf7684b } else { 0xffedcb },
        );
    }
    for j in 0..10 {
        rect(
            c,
            x - 20 + j,
            y - 3 + j,
            40 - 2 * j,
            1,
            [0x69394a, 0xffbb60, 0xea7341, 0xab4435, 0x703849][j as usize / 2],
        );
    }
    for k in [-10, 0, 10] {
        rect(c, x + k, y, 3, 3, 0x492b41);
    }
}
fn sparkle(c: &mut Canvas, x: i32, y: i32, k: u32) {
    rect(c, x - 1, y, 3, 1, k);
    rect(c, x, y - 2, 1, 5, k);
}
pub fn scene(c: &mut Canvas, a: &Art, f: &Farm, hover: Option<usize>, effects: bool) {
    let t = f.time;
    coast(c, t);
    for i in 0..130 {
        let x = 75 + rnd(i) % 263;
        let y = 53 + rnd(i + 93) % 134;
        if (117..318).contains(&x) && (65..179).contains(&y) || (104..129).contains(&y) {
            continue;
        }
        rect(c, x, y, 1, 3, 0x477f35);
        rect(
            c,
            x - 1,
            y,
            3,
            2,
            [0xfff7c9, 0xffb236, 0xff9473][i as usize % 3],
        );
    }
    for &(x, y, b) in &[
        (106, 65, 0),
        (126, 59, 1),
        (161, 56, 0),
        (180, 54, 1),
        (239, 57, 1),
        (270, 59, 0),
        (288, 57, 1),
        (319, 70, 1),
        (330, 89, 0),
        (76, 146, 0),
        (94, 158, 1),
        (338, 161, 0),
        (320, 182, 0),
        (112, 186, 0),
        (142, 192, 0),
        (291, 191, 0),
    ] {
        let w = 16 + 8 * b;
        oval(c, x, y - 2, w, 5, 0x558739);
        a.put(c, a.trees[b as usize], x - w, y - w * 2);
    }
    for x in [124, 156, 228, 260] {
        for y in [49, 176] {
            a.put(c, a.fence, x, y);
        }
    }
    beacon(c, t);
    dock(c, f);
    for (i, x, y) in [
        (1, 103, 95),
        (2, 111, 103),
        (3, 314, 93),
        (1, 323, 96),
        (0, 309, 121),
        (2, 318, 125),
    ] {
        a.put(c, a.props[i], x, y);
    }
    for x in [124, 224] {
        for (d, k) in [(3, 0x65943b), (1, 0x834440), (0, 0xf5ab5d)] {
            rect(c, x, 79 + d, 84, 82, k);
            rect(c, x + 2, 77 + d, 80, 86, k);
        }
        rect(c, x + 2, 79, 80, 82, 0x8d4943);
    }
    for i in 0..32 {
        let (x, y) = point(i);
        let wet = f.plots[i].is_some_and(|p| p.wet);
        rect(
            c,
            x - 9,
            y - 9,
            18,
            18,
            if wet { 0x854648 } else { 0xae6051 },
        );
        a.put(c, a.soil[wet as usize], x - 8, y - 8);
        if f.queue.iter().any(|q| q.0 == i) || Some(i) == hover {
            c.stroke_rect(
                (x - 10) as _,
                (y - 10) as _,
                20.,
                20.,
                1.,
                if Some(i) == hover {
                    Color::WHITE
                } else {
                    Color::hex(0xffda65)
                },
            );
        }
    }
    for (i, p) in f.plots.iter().enumerate() {
        if let Some(p) = p {
            let (x, y) = point(i);
            let s = a.crops[p.kind][(p.growth * 5.) as usize];
            oval(c, x, y + 5, 7, 2, 0x83443f);
            a.put(c, s, x - 8, y + 7 - s.region.height as i32);
            if p.growth >= 1. {
                sparkle(
                    c,
                    x + 6,
                    y - 7 + (t * 4. + i as f32).sin().round() as i32,
                    0xffffa7,
                );
            } else {
                rect(c, x - 6, y + 6, 12, 1, 0x743c41);
                rect(
                    c,
                    x - 6,
                    y + 6,
                    (12. * p.growth) as _,
                    1,
                    if p.wet { 0x6bfaff } else { 0xceff7e },
                );
            }
        }
    }
    let (x, y) = (f.pos.0.round() as i32, f.pos.1.round() as i32);
    oval(c, x, y, 8, 2, 0x75463b);
    let frame = if f.action < 2 {
        (t * 10.) as usize % 3
    } else {
        ((0.32 - f.wait) * 9.) as usize
    };
    a.put(c, a.farmer[f.action][f.face * 3 + frame], x - 16, y - 24);
    if effects {
        for &(i, age, k) in &f.bursts {
            let (x, y) = point(i);
            for j in 0..9 {
                let u = j as f32 * 2.4;
                rect(
                    c,
                    x + (age * 26. * u.sin()) as i32,
                    y + (age * (60. * age - 46. + u.cos() * 22.)) as i32,
                    2,
                    2,
                    k,
                );
            }
        }
        for i in 0..22 {
            let v = i as f32;
            let x = (v * 89. + t * 7.) % 432.;
            let y = (v * 31. + 4. * (t + v).sin()) % 216.;
            rect(c, x as _, y as _, 2, 1, 0xffefa4);
        }
    }
    let (tone, alpha) = match f.day {
        1 | 4 => (0x173b6d, 68),
        2 => (0xff5726, 55),
        5 => (0x282056, 102),
        _ => (0, 0),
    };
    c.fill_rect(0., 0., 432., 240., Color::hex(tone).with_alpha(alpha));
    if effects && f.rain() {
        for i in 0..165 {
            let x = (rnd(i + 165) as f32 - 55. * t).rem_euclid(432.) as i32;
            let y = (rnd(i) as f32 + 190. * t).rem_euclid(240.) as i32;
            for j in 0..3 {
                c.set_pixel(
                    (x - j / 2) as _,
                    (y + j) as _,
                    Color::hex(0xc9f9ff).with_alpha(128),
                );
            }
        }
    }
    if matches!(f.day, 2 | 5) {
        for j in (1..=15).rev() {
            let r = j * 2;
            for y in -r..r {
                let w = ((r * r - y * y) as f32).sqrt();
                c.fill_rect(
                    94. - w,
                    (54 + y) as _,
                    w * 2.,
                    1.,
                    Color::hex(0xffcd62).with_alpha(12),
                );
            }
        }
        if !effects {
            return;
        }
        for i in 0..30 {
            let x = 74 + rnd(i) % 270;
            let y = 53 + rnd(i + 95) % 130;
            if (i as f32 + t * 1.6).sin() > 0.5 {
                sparkle(c, x, y, 0xffe98a);
            }
        }
    }
}
