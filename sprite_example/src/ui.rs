use veyra::{Canvas, Color};
pub const DARK: Color = Color::hex(0x304c46);
pub const CREAM: Color = Color::hex(0xfff0ca);
pub const GOLD: Color = Color::hex(0xffd675);
pub fn text(c: &mut Canvas, value: &str, x: f32, y: f32, scale: f32, color: Color) {
    for (index, ch) in value.chars().enumerate() {
        for (row, bits) in glyph(ch).iter().enumerate() {
            for col in 0..5 {
                if bits & (1 << (4 - col)) != 0 {
                    c.fill_rect(
                        x + (index * 6 + col) as f32 * scale,
                        y + row as f32 * scale,
                        scale,
                        scale,
                        color,
                    );
                }
            }
        }
    }
}
fn glyph(ch: char) -> [u8; 7] {
    match ch {
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'C' => [14, 17, 16, 16, 16, 17, 14],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'G' => [14, 17, 16, 23, 17, 17, 15],
        'H' => [17, 17, 17, 31, 17, 17, 17],
        'I' => [31, 4, 4, 4, 4, 4, 31],
        'J' => [7, 2, 2, 2, 18, 18, 12],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        'N' => [17, 25, 25, 21, 19, 19, 17],
        'O' => [14, 17, 17, 17, 17, 17, 14],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'V' => [17, 17, 17, 17, 17, 10, 4],
        'W' => [17, 17, 17, 21, 21, 21, 10],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '3' => [30, 1, 1, 14, 1, 1, 30],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '5' => [31, 16, 16, 30, 1, 1, 30],
        '6' => [14, 16, 16, 30, 17, 17, 14],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 1, 14],
        '/' => [1, 1, 2, 4, 8, 16, 16],
        '+' => [0, 4, 4, 31, 4, 4, 0],
        '.' => [0, 0, 0, 0, 0, 12, 12],
        _ => [0; 7],
    }
}

pub fn panel_offset(c: &Canvas) -> (f32, f32) {
    (((c.width - 480) / 2) as f32, ((c.height - 320) / 2) as f32)
}

pub fn title(c: &mut Canvas, assets: &crate::catalog::Catalog, row: usize, started: bool) {
    use crate::graphics::renderer::blit;
    let dark = DARK;
    let cream = CREAM;
    let (dx, dy) = panel_offset(c);
    let gold = GOLD;
    let center = |c: &mut Canvas, label: &str, y: f32, size: f32, color| {
        text(
            c,
            label,
            dx + 240. - (label.len() as f32 * 6. - 1.) * size / 2.,
            dy + y,
            size,
            color,
        );
    };
    c.fill_rect(dx + 90., dy + 65., 300., 202., Color::hex(0x203833));
    c.fill_rect(dx + 87., dy + 61., 306., 202., dark);
    c.fill_rect(dx + 90., dy + 64., 300., 196., cream);
    c.fill_rect(dx + 94., dy + 68., 292., 60., dark);
    center(c, "CLOVER CROSSING", 82., 3., gold);
    center(c, "A VEYRA SPRITE JOURNEY", 112., 1., cream);
    blit(
        c,
        &assets.store,
        assets.portrait,
        (dx as i32 + 240, dy as i32 + 61),
        false,
    );
    for (i, label) in [
        if started { "RESUME" } else { "START GAME" },
        "SETTINGS",
        "CONTROLS",
        "PERFORMANCE",
    ]
    .into_iter()
    .enumerate()
    {
        let y = 138. + i as f32 * 25.;
        if i == row {
            c.fill_rect(dx + 119., dy + y - 4., 242., 22., dark);
            blit(
                c,
                &assets.store,
                assets.herb,
                (dx as i32 + 136, (dy + y) as i32 + 13),
                false,
            );
            blit(
                c,
                &assets.store,
                assets.herb,
                (dx as i32 + 344, (dy + y) as i32 + 13),
                true,
            );
        }
        center(c, label, y, 2., if i == row { cream } else { dark });
    }
    center(
        c,
        "W S / SELECT    ENTER / OPEN    ESC / EXIT",
        241.,
        1.,
        dark,
    );
}

/// Cut corners and a small shadow keep the HUD legible over grass and water.
pub fn badge(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32) {
    for (dx, dy, width, height, ink) in [
        (x + 1., y + 2., w, h, 0x243b36),
        (x, y, w, h, 0xffdb94),
        (x + 1., y + 1., w - 2., h - 2., 0x304c46),
    ] {
        let ink = Color::hex(ink);
        c.fill_rect(dx + 3., dy, width - 6., height, ink);
        c.fill_rect(dx + 1., dy + 1., width - 2., height - 2., ink);
        c.fill_rect(dx, dy + 3., width, height - 6., ink);
    }
}
