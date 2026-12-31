use veyra::{Color, Renderer};

pub const PALETTES: [(&str, [u32; 4]); 6] = [
    ("Schemer", [0x272356, 0x9665ba, 0xffac89, 0x151932]),
    ("Noorderlicht", [0x102e52, 0x279a9b, 0x96edc1, 0x0b2433]),
    ("Zonnegloed", [0x582c60, 0xe56464, 0xffd485, 0x321f39]),
    ("IJsblauw", [0x243883, 0x619ddd, 0xbaefff, 0x101f41]),
    ("Rozenkwarts", [0x54254e, 0xc96a98, 0xffcec1, 0x32172e]),
    ("Mist", [0x374460, 0x8397b3, 0xe8edfa, 0x242b3f]),
];

pub fn draw(c: &mut (impl Renderer + ?Sized), palette: usize, altitude: f32, stars: bool) {
    let [sky, mid, glow, shadow] = PALETTES[palette].1.map(Color::hex);
    let moon = Color::hex(0xffefd0);
    for row in 0..128 {
        let y = 62. + row as f32;
        let (a, b, t) = match row {
            0..=45 => (sky, mid, row as f32 / 46.),
            46..=85 => (mid, glow, (row - 46) as f32 / 40.),
            _ => (mid, sky, (row - 86) as f32 / 42.),
        };
        c.fill_rect(
            28.,
            y,
            278.,
            1.,
            Color::hex(
                b.with_alpha((t * 255.) as u8)
                    .blend_over_rgb(a.to_rgb_u32()),
            ),
        );
    }
    if stars {
        for i in 0..56 {
            let x = 32. + ((i * 71) % 268) as f32;
            let y = 65. + ((i * i * 23 + i * 7) % 52) as f32;
            c.fill_rect(x, y, 1., 1., moon);
            if i % 11 == 0 {
                c.fill_rect(x - 1., y, 3., 1., moon);
                c.fill_rect(x, y - 1., 1., 3., moon);
            }
        }
    }
    for y in -15..=15 {
        let half = ((225 - y * y) as f32).sqrt().round();
        c.fill_rect(
            222. - half,
            128. - altitude * 46. + y as f32,
            half * 2. + 1.,
            1.,
            moon,
        );
    }
    for i in 0..139 {
        let x = 28. + 2. * i as f32;
        let d = (i as f32 - 97.).abs();
        let h = (d * 0.36 + 9. + (x * 0.07).sin() * 7. + (x * 0.18).sin() * 2.).max(2.);
        c.fill_rect(x, 148. - h.ceil(), 2., h.ceil(), shadow.with_alpha(160));
        let edge = ((i as f32 - 79.).abs() - 36.).max(0.);
        let hill = (edge * 0.8 + (x * 0.09).sin() * 3.).max(0.).ceil();
        if hill > 0. {
            c.fill_rect(x, 148. - hill, 2., hill + 4., shadow);
            if i % 4 == 0 && i > 0 {
                let base = 149. - hill;
                for layer in 0..5 {
                    let w = 1. + layer as f32;
                    c.fill_rect(
                        x - w + 1.,
                        base - 15. + layer as f32 * 3.,
                        w * 2.,
                        4.,
                        shadow,
                    );
                }
            }
        }
    }
    for i in 0..17_u8 {
        let width = (i * 13 % 25 + 6) as f32;
        c.fill_rect(
            222. - width / 2. + (i * 7 % 11) as f32 - 5.,
            151. + i as f32 * 2.,
            width,
            1.,
            moon.with_alpha(180 - i * 8),
        );
    }
}
