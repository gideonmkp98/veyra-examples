mod art;

use veyra::{
    Animation, Animator, AssetStore, Camera2D, Canvas, Color, Game, Input, Key, PixelViewport,
    Rect, Scene, SceneAction, SceneStack, SlideDirection, SpriteDraw, Transition, Ui, UiControl,
    UiTheme, Vec2, WindowConfig, move_and_slide, run_game,
};

const WIDTH: usize = 384;
const HEIGHT: usize = 216;
const WORLD: Rect = Rect::new(0., 0., 480., 216.);
const WALK: Rect = Rect::new(19., 94., 442., 87.);
const TREES: [(i32, i32); 6] = [
    (65, 113),
    (133, 163),
    (214, 106),
    (301, 167),
    (347, 102),
    (444, 160),
];

struct Journey {
    assets: AssetStore,
    walking: Animation,
    view: PixelViewport,
    crossings: usize,
    effect: usize,
}

impl Journey {
    fn new() -> Self {
        let mut assets = AssetStore::default();
        let walking = art::traveller(&mut assets);
        Self {
            assets,
            walking,
            view: PixelViewport::new(WIDTH, HEIGHT, 1152, 648),
            crossings: 0,
            effect: 0,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Place {
    Vale,
    Bay,
}

impl Place {
    fn door(self) -> Vec2 {
        Vec2::new(if self == Self::Vale { 392. } else { 102. }, 96.)
    }
    fn other(self) -> Self {
        if self == Self::Vale {
            Self::Bay
        } else {
            Self::Vale
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Vale => "Zonvallei",
            Self::Bay => "Maanbaai",
        }
    }
}

struct Room {
    place: Place,
    player: Vec2,
    camera: Camera2D,
    walking: Animator,
    left: bool,
    seconds: f32,
}

impl Room {
    fn new(place: Place, spawn: Vec2) -> Self {
        Self {
            place,
            player: spawn,
            camera: Camera2D::from_size(WIDTH, HEIGHT)
                .with_bounds(WORLD)
                .with_center(spawn),
            walking: Animator::new(),
            left: place == Place::Bay,
            seconds: 0.,
        }
    }

    fn near_door(&self) -> bool {
        self.player.distance_to(self.place.door()) <= 31.
    }

    fn walk(&mut self, direction: Vec2, dt: f32) {
        let obstacles = TREES.map(|(x, y)| Rect::new(x as f32 - 6., y as f32 - 7., 12., 8.));
        let result = move_and_slide(
            Rect::centered(self.player, Vec2::new(10., 6.)),
            direction.normalized() * (dt * 84.),
            &obstacles,
            Some(WALK),
        );
        self.player = result.center();
        if result.applied.length_squared() > 0. {
            self.walking.update(dt);
        } else {
            self.walking.reset();
        }
        if direction.x != 0. {
            self.left = direction.x < 0.;
        }
        self.camera.follow(self.player, 10., dt);
    }

    fn travel(&self, journey: &mut Journey) -> SceneAction<Journey> {
        let next = self.place.other();
        let spawn = next.door() + Vec2::new(0., 23.);
        journey.crossings += 1;
        let direction = if next == Place::Bay {
            SlideDirection::Left
        } else {
            SlideDirection::Right
        };
        let transition = match journey.effect {
            0 => Transition::fade(0.55),
            1 => Transition::crossfade(0.5),
            _ => Transition::slide(0.42, direction),
        };
        SceneAction::replace(Self::new(next, spawn)).with_transition(transition)
    }
}

impl Scene<Journey> for Room {
    fn update(&mut self, journey: &mut Journey, dt: f32, input: &Input) -> SceneAction<Journey> {
        if input.is_key_just_pressed(Key::Escape) {
            return SceneAction::push(Pause::new());
        }
        if !input.is_focused() {
            return SceneAction::stay();
        }
        self.seconds += dt;
        let axis = |a, b| {
            if input.is_key_down(a) || input.is_key_down(b) {
                1.
            } else {
                0.
            }
        };
        self.walk(
            Vec2::new(
                axis(Key::D, Key::Right) - axis(Key::A, Key::Left),
                axis(Key::S, Key::Down) - axis(Key::W, Key::Up),
            ),
            dt,
        );
        if self.near_door() && input.is_key_just_pressed(Key::E) {
            return self.travel(journey);
        }
        SceneAction::stay()
    }

    fn draw(&mut self, journey: &Journey, c: &mut Canvas) {
        let offset = self.camera.pixel_offset().x as i32;
        let night = self.place == Place::Bay;
        art::landscape(c, offset, night, self.place.door().x as i32, self.seconds);
        for front in [false, true] {
            for (x, y) in TREES {
                if (y as f32 > self.player.y) == front {
                    art::tree(c, x - offset, y, night);
                }
            }
            if !front {
                let p = self.camera.world_to_screen(self.player);
                c.fill_rect(p.x - 8., p.y - 2., 16., 4., Color::BLACK.with_alpha(80));
                let sprite = self.walking.sprite(&journey.walking);
                c.draw_sprite_with_camera(
                    &journey.assets,
                    SpriteDraw::new(sprite, self.player).with_flip_x(self.left),
                    &self.camera,
                );
            }
        }
        art::hud(
            c,
            self.place.name(),
            journey.crossings,
            self.near_door().then(|| self.place.other().name()),
        );
    }
}

const RESUME: UiControl = UiControl::new(1, Rect::new(106., 72., 172., 28.));
const EFFECT: UiControl = UiControl::new(2, Rect::new(106., 106., 172., 28.));
const EXIT: UiControl = UiControl::new(3, Rect::new(106., 140., 172., 28.));
const EFFECTS: [&str; 3] = ["Fade", "Crossfade", "Schuiven"];

struct Pause {
    ui: Ui,
}

impl Pause {
    fn new() -> Self {
        let mut ui = Ui::with_theme(UiTheme {
            accent: Color::hex(0xffcc75),
            panel: Color::hex(0x172540),
            button: Color::hex(0x294363),
            button_hover: Color::hex(0x396171),
            font_scale: 1,
            ..UiTheme::dark()
        });
        ui.set_focus(RESUME.id);
        Self { ui }
    }
}

impl Scene<Journey> for Pause {
    fn is_overlay(&self) -> bool {
        true
    }

    fn update(&mut self, journey: &mut Journey, _: f32, input: &Input) -> SceneAction<Journey> {
        self.ui
            .update_with_viewport(input, &[RESUME, EFFECT, EXIT], journey.view);
        if input.is_key_just_pressed(Key::Escape) || self.ui.clicked(RESUME.id) {
            return SceneAction::pop();
        }
        if self.ui.clicked(EXIT.id) {
            return SceneAction::clear().with_transition(Transition::fade_out(0.3));
        }
        if self.ui.clicked(EFFECT.id) {
            journey.effect = (journey.effect + 1) % EFFECTS.len();
        }
        SceneAction::stay()
    }

    fn draw(&mut self, journey: &Journey, c: &mut Canvas) {
        self.ui.dialog(c, Rect::new(94., 30., 196., 150.), "Pauze");
        self.ui.button(c, RESUME, "Verder");
        self.ui
            .button(c, EFFECT, &format!("Overgang: {}", EFFECTS[journey.effect]));
        self.ui.button(c, EXIT, "Afsluiten");
    }
}

struct Demo {
    scenes: SceneStack<Journey>,
    frame: Canvas,
}

impl Game for Demo {
    fn window_changed(&mut self, w: u32, h: u32, focused: bool) {
        self.scenes.shared_mut().view = PixelViewport::new(WIDTH, HEIGHT, w as usize, h as usize);
        self.scenes
            .window_changed(WIDTH as u32, HEIGHT as u32, focused);
    }

    fn update(&mut self, dt: f32, input: &Input) {
        self.scenes.update(dt, input);
    }

    fn draw(&mut self, canvas: &mut Canvas) {
        self.scenes.draw(&mut self.frame);
        self.frame.present_to(canvas, Color::hex(0x10182a));
    }

    fn exit_requested(&self) -> bool {
        self.scenes.exit_requested()
    }
}

fn main() {
    let mut scenes = SceneStack::new(Journey::new());
    scenes.push(Room::new(Place::Vale, Vec2::new(248., 134.)));
    run_game(
        WindowConfig::new("Veyra | Twee werelden", 1152, 648).with_close_on_escape(false),
        Demo {
            scenes,
            frame: Canvas::new(WIDTH, HEIGHT),
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_destinations_are_reachable_and_keep_progress() {
        let mut game = Journey::new();
        let mut room = Room::new(Place::Vale, Vec2::new(248., 134.));
        for _ in 0..17 {
            room.walk(Vec2::new(1., 0.), 0.1);
        }
        for _ in 0..3 {
            room.walk(Vec2::new(0., -1.), 0.1);
        }
        assert!(room.near_door());
        let action = room.travel(&mut game);
        let mut stack = SceneStack::new(game);
        stack.push(room);
        stack.apply(action);
        assert!(stack.is_transitioning());
        assert_eq!(stack.shared().crossings, 1);
        let mut bay = Room::new(Place::Bay, Vec2::new(230., 134.));
        for _ in 0..15 {
            bay.walk(Vec2::new(-1., 0.), 0.1);
        }
        for _ in 0..3 {
            bay.walk(Vec2::new(0., -1.), 0.1);
        }
        assert!(bay.near_door());
        let back = bay.travel(stack.shared_mut());
        stack.apply(back);
        assert_eq!(stack.shared().crossings, 2);
    }

    #[test]
    fn tree_trunks_block_the_player() {
        let mut room = Room::new(Place::Vale, Vec2::new(214., 135.));
        for _ in 0..10 {
            room.walk(Vec2::new(0., -1.), 0.1);
        }
        assert!((109.9..110.1).contains(&room.player.y));
    }

    #[test]
    fn pause_preserves_the_world_and_return_spawn_is_visible() {
        let mut stack = SceneStack::new(Journey::new());
        let mut c = Canvas::new(WIDTH, HEIGHT);
        let room = Room::new(Place::Vale, Vec2::new(392., 110.));
        let action = room.travel(stack.shared_mut());
        stack.push(room);
        stack.draw(&mut c);
        stack.apply(action);
        stack.update(1., &Input::new());
        stack.draw(&mut c);
        let bay = c.pixels.clone();
        let sprite_pixel = |p: &u32| *p == 0xc73939;
        assert!(bay[101 * WIDTH..121 * WIDTH].iter().any(sprite_pixel));
        stack.push(Pause::new());
        stack.draw(&mut c);
        assert_ne!(bay, c.pixels);
        stack.pop();
        stack.draw(&mut c);
        assert_eq!(bay, c.pixels);
        assert_eq!(stack.shared().crossings, 1);
    }
}
