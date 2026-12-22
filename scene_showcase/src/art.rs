use veyra::{Animation, AssetStore, Canvas, Color, TextStyle, Texture, Vec2};

pub fn traveller(assets: &mut AssetStore) -> Animation {
    let pattern = [
        "     ooooo    ",
        "    orrrrro   ",
        "   orhhrrrro  ",
        "  orrrrrrrro  ",
        " orrroooooooo ",
        " orrofffffooo ",
        " orrofwoffofo ",
        "  orofffffofo ",
        "   ooddddfoo  ",
        "  orhhhhhro   ",
        "orroorrrrobo  ",
        "roooboobbbfo  ",
        "  ofbbyyybo   ",
        "   obbbbboo   ",
        "   ooooooo    ",
    ];
    let frames = (0..4)
        .map(|phase| {
            let mut pixels = vec![0; 14 * 19];
            let lift = usize::from(phase % 2 == 1);
            for (y, row) in pattern.iter().enumerate() {
                for (x, b) in row.bytes().enumerate() {
                    let rgb = match b {
                        b'o' => 0x202039,
                        b'r' => 0xc73939,
                        b'h' => 0xff8151,
                        b'f' => 0xffcf97,
                        b'd' => 0xd48458,
                        b'w' => 0xffffff,
                        b'b' => 0x49769b,
                        b'y' => 0xffda73,
                        _ => continue,
                    };
                    pixels[(y + 1 - lift) * 14 + x] = 0xff000000 | rgb;
                }
            }
            for foot in 0..2 {
                let stride = if phase == 1 { 1 } else { 0 };
                let x = 4 + foot * 4 + stride * foot * 2 - stride;
                for y in 15..19 - usize::from(phase == 3 && foot == 1) {
                    pixels[y * 14 + x..y * 14 + x + 3].fill(0xff242138);
                }
            }
            let id = assets.insert_texture(Texture {
                width: 14,
                height: 19,
                pixels,
            });
            assets.full_sprite(id, (7, 18)).unwrap()
        })
        .collect();
    Animation::new(frames, 9.).unwrap()
}

fn block(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, rgb: u32) {
    c.fill_rect(x as f32, y as f32, w as f32, h as f32, Color::hex(rgb));
}

fn disk(c: &mut Canvas, x: i32, y: i32, r: i32, rgb: u32) {
    for dy in -r..=r {
        let d = ((r * r - dy * dy) as f32).sqrt() as i32;
        block(c, x - d, y + dy, 2 * d + 1, 1, rgb);
    }
}

fn noise(i: i32) -> i32 {
    let a = (i as u32).wrapping_mul(0x9e3779b9);
    ((a ^ (a >> 16)) & 0x7fffffff) as i32
}

pub fn landscape(c: &mut Canvas, offset: i32, night: bool, door: i32, time: f32) {
    let (sky, haze, mountain, forest, grass, leaf, path, edge, water, foam) = if night {
        (
            0x192552, 0x9667a6, 0x454985, 0x283966, 0x35646a, 0x5b9b91, 0x827692, 0x555576,
            0x223e69, 0x588fba,
        )
    } else {
        (
            0x61b8d0, 0xffe6a1, 0x77aeae, 0x397d78, 0x83b659, 0xb7d972, 0xeab770, 0xb37c54,
            0x307e96, 0x8ddac4,
        )
    };
    for i in 0..16 {
        let rgb = Color::hex(haze)
            .with_alpha((i * 16) as u8)
            .blend_over_rgb(sky);
        block(c, 0, i * 5, 384, 5, rgb);
    }
    let sun = 118 - offset / 4;
    disk(c, sun, 38, 19, if night { 0x9c9bcb } else { 0xffdb87 });
    disk(c, sun, 38, 15, if night { 0xe3f4ff } else { 0xfff4bd });
    if night {
        for i in 0..60 {
            block(c, noise(i) % 384, noise(i + 31) % 48, 1, 1, 0xffefcd);
        }
    } else {
        for (x, y) in [(45, 34), (190, 22), (265, 46), (346, 17)] {
            let x = x - offset / 6;
            block(c, x, y, 39, 3, 0xffefcc);
            block(c, x + 8, y - 4, 17, 5, 0xffefcc);
            block(c, x + 14, y - 7, 8, 4, 0xffefcc);
        }
    }
    for i in 0..192 {
        let x = i * 2;
        let d = (x + offset / 3 + 22).rem_euclid(104);
        let y = 36 + (d - 52).abs() * 2 / 3 + noise(i) % 3;
        block(c, x, y, 2, 83 - y, mountain);
        if y < 46 {
            block(
                c,
                x,
                y,
                2,
                3 + noise(i + 6) % 4,
                if night { 0x8586b7 } else { 0xe1eccc },
            );
        }
        let h = 64 + (((x + offset / 2) as f32 * 0.051).sin() * 6.) as i32 + noise(i + 8) % 5;
        block(c, x, h, 2, 88 - h, forest);
    }
    for i in 0..51 {
        let x = i * 8 - offset / 2;
        let y = 58 + noise(i + 7) % 17;
        for layer in 0..7 {
            block(c, x - layer, y + layer * 3, 1 + layer * 2, 4, forest);
        }
    }
    block(c, 0, 81, 384, 112, grass);
    block(c, 0, 81, 384, 3, leaf);
    for i in 0..640 {
        let x = noise(i) % 480 - offset;
        let y = 86 + noise(i + 77) % 101;
        block(
            c,
            x,
            y,
            2 + noise(i + 20) % 4,
            1,
            if i % 3 == 0 { forest } else { leaf },
        );
        if i % 7 == 0 {
            block(
                c,
                x + 1,
                y - 2,
                2,
                2,
                if night { 0x89dcda } else { 0xffebb2 },
            );
        }
    }
    for i in 0..120 {
        let x = i * 4 - offset;
        let y = 132 + ((i as f32 * 0.09).sin() * 4.) as i32;
        block(c, x, y - 10, 4, 24, edge);
        block(c, x, y - 10, 4, 21, path);
        block(c, x, y + noise(i) % 16 - 8, 3, 1, edge);
    }
    let gate = door - offset;
    block(c, gate - 14, 93, 28, 40, path);
    for i in 0..5 {
        block(c, gate - 14, 101 + i * 6, 28, 1, edge);
    }
    block(c, 0, 187, 384, 29, water);
    block(c, 0, 184, 384, 5, edge);
    block(c, 0, 183, 384, 2, leaf);
    for i in 0..63 {
        let x = i * 8 - offset;
        block(c, x, 186, 7, 5 + noise(i) % 3, forest);
        block(c, x, 191 + noise(i) % 3, 7, 1, foam);
    }
    for i in 0..62 {
        let wave = ((time * 2. + i as f32).sin() * 4.) as i32;
        block(
            c,
            noise(i) % 480 - offset + wave,
            195 + noise(i + 5) % 20,
            noise(i + 2) % 14 + 3,
            1,
            foam,
        );
    }
    arch(c, gate, night, time);
}

fn arch(c: &mut Canvas, x: i32, night: bool, time: f32) {
    let trim = if night { 0xb4abb5 } else { 0xffd791 };
    let stone = if night { 0x625e82 } else { 0xa66b59 };
    let dark = 0x342b48;
    disk(c, x, 64, 26, dark);
    disk(c, x, 64, 23, stone);
    block(c, x - 26, 64, 52, 34, dark);
    disk(c, x, 64, 15, dark);
    let glow = if night { 0xffae6d } else { 0x62ded1 };
    disk(c, x, 65, 11, glow);
    block(c, x - 11, 65, 23, 30, glow);
    for i in 0..12 {
        let y = 92 - (i * 7 + (time * 15.) as i32) % 29;
        block(c, x - 9 + noise(i) % 18, y, 2, 2, 0xffffda);
    }
    for sign in [-1, 1] {
        let col = x + sign * 20;
        for row in 0..5 {
            block(c, col - 5, 59 + row * 7, 11, 6, stone);
            block(c, col - 5, 59 + row * 7, 2, 6, trim);
        }
        for y in [55, 91] {
            block(c, col - 8, y, 17, 6, dark);
            block(c, col - 7, y, 15, 3, stone);
            block(c, col - 7, y, 15, 1, trim);
        }
        block(c, col - 2, 68, 5, 8, 0xff924a);
        block(c, col - 1, 69, 3, 5, 0xfff4af);
        block(c, col - 3, 66, 7, 2, dark);
    }
    block(c, x - 5, 38, 11, 12, dark);
    block(c, x - 4, 39, 9, 9, trim);
    block(c, x - 2, 41, 5, 5, glow);
    block(c, x - 17, 95, 35, 3, stone);
    block(c, x - 19, 98, 39, 2, trim);
}

pub fn tree(c: &mut Canvas, x: i32, y: i32, night: bool) {
    let (shade, body, light) = if night {
        (0x162443, 0x245369, 0x438489)
    } else {
        (0x215152, 0x33805d, 0x80b74e)
    };
    c.fill_rect(
        (x - 13) as f32,
        (y - 2) as f32,
        27.,
        5.,
        Color::BLACK.with_alpha(65),
    );
    block(c, x - 3, y - 17, 7, 18, 0x563945);
    block(c, x - 2, y - 14, 2, 14, 0xa36b4c);
    for (dy, r) in [(14, 14), (24, 11), (33, 8)] {
        for j in 0..r {
            block(c, x - j, y - dy - r + j, 2 * j + 1, 3, shade);
            if j > 2 {
                block(c, x - j + 1, y - dy - r + j, 2 * j - 3, 1, body);
            }
            if j > 3 {
                block(c, x - j + 1, y - dy - r + j, 3, 1, light);
            }
        }
    }
}

pub fn hud(c: &mut Canvas, title: &str, crossings: usize, target: Option<&str>) {
    let style = TextStyle::new(Color::hex(0xffedc5)).with_scale(1);
    block(c, 8, 8, 97, 19, 0x172540);
    block(c, 8, 8, 3, 19, 0xffca69);
    c.draw_text_styled(title, Vec2::new(18., 14.), style);
    block(c, 296, 8, 80, 19, 0x172540);
    c.draw_text_styled(&format!("Reizen: {crossings}"), Vec2::new(304., 14.), style);
    let prompt = target.map_or("WASD  Lopen    E  Poort    ESC  Pauze".to_owned(), |name| {
        format!("E  Naar {name}")
    });
    let width = prompt.len() as i32 * 6 + 16;
    block(c, 192 - width / 2, 191, width, 17, 0x172540);
    c.draw_text_styled(&prompt, Vec2::new((200 - width / 2) as f32, 196.), style);
}
