use veyra::{Canvas, Color, Game, Input, Key, MouseButton, Rect, Vec2, WindowConfig, run_game};

const COLORS: [Color; 4] = [
    Color::hex(0x70F4DA),
    Color::hex(0xAA8CFF),
    Color::hex(0xF4D887),
    Color::hex(0xF5AE8E),
];

struct Sandbox {
    player_pos: Vec2,
    player_size: f32,
    color_index: usize,
    cursor_pos: Vec2,
    cursor_down: bool,
    marker: Option<Vec2>,
}

impl Sandbox {
    fn new() -> Self {
        Self {
            player_pos: Vec2::new(480.0, 320.0),
            player_size: 40.0,
            color_index: 0,
            cursor_pos: Vec2::ZERO,
            cursor_down: false,
            marker: None,
        }
    }
}

impl Game for Sandbox {
    fn update(&mut self, dt: f32, input: &Input) {
        let mut dir = Vec2::ZERO;

        if input.is_key_down(Key::W) || input.is_key_down(Key::Up) {
            dir += Vec2::UP;
        }
        if input.is_key_down(Key::S) || input.is_key_down(Key::Down) {
            dir += Vec2::DOWN;
        }
        if input.is_key_down(Key::A) || input.is_key_down(Key::Left) {
            dir += Vec2::LEFT;
        }
        if input.is_key_down(Key::D) || input.is_key_down(Key::Right) {
            dir += Vec2::RIGHT;
        }

        self.player_pos += dir.normalized() * 280.0 * dt;

        if input.is_key_just_pressed(Key::Space) {
            self.color_index = (self.color_index + 1) % COLORS.len();
        }

        if input.scroll_y() != 0.0 {
            self.player_size = (self.player_size + input.scroll_y() * 4.0).clamp(12.0, 140.0);
        }

        self.cursor_pos = input.mouse_vec();
        self.cursor_down = input.is_mouse_down(MouseButton::Left);

        if input.is_mouse_just_pressed(MouseButton::Left) {
            self.marker = Some(self.cursor_pos);
        }
    }

    fn draw(&mut self, canvas: &mut Canvas) {
        canvas.clear(Color::hex(0x101727));

        if let Some(marker) = self.marker {
            canvas.stroke_bounds(
                Rect::centered(marker, Vec2::splat(24.0)),
                2.0,
                Color::hex(0xF4D887),
            );
        }

        canvas.fill_bounds(
            Rect::centered(self.player_pos, Vec2::splat(self.player_size)),
            COLORS[self.color_index],
        );

        let cursor_color = if self.cursor_down {
            Color::hex(0xE5F3FF)
        } else {
            Color::hex(0x798BA6)
        };
        canvas.stroke_bounds(
            Rect::centered(self.cursor_pos, Vec2::splat(12.0)),
            2.0,
            cursor_color,
        );
    }
}

fn main() {
    run_game(
        WindowConfig::new("Veyra Engine | Input & Game Loop Sandbox", 960, 640),
        Sandbox::new(),
    );
}
