use crate::art::*;
use veyra::{Canvas, Color};
const DARK: u32 = 0x354F45;
const CREAM: u32 = 0xFFF0CB;
const GRASS: [u32; 4] = [0x91AD63, 0x98B66B, 0x9EBB70, 0x96B268];

pub fn draw(c: &mut Canvas, state: &crate::game::State) {
    c.clear(Color::hex(0xD6E0CF));
    // Quiet illustrated backdrop and a soft island shadow.
    for y in 45..280 {
        rect(
            c,
            0.,
            y as f32,
            480.,
            1.,
            if y < 160 { 0xD6E0CF } else { 0xD0DCC6 },
        );
    }
    for (x, y) in [(31., 105.), (430., 78.), (402., 229.), (51., 238.)] {
        line(c, (x - 8., y), (x + 8., y), 0xC0CFBB);
        line(c, (x, y - 3.), (x + 16., y - 3.), 0xC0CFBB);
    }
    oval(c, 243., 211., 176., 48., 0xC2CEB5);
    oval(c, 243., 213., 150., 37., 0xB8C6A7);
    // Exposed earth: two faces give the flat tilemap a diorama silhouette.
    poly(
        c,
        &[
            iso(0., 12., 0.),
            iso(12., 12., 0.),
            iso(12., 12., -15.),
            iso(0., 12., -15.),
        ],
        0xAA8056,
    );
    poly(
        c,
        &[
            iso(12., 0., 0.),
            iso(12., 12., 0.),
            iso(12., 12., -15.),
            iso(12., 0., -15.),
        ],
        0x8B6B4E,
    );
    for i in 0..12 {
        let (x, y) = iso(i as f32 + 0.4, 12., -7.);
        rect(c, x, y, 6., 2., 0xC49A69);
        let (x, y) = iso(12., i as f32 + 0.4, -9.);
        rect(c, x, y, 4., 2., 0x765F49);
    }
    for depth in 0..23 {
        for u in 0..12 {
            let v = depth - u;
            if !(0..12).contains(&v) {
                continue;
            }
            tile(
                c,
                u as f32,
                v as f32,
                1.,
                GRASS[((u * 7 + v * 3) % 4) as usize],
            );
            // A branching sandy farm path.
            if u == 5 || (v == 5 && u >= 2) {
                tile(c, u as f32, v as f32, 1., 0xD8BD83);
                let (x, y) = iso(u as f32 + 0.4, v as f32 + 0.6, 0.);
                rect(c, x, y, 3., 1., 0xBEA273);
            } else {
                let (x, y) = iso(u as f32 + 0.3, v as f32 + 0.5, 0.);
                rect(c, x, y - 1., 1., 3., 0x7E9E58);
                rect(c, x + 2., y, 1., 2., 0xACC77C);
            }
        }
    }
    line(c, iso(0., 12., 0.), iso(12., 12., 0.), 0xB5CB7C);
    line(c, iso(12., 0., 0.), iso(12., 12., 0.), 0x718D50);

    // Reeds, stepping stones and the pond are part of the ground layer.
    for (u, v) in [
        (1., 8.),
        (2., 7.),
        (3., 7.),
        (1., 9.),
        (2., 8.),
        (3., 8.),
        (2., 9.),
        (3., 9.),
    ] {
        tile(c, u - 0.1, v - 0.1, 1.2, 0xBEBD87);
    }
    for (u, v) in [
        (1., 8.),
        (2., 7.),
        (3., 7.),
        (1., 9.),
        (2., 8.),
        (3., 8.),
        (2., 9.),
        (3., 9.),
    ] {
        tile(
            c,
            u,
            v,
            1.,
            if (u + v) as i32 % 2 == 0 {
                0x71ACA1
            } else {
                0x7CB9AA
            },
        );
        let (x, y) = iso(u + 0.3, v + 0.5, 0.);
        rect(c, x, y, 9., 1., 0xB0D5BB);
    }
    for (u, v) in [(1., 7.8), (3.8, 9.3), (2.3, 9.8)] {
        let (x, y) = iso(u, v, 0.);
        for dx in [0., 3., 5.] {
            rect(c, x + dx, y - 9., 1., 10., 0x608658);
            rect(c, x + dx, y - 11., 2., 4., 0x8A684B);
        }
    }
    let (x, y) = iso(2.5, 8.5, 0.);
    oval(c, x, y, 5., 2., 0x537F55);
    rect(c, x + 2., y - 3., 3., 3., 0xF5D0B5);

    // Ploughed beds, with three kinds of crops in distinct rows.
    for u in 7..11 {
        for v in 6..10 {
            let p = state.plots[((u - 7) * 4 + v - 6) as usize];
            tile(
                c,
                u as f32,
                v as f32,
                0.94,
                if p.watered { 0x534B3E } else { 0x765B42 },
            );
            for offset in [0.2, 0.5, 0.8] {
                line(
                    c,
                    iso(u as f32 + 0.1, v as f32 + offset, 0.),
                    iso(u as f32 + 0.85, v as f32 + offset, 0.),
                    0xA07A50,
                );
            }
        }
    }
    if let Some(i) = state.target() {
        let p = state.plots[i];
        let points = [
            iso(p.u, p.v, 0.),
            iso(p.u + 1., p.v, 0.),
            iso(p.u + 1., p.v + 1., 0.),
            iso(p.u, p.v + 1., 0.),
        ];
        for j in 0..4 {
            line(c, points[j], points[(j + 1) % 4], 0xFFF0CB);
        }
    }
    fence(c, 0.4, 1.1, 0.4, 5.1, 4);
    fence(c, 6.7, 0.5, 11.5, 0.5, 5);
    // Sort every standing object by its ground depth, including the player.
    let mut objects: Vec<(f32, u8, usize, f32, f32)> = Vec::new();
    for (u, v) in [(1.2, 0.8), (5.5, 0.8), (8., 1.), (10., 1.4), (10.8, 3.2)] {
        objects.push((u + v, 0, 0, u, v));
    }
    objects.push((7.9, 1, 0, 0., 0.));
    for i in 0..3 {
        let (u, v) = (4.2, 2. + i as f32 * 0.35);
        objects.push((u + v, 2, 0, u, v));
    }
    for (u, v) in [(7., 3.), (8., 3.2)] {
        objects.push((u + v, 3, 0, u, v));
    }
    objects.push((10.1, 4, 0, 5.8, 4.3));
    for (i, p) in state.plots.iter().enumerate() {
        if p.crop.is_some() {
            objects.push((p.u + p.v + 1., 5, i, p.u + 0.5, p.v + 0.5));
        }
    }
    objects.push((state.u + state.v, 6, 0, state.u, state.v));
    for (i, (u, v)) in [(4.2, 6.4), (5.8, 8.8), (4.6, 10.)].into_iter().enumerate() {
        let t = state.time * 0.7 + i as f32 * 2.;
        let (u, v) = (u + t.sin() * 0.22, v + t.cos() * 0.22);
        objects.push((u + v, 7, 0, u, v));
    }
    for (i, (u, v)) in [(9.5, 10.8), (10.9, 10.4)].into_iter().enumerate() {
        let u = u + (state.time * 0.4 + i as f32).sin() * 0.16;
        objects.push((u + v, 8, 0, u, v));
    }
    objects.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, kind, index, u, v) in objects {
        match kind {
            0 => tree(c, u, v),
            1 => house(c),
            2 => block(c, u, v, 0.5, 0.25, 4., [0xAD8459, 0x815C3F, 0x694D39]),
            3 => {
                block(c, u, v, 0.8, 0.7, 9., [0xE2C875, 0xC5A357, 0xB39048]);
                let (x, y) = iso(u + 0.4, v + 0.7, 8.);
                rect(c, x, y, 2., 8., 0x937D46);
            }
            4 => sign(c, u, v),
            5 => {
                let p = state.plots[index];
                let plant = p.crop.unwrap();
                let (x, y) = iso(u, v, 0.);
                if p.ready() {
                    crop(c, u - 0.18, v - 0.18, plant.index());
                    crop(c, u + 0.18, v + 0.18, plant.index());
                    if (state.time * 2. + index as f32).sin() > 0.5 {
                        line(c, (x - 2., y - 17.), (x + 2., y - 17.), CREAM);
                        line(c, (x, y - 19.), (x, y - 15.), CREAM);
                    }
                } else {
                    let height = 3. + p.age / plant.seconds() * 7.;
                    rect(c, x, y - height, 1., height, 0x476D40);
                    line(c, (x, y - height + 3.), (x - 3., y - height), 0xB9CB77);
                    line(c, (x, y - height + 3.), (x + 3., y - height), 0x83AC59);
                    if !p.watered {
                        rect(c, x - 1., y - 14., 3., 3., 0x8ABAD1);
                    }
                }
            }
            6 => {
                farmer(c, u, v);
                if state.flash > 0. {
                    let (x, y) = iso(u, v, 0.);
                    oval(c, x + 12., y - 5., 3., 2., 0xB7DADF);
                }
            }
            7 => chicken(c, u, v),
            _ => sheep(c, u, v),
        }
    }
    for (u, v) in [(0.8, 5.7), (1.2, 10.8), (7., 10.8), (10.9, 5.5), (3., 11.)] {
        let (x, y) = iso(u, v, 0.);
        flowers(c, x, y);
    }
    fence(c, 7., 11.7, 11.7, 11.7, 5);
    fence(c, 11.7, 6., 11.7, 11.7, 6);
    // A soft evening palette; interface stays fully readable.
    let dusk = ((state.clock - 70.) / 50.).clamp(0., 1.);
    for pixel in &mut c.pixels {
        let r = (((*pixel >> 16) & 255) as f32 * (1. - dusk * 0.22)) as u32;
        let g = (((*pixel >> 8) & 255) as f32 * (1. - dusk * 0.30)) as u32;
        let b = ((*pixel & 255) as f32 * (1. - dusk * 0.12)) as u32;
        *pixel = (r << 16) | (g << 8) | b;
    }
    interface(c, state);
}
fn tree(c: &mut Canvas, u: f32, v: f32) {
    let (x, y) = iso(u, v, 0.);
    oval(c, x + 4., y + 2., 14., 5., 0x789550);
    rect(c, x - 2., y - 23., 5., 23., 0x795E42);
    rect(c, x - 2., y - 21., 2., 20., 0xA38150);
    line(c, (x, y - 14.), (x - 7., y - 22.), 0x795E42);
    oval(c, x, y - 30., 16., 14., 0x4C7750);
    oval(c, x - 4., y - 35., 13., 12., 0x628D52);
    oval(c, x - 6., y - 39., 9., 7., 0x83A65C);
    oval(c, x + 7., y - 29., 8., 8., 0x5C874D);
    for (dx, dy) in [(-9., -31.), (3., -39.), (8., -25.)] {
        rect(c, x + dx, y + dy, 4., 4., 0xC26C4C);
        rect(c, x + dx, y + dy, 2., 1., 0xF0AD6D);
    }
}
fn house(c: &mut Canvas) {
    tile(c, 1.1, 1.5, 3.5, 0x7D9457);
    block(c, 1.3, 1.4, 3., 2.8, 3., [0xB8AB83, 0x8E886D, 0x78775D]);
    block(c, 1.5, 1.6, 2.6, 2.3, 28., [0xE6D0A0, 0xF3DFB1, 0xC7B286]);
    // Timber framing on the two visible walls.
    for u in [1.5, 2.8, 4.1] {
        line(c, iso(u, 3.91, 2.), iso(u, 3.91, 28.), 0x987754);
    }
    line(c, iso(1.5, 3.92, 5.), iso(4.1, 3.92, 5.), 0xBB9970);
    poly(
        c,
        &[
            iso(2., 3.94, 2.),
            iso(2.65, 3.94, 2.),
            iso(2.65, 3.94, 20.),
            iso(2., 3.94, 20.),
        ],
        0x705D45,
    );
    poly(
        c,
        &[
            iso(2.1, 3.96, 3.),
            iso(2.55, 3.96, 3.),
            iso(2.55, 3.96, 19.),
            iso(2.1, 3.96, 19.),
        ],
        0xA08250,
    );
    let (x, y) = iso(2.5, 3.96, 11.);
    rect(c, x, y, 2., 2., 0xF5D78C);
    poly(
        c,
        &[
            iso(3.1, 3.94, 12.),
            iso(3.8, 3.94, 12.),
            iso(3.8, 3.94, 22.),
            iso(3.1, 3.94, 22.),
        ],
        0x7C7156,
    );
    poly(
        c,
        &[
            iso(3.2, 3.96, 13.),
            iso(3.7, 3.96, 13.),
            iso(3.7, 3.96, 21.),
            iso(3.2, 3.96, 21.),
        ],
        0x83AFAD,
    );
    line(c, iso(3.45, 3.98, 13.), iso(3.45, 3.98, 21.), CREAM);
    line(c, iso(3.2, 3.98, 17.), iso(3.7, 3.98, 17.), CREAM);
    poly(
        c,
        &[
            iso(4.12, 2.2, 12.),
            iso(4.12, 2.95, 12.),
            iso(4.12, 2.95, 22.),
            iso(4.12, 2.2, 22.),
        ],
        0x6E9290,
    );
    line(c, iso(4.13, 2.58, 12.), iso(4.13, 2.58, 22.), CREAM);
    // Gable plus two roof planes; height is projected vertically.
    poly(
        c,
        &[iso(1.3, 4.1, 28.), iso(2.8, 4.1, 45.), iso(4.3, 4.1, 28.)],
        0xE8CAA0,
    );
    poly(
        c,
        &[
            iso(1.2, 1.3, 28.),
            iso(2.8, 1.3, 45.),
            iso(2.8, 4.2, 45.),
            iso(1.2, 4.2, 28.),
        ],
        0xC77E58,
    );
    poly(
        c,
        &[
            iso(2.8, 1.3, 45.),
            iso(4.4, 1.3, 28.),
            iso(4.4, 4.2, 28.),
            iso(2.8, 4.2, 45.),
        ],
        0xA65F48,
    );
    for t in [0.25, 0.5, 0.75] {
        line(
            c,
            iso(1.2 + 1.6 * t, 1.3, 28. + 17. * t),
            iso(1.2 + 1.6 * t, 4.2, 28. + 17. * t),
            0xDE9A69,
        );
        line(
            c,
            iso(2.8 + 1.6 * t, 1.3, 45. - 17. * t),
            iso(2.8 + 1.6 * t, 4.2, 45. - 17. * t),
            0xC17A54,
        );
    }
    line(c, iso(1.2, 4.2, 28.), iso(2.8, 4.2, 45.), 0xF1BA7E);
    line(c, iso(2.8, 4.2, 45.), iso(4.4, 4.2, 28.), 0x713F36);
    let (x, y) = iso(3.4, 1.9, 39.);
    rect(c, x, y - 14., 7., 15., 0x9D7864);
    rect(c, x - 1., y - 15., 9., 3., 0xC6A48A);
    oval(c, x + 2., y - 22., 4., 3., 0xECE8D4);
    oval(c, x + 6., y - 30., 6., 3., 0xE3E5D2);
    block(c, 2., 4., 0.7, 0.5, 2., [0xC2B28B, 0xA5916E, 0x978363]);
}
fn fence(c: &mut Canvas, u: f32, v: f32, end_u: f32, end_v: f32, count: i32) {
    for z in [4., 8.] {
        line(c, iso(u, v, z), iso(end_u, end_v, z), 0x8C7451);
        line(c, iso(u, v, z + 1.), iso(end_u, end_v, z + 1.), 0xD8BF84);
    }
    for i in 0..=count {
        let t = i as f32 / count as f32;
        let (x, y) = iso(u + (end_u - u) * t, v + (end_v - v) * t, 0.);
        rect(c, x - 1., y - 11., 3., 12., 0x9B7C53);
        rect(c, x - 1., y - 11., 2., 10., 0xE5C991);
    }
}
fn crop(c: &mut Canvas, u: f32, v: f32, kind: i32) {
    let (x, y) = iso(u, v, 0.);
    oval(c, x + 1., y + 1., 4., 2., 0x624E38);
    match kind {
        0 => {
            rect(c, x, y - 12., 1., 13., 0xD4B65E);
            line(c, (x, y - 3.), (x - 3., y - 6.), 0x98A258);
            for dy in [5., 8., 11.] {
                rect(c, x - 2., y - dy, 2., 2., 0xE9C568);
                rect(c, x + 1., y - dy - 1., 2., 2., 0xF7DD86);
            }
        }
        1 => {
            oval(c, x, y - 2., 4., 3., 0x517C44);
            oval(c, x - 1., y - 4., 3., 2., 0xA1BB65);
            rect(c, x, y - 4., 1., 4., 0xD0D78B);
        }
        _ => {
            rect(c, x, y - 4., 3., 4., 0xD68A42);
            line(c, (x + 1., y - 4.), (x - 2., y - 9.), 0x5A8D47);
            line(c, (x + 1., y - 4.), (x + 4., y - 8.), 0x5A8D47);
            rect(c, x + 1., y - 10., 1., 7., 0x83A951);
        }
    }
}
fn farmer(c: &mut Canvas, u: f32, v: f32) {
    let (x, y) = iso(u, v, 0.);
    oval(c, x + 1., y + 1., 7., 3., 0x9D995F);
    rect(c, x - 3., y - 6., 3., 6., 0x485F61);
    rect(c, x + 2., y - 6., 3., 6., 0x485F61);
    rect(c, x - 4., y - 1., 4., 2., 0x665342);
    rect(c, x + 2., y - 1., 4., 2., 0x665342);
    rect(c, x - 4., y - 14., 9., 9., 0x779EA0);
    rect(c, x - 2., y - 12., 5., 7., 0x4F777C);
    rect(c, x - 6., y - 12., 2., 7., 0xE1AD79);
    rect(c, x + 5., y - 12., 2., 7., 0xE1AD79);
    rect(c, x - 3., y - 20., 7., 7., 0xEDBD88);
    rect(c, x - 3., y - 20., 2., 4., 0x79543C);
    rect(c, x + 2., y - 17., 1., 1., DARK);
    rect(c, x - 7., y - 22., 15., 3., 0xB79554);
    rect(c, x - 4., y - 27., 9., 6., 0xE1C17C);
    rect(c, x - 4., y - 23., 9., 2., 0xA87548);
    rect(c, x + 7., y - 7., 5., 5., 0x688E97);
    line(c, (x + 11., y - 7.), (x + 15., y - 10.), 0x547C88);
}
fn chicken(c: &mut Canvas, u: f32, v: f32) {
    let (x, y) = iso(u, v, 0.);
    oval(c, x, y + 1., 5., 2., 0x879357);
    rect(c, x - 2., y - 1., 1., 3., 0xAF7A43);
    rect(c, x + 2., y - 1., 1., 3., 0xAF7A43);
    oval(c, x, y - 4., 4., 3., CREAM);
    rect(c, x + 2., y - 9., 4., 5., CREAM);
    rect(c, x + 3., y - 11., 2., 2., 0xBF674A);
    rect(c, x + 6., y - 7., 2., 2., 0xDBA153);
    rect(c, x + 4., y - 8., 1., 1., DARK);
    rect(c, x - 5., y - 7., 2., 4., 0xE6D6AD);
}
fn sheep(c: &mut Canvas, u: f32, v: f32) {
    let (x, y) = iso(u, v, 0.);
    oval(c, x, y + 1., 9., 3., 0x789453);
    for dx in [-5., 4.] {
        rect(c, x + dx, y - 3., 2., 5., 0x705E49);
    }
    oval(c, x, y - 7., 9., 6., 0xD5D5AE);
    oval(c, x - 2., y - 9., 7., 5., 0xF4EACB);
    oval(c, x + 6., y - 9., 5., 7., 0x7A7660);
    rect(c, x + 7., y - 8., 1., 1., CREAM);
    rect(c, x + 5., y - 11., 6., 2., 0xF4EACB);
}
fn flowers(c: &mut Canvas, x: f32, y: f32) {
    for (dx, dy, color) in [
        (0., 0., 0xF4DEA1),
        (5., -3., 0xF2CBAB),
        (-4., -2., 0xF4DEA1),
    ] {
        rect(c, x + dx, y + dy - 3., 1., 4., 0x62844A);
        rect(c, x + dx - 1., y + dy - 5., 3., 3., color);
        rect(c, x + dx, y + dy - 4., 1., 1., 0xC99A56);
    }
}
fn sign(c: &mut Canvas, u: f32, v: f32) {
    let (x, y) = iso(u, v, 0.);
    rect(c, x, y - 12., 2., 13., 0x8B6E47);
    rect(c, x - 6., y - 16., 15., 7., 0xB18D57);
    rect(c, x - 5., y - 15., 13., 1., 0xDFC187);
    line(c, (x - 3., y - 12.), (x + 5., y - 12.), CREAM);
    line(c, (x + 3., y - 14.), (x + 5., y - 12.), CREAM);
}
fn interface(c: &mut Canvas, state: &crate::game::State) {
    text(c, "WILLOWBROOK", 16., 13., 2., DARK);
    text(c, "FARM / A VEYRA WORLD", 17., 32., 1., 0x77836A);
    text(
        c,
        &format!("HARVEST {}/8", state.harvested.min(8)),
        17.,
        49.,
        1.,
        DARK,
    );
    text(
        c,
        if state.harvested >= 8 {
            "GOAL COMPLETE / KEEP FARMING"
        } else {
            "FIRST HARVEST / BONUS 100G"
        },
        17.,
        61.,
        1.,
        0x77836A,
    );
    rect(c, 329., 10., 134., 34., 0xF4EBCF);
    oval(c, 342., 22., 4., 4., 0xD6A450);
    text(
        c,
        &format!("SPRING / DAY {:02}", state.day),
        353.,
        16.,
        1.,
        DARK,
    );
    let minutes = 360 + (state.clock / 120. * 960.) as u32;
    text(
        c,
        &format!("{:02}.{:02}", minutes / 60, minutes % 60),
        341.,
        31.,
        1.,
        0x8C8B6A,
    );
    text(c, &format!("G {}", state.coins), 411., 31., 1., 0x9B7B47);
    rect(c, 16., 274., 448., 31., 0xF3E9CB);
    let hint = if state.message_time > 0. {
        state.message.to_string()
    } else {
        state.hint()
    };
    text(c, &hint, 24., 278., 1., DARK);
    for (i, seed) in [
        crate::game::Crop::Wheat,
        crate::game::Crop::Cabbage,
        crate::game::Crop::Carrot,
    ]
    .iter()
    .enumerate()
    {
        let x = 24. + i as f32 * 104.;
        rect(
            c,
            x - 2.,
            290.,
            98.,
            12.,
            if state.seed == *seed {
                0xD9C08B
            } else {
                0xE5D9B6
            },
        );
        text(c, &format!("{} {}", i + 1, seed.name()), x, 293., 1., DARK);
    }
    text(c, "H / HELP", 363., 293., 1., DARK);
    text(
        c,
        "WASD MOVE / E USE / N SLEEP / P PAUSE / ESC EXIT",
        16.,
        310.,
        1.,
        0x586952,
    );
    if state.help {
        rect(c, 78., 82., 328., 169., 0x354F45);
        rect(c, 81., 85., 322., 163., 0xFFF0CB);
        text(c, "YOUR FIRST HARVEST", 100., 99., 2., DARK);
        let lines = [
            "GROW AND SELL 8 CROPS FOR A 100G BONUS.",
            "WASD OR ARROWS / WALK AROUND",
            "1 2 3 / CHOOSE YOUR SEEDS",
            "E OR SPACE / PLANT. WATER. HARVEST.",
            "WATERED CROPS GROW IN 12 TO 24 SECONDS.",
            "N NEAR THE HOUSE / SLEEP AND GROW",
            "P / PAUSE    H / SHOW THIS GUIDE",
        ];
        for (i, line) in lines.iter().enumerate() {
            text(c, line, 96., 126. + i as f32 * 13., 1., DARK);
        }
        text(c, "ENTER / LET IT GROW", 128., 229., 1., 0x8E7549);
    } else if state.paused {
        rect(c, 151., 130., 178., 48., 0xFFF0CB);
        text(c, "PAUSED", 204., 139., 2., DARK);
        text(c, "P / BACK TO THE FARM", 183., 164., 1., DARK);
    }
}
