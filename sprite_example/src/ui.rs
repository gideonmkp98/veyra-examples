use veyra::{Canvas, Color, Rect, TextStyle, Ui, UiControl, UiLayout, UiTheme, Vec2};
pub const DARK: Color = Color::hex(0x304c46);
pub const CREAM: Color = Color::hex(0xfff0ca);
pub const GOLD: Color = Color::hex(0xffd675);
pub fn text(c: &mut Canvas, value: &str, x: f32, y: f32, scale: f32, color: Color) {
    c.draw_text_styled(
        value,
        Vec2::new(x, y),
        TextStyle::new(color).with_scale(scale as u32),
    );
}

pub fn theme() -> UiTheme {
    UiTheme {
        panel: DARK,
        button: Color::hex(0x203833),
        button_hover: Color::hex(0x40655a),
        button_pressed: Color::hex(0x182e29),
        accent: GOLD,
        border: Color::hex(0x708e76),
        text: CREAM,
        font_scale: 1,
        ..UiTheme::dark()
    }
}

pub fn panel_offset(c: &Canvas) -> (f32, f32) {
    (((c.width - 480) / 2) as f32, ((c.height - 320) / 2) as f32)
}

pub fn titles(c: &Canvas) -> [UiControl; 4] {
    let (x, y) = panel_offset(c);
    let mut list = UiLayout::vertical(Rect::new(x + 109., y + 123., 262., 117.))
        .with_spacing(4.)
        .with_padding(3.);
    std::array::from_fn(|i| UiControl::new(10 + i as u64, list.next_rect(25.)))
}

pub fn dialog_offset(c: &Canvas, u: &Ui) -> (f32, f32) {
    let size = u.logical_size(c);
    ((size.x - 480.) * 0.5, (size.y - 320.) * 0.5)
}

pub fn settings(c: &Canvas, u: &Ui) -> [UiControl; 7] {
    let (x, y) = dialog_offset(c, u);
    let mut list = UiLayout::vertical(Rect::new(x + 78., y + 62., 324., 187.))
        .with_padding(4.)
        .with_spacing(2.);
    std::array::from_fn(|i| UiControl::new(20 + i as u64, list.next_rect(24.)))
}

pub fn title(
    c: &mut Canvas,
    assets: &crate::catalog::Catalog,
    u: &mut Ui,
    row: usize,
    started: bool,
    farm: &str,
    strings: &veyra::Localization,
) {
    let (x, y) = panel_offset(c);
    let items = titles(c);
    u.set_focus(items[row].id);
    let old = u.theme;
    u.theme.panel = CREAM;
    u.theme.border = DARK;
    u.theme.border_width = 3.;
    u.panel(c, Rect::new(x + 87., y + 51., 306., 212.));
    u.theme = old;
    c.fill_rect(x + 94., y + 58., 292., 62., DARK);
    c.draw_sprite(
        &assets.store,
        assets.portrait,
        Vec2::new(x + 240., y + 51.),
        false,
    );
    let center = |c: &mut Canvas, t: &str, top: f32, size: f32, color| {
        text(
            c,
            t,
            x + 240. - (t.chars().count() as f32 * 6. - 1.) * size / 2.,
            y + top,
            size,
            color,
        )
    };
    center(c, "CLOVER CROSSING", 76., 3., GOLD);
    center(c, farm, 105., 1., CREAM);
    for (i, label) in [
        if started { "RESUME" } else { "START GAME" },
        "SETTINGS",
        "CONTROLS",
        "PERFORMANCE",
    ]
    .into_iter()
    .enumerate()
    {
        u.theme.font_scale = 2;
        u.theme.button = CREAM;
        u.theme.border = CREAM;
        u.theme.text = if i == row || u.is_hovered(items[i].id) || u.is_active(items[i].id) {
            CREAM
        } else {
            DARK
        };
        u.button(c, items[i], strings.text(label));
        if i == row {
            for (px, flip) in [(132., false), (348., true)] {
                c.draw_sprite(
                    &assets.store,
                    assets.herb,
                    Vec2::new(x + px, items[i].bounds.y + 18.),
                    flip,
                );
            }
        }
    }
    u.theme = old;
    center(
        c,
        strings.text("W S / SELECT    ENTER / OPEN    ESC / EXIT"),
        244.,
        1.,
        DARK,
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
