use veyra::{Canvas, Color};
const INK: Color = Color::hex(0xE5F3FF);
const MUTED: Color = Color::hex(0x798BA6);
const CYAN: Color = Color::hex(0x70F4DA);
const COLORS: [Color; 5] = [
    Color::hex(0xAA8CFF),
    Color::hex(0xDC92DE),
    Color::hex(0xF5AE8E),
    Color::hex(0xF4D887),
    Color::hex(0x70DCCA),
];

// The original neon composition, now driven by live gameplay state.
pub fn draw(c: &mut Canvas, state: &crate::game::State) {
    c.clear(Color::hex(0x101727));
    for i in 0..110 {
        c.fill_rect(
            ((i * 197 + 31) % 960) as f32,
            ((i * 113 + 17) % 640) as f32,
            1.,
            1.,
            Color::hex(0x334056),
        );
    }
    c.fill_rect(32., 30., 32., 32., Color::hex(0x193C40));
    text(c, "V", 38., 35., 3., CYAN);
    text(c, "VEYRA", 76., 31., 2., INK);
    text(c, "ENGINE / ARCADE", 76., 51., 1., MUTED);
    text(c, "BREAK ALL 45", 770., 37., 2., CYAN);
    c.fill_rect(32., 81., 896., 1., Color::hex(0x2A3346));
    text(c, "PRISM BREAK", 32., 104., 5., INK);
    text(
        c,
        "A LITTLE LIGHT. A LOT OF POSSIBILITIES.",
        34.,
        151.,
        1.,
        MUTED,
    );
    text(c, "01 / THE SPECTRUM", 700., 125., 2., CYAN);
    c.fill_rect(32., 188., 636., 372., Color::hex(0x070D19));
    c.stroke_rect(32., 188., 636., 372., 1., Color::hex(0x303C55));
    for x in (48..660).step_by(24) {
        c.fill_rect(x as f32, 190., 1., 368., Color::hex(0x101A2B));
    }
    for y in (204..558).step_by(24) {
        c.fill_rect(34., y as f32, 632., 1., Color::hex(0x101A2B));
    }
    c.fill_rect(32., 212., 2., 94., CYAN);
    c.fill_rect(666., 440., 2., 94., Color::hex(0xAA8CFF));
    for b in state.bricks.iter().filter(|b| b.alive) {
        let color = COLORS[b.row];
        c.fill_rect(b.x - 2., b.y - 2., 62., 27., color.scale_rgb(0.13));
        c.fill_rect(b.x, b.y + 3., 58., 23., color.scale_rgb(0.35));
        c.fill_rect(b.x, b.y, 58., 21., color);
        c.fill_rect(b.x + 2., b.y + 1., 54., 2., INK.scale_rgb(0.85));
        c.fill_rect(b.x + 2., b.y + 17., 54., 3., color.scale_rgb(0.72));
    }
    for (i, (x, y)) in state.trail.iter().enumerate() {
        let t = i as f32 / state.trail.len().max(1) as f32;
        let size = 3. + t * 5.;
        c.fill_rect(
            x - size / 2.,
            y - size / 2.,
            size,
            size,
            CYAN.scale_rgb(0.12 + t * 0.5),
        );
    }
    for p in &state.particles {
        if p.x > 36. && p.x < 662. && p.y > 192. && p.y < 556. {
            c.fill_rect(
                p.x,
                p.y,
                3.,
                3.,
                COLORS[p.row].scale_rgb((p.life / 0.55).clamp(0., 1.)),
            );
        }
    }
    if state.phase != crate::game::Phase::Lost {
        let (x, y) = state.ball;
        c.fill_rect(x - 12., y - 12., 24., 24., Color::hex(0x183E48));
        c.fill_rect(x - 8., y - 8., 16., 16., Color::hex(0x3A938E));
        c.fill_rect(x - 5., y - 5., 10., 10., Color::hex(0xF0FFEF));
    }
    let x = state.paddle - crate::game::PADDLE_W / 2.;
    c.fill_rect(x - 8., 512., 142., 25., Color::hex(0x112A35));
    c.fill_rect(x, 515., 126., 14., Color::hex(0x358D90));
    c.fill_rect(x, 512., 126., 12., CYAN);
    c.fill_rect(x + 8., 513., 110., 2., Color::hex(0xE4FFF5));
    c.fill_rect(x + 52., 516., 22., 3., Color::hex(0x308B85));
    for i in 0..3 {
        c.fill_rect(
            54. + i as f32 * 13.,
            538.,
            7.,
            4.,
            if i < state.lives {
                CYAN
            } else {
                Color::hex(0x28384A)
            },
        );
    }
    let remaining = state.bricks.iter().filter(|b| b.alive).count();
    text(c, &format!("BLOCKS {remaining:02}"), 585., 538., 1., MUTED);
    c.fill_rect(692., 188., 236., 372., Color::hex(0x121C2D));
    c.stroke_rect(692., 188., 236., 372., 1., Color::hex(0x2B384F));
    text(c, "SCORE", 712., 210., 2., MUTED);
    text(c, &format!("{:05}", state.score), 710., 241., 5., INK);
    c.fill_rect(712., 295., 196., 1., Color::hex(0x2B384F));
    text(c, "CHAIN", 712., 316., 2., MUTED);
    text(
        c,
        &format!("X {:02}", state.chain.min(5)),
        712.,
        344.,
        3.,
        CYAN,
    );
    text(c, "SPECTRUM", 712., 391., 2., MUTED);
    for (i, color) in COLORS.iter().enumerate() {
        let alive = state.bricks.iter().any(|b| b.row == i && b.alive);
        c.fill_rect(
            712. + i as f32 * 40.,
            419.,
            34.,
            7.,
            if alive { *color } else { Color::hex(0x293449) },
        );
    }
    text(c, "SESSION BEST", 712., 454., 1., MUTED);
    text(c, &format!("{:05}", state.best), 712., 474., 2., INK);
    text(c, "P / PAUSE", 712., 514., 1., MUTED);
    text(c, "R / RESTART", 712., 533., 1., MUTED);
    use crate::game::Phase;
    let overlay = match state.phase {
        Phase::Ready => Some(("READY TO BREAK", "SPACE / LAUNCH THE BALL")),
        Phase::Paused => Some(("PAUSED", "P / CONTINUE")),
        Phase::Won => Some(("SPECTRUM CLEARED", "SPACE / PLAY AGAIN")),
        Phase::Lost => Some(("GAME OVER", "SPACE / TRY AGAIN")),
        Phase::Playing => None,
    };
    if let Some((title, hint)) = overlay {
        c.fill_rect(142., 397., 416., 77., Color::hex(0x101C2E));
        c.stroke_rect(142., 397., 416., 77., 1., Color::hex(0x40646D));
        let tx = 350. - (title.len() as f32 * 18. - 3.) / 2.;
        text(c, title, tx, 411., 3., INK);
        let hx = 350. - (hint.len() as f32 * 6. - 1.) / 2.;
        text(c, hint, hx, 450., 1., CYAN);
    }
    c.fill_rect(32., 587., 896., 1., Color::hex(0x2A3346));
    c.fill_rect(32., 605., 6., 6., CYAN);
    text(c, "A D / ARROWS TO MOVE", 48., 604., 1., MUTED);
    text(
        c,
        "SPACE / LAUNCH    P / PAUSE    R / RESTART",
        310.,
        604.,
        1.,
        MUTED,
    );
    text(c, "ESC / CLOSE", 858., 604., 1., MUTED);
}
// Nearest-neighbor scaling with centered margins preserves the composition.
pub fn present(source: &Canvas, target: &mut Canvas) {
    target.clear(Color::hex(0x080D17));
    let scale = (target.width as f64 / source.width as f64)
        .min(target.height as f64 / source.height as f64);
    let w = ((source.width as f64 * scale) as usize).max(1);
    let h = ((source.height as f64 * scale) as usize).max(1);
    let left = (target.width - w) / 2;
    let top = (target.height - h) / 2;
    for y in 0..h {
        for x in 0..w {
            target.set_pixel(
                (left + x) as isize,
                (top + y) as isize,
                Color::hex(
                    source.pixels[(y * source.height / h) * source.width + x * source.width / w],
                ),
            );
        }
    }
}
fn text(c: &mut Canvas, value: &str, x: f32, y: f32, scale: f32, color: Color) {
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
