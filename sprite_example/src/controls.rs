use crate::game::Controls;
use veyra::{Input, InputMap, Key, MouseButton};

#[derive(Clone, Copy, Eq, PartialEq, Hash)]
pub enum Action {
    Left,
    Right,
    Up,
    Down,
    Run,
    Interact,
    Map,
    Help,
    Pause,
    Settings,
    Guide,
    Menu,
    Confirm,
    Mine,
    Inventory,
    Carrot,
    Cauliflower,
    Grapes,
}

pub fn bindings() -> InputMap<Action> {
    use Action::*;
    let mut map = InputMap::new();
    map.bind(Inventory, Key::I)
        .bind(Carrot, Key::Digit1)
        .bind(Cauliflower, Key::Digit2)
        .bind(Grapes, Key::Digit3)
        .bind(Left, Key::A)
        .bind(Left, Key::Left)
        .bind(Right, Key::D)
        .bind(Right, Key::Right)
        .bind(Up, Key::W)
        .bind(Up, Key::Up)
        .bind(Down, Key::S)
        .bind(Down, Key::Down)
        .bind(Run, Key::ShiftLeft)
        .bind(Run, Key::ShiftRight)
        .bind(Interact, Key::E)
        .bind(Interact, Key::Space)
        .bind(Mine, Key::F)
        .bind(Mine, MouseButton::Left)
        .bind(Map, Key::M)
        .bind(Help, Key::H)
        .bind(Pause, Key::P)
        .bind(Settings, Key::O)
        .bind(Guide, Key::Q)
        .bind(Menu, Key::Tab)
        .bind(Confirm, Key::Enter)
        .bind(Confirm, Key::Space);
    bind_controller(&mut map);
    map
}

fn bind_controller(map: &mut InputMap<Action>) {
    use Action::*;
    use veyra::GamepadButton as Pad;
    map.bind(Left, Pad::DPadLeft)
        .bind(Right, Pad::DPadRight)
        .bind(Up, Pad::DPadUp)
        .bind(Down, Pad::DPadDown)
        .bind(Confirm, Pad::South)
        .bind(Interact, Pad::South)
        .bind(Menu, Pad::East)
        .bind(Mine, Pad::West)
        .bind(Inventory, Pad::North)
        .bind(Map, Pad::LeftBumper)
        .bind(Guide, Pad::RightBumper)
        .bind(Pause, Pad::Start)
        .bind(Settings, Pad::Select);
}

pub fn read(map: &InputMap<Action>, input: &Input) -> Controls {
    use Action::*;
    let pressed = |action| map.is_just_pressed(input, action);
    let movement = map.axis_vec2(input, Left, Right, Up, Down);
    let movement = if movement == veyra::Vec2::ZERO {
        input.gamepad().left_stick(0.18)
    } else {
        movement
    };
    Controls {
        inventory: pressed(Inventory),
        seed: [Carrot, Cauliflower, Grapes].into_iter().position(pressed),
        x: movement.x,
        y: movement.y,
        adjust: i32::from(pressed(Right)) - i32::from(pressed(Left)),
        run: map.is_down(input, Run) || input.gamepad().right_trigger() > 0.5,
        interact: pressed(Interact),
        mine: pressed(Mine),
        map: pressed(Map),
        help: pressed(Help),
        pause: pressed(Pause),
        settings: pressed(Settings),
        guide: pressed(Guide),
        menu: pressed(Menu),
        confirm: pressed(Confirm),
        select: i32::from(pressed(Down)) - i32::from(pressed(Up)),
        toggle: pressed(Confirm) || pressed(Left) || pressed(Right),
    }
}

pub(crate) const REBIND: [(&str, Action, Key); 6] = [
    ("LEFT", Action::Left, Key::A),
    ("RIGHT", Action::Right, Key::D),
    ("UP", Action::Up, Key::W),
    ("DOWN", Action::Down, Key::S),
    ("USE", Action::Interact, Key::E),
    ("MINE", Action::Mine, Key::F),
];

pub(crate) fn configured(options: &veyra::Settings) -> InputMap<Action> {
    let mut map = bindings();
    for (name, action, _) in REBIND {
        options.apply_binding(name, &mut map, action);
    }
    bind_controller(&mut map);
    map
}

pub(crate) fn hint<'a>(map: &InputMap<Action>, text: &'a str) -> std::borrow::Cow<'a, str> {
    let action = if text.starts_with("E /") {
        Action::Interact
    } else if text.starts_with("F /") {
        Action::Mine
    } else {
        return text.into();
    };
    match map.bindings(action).first() {
        Some(veyra::Binding::Key(key)) => format!("{key:?}{}", &text[1..]).into(),
        _ => text.into(),
    }
}
