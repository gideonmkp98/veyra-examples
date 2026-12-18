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
}

pub fn bindings() -> InputMap<Action> {
    use Action::*;
    let mut map = InputMap::new();
    map.bind(Left, Key::A)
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
    map
}

pub fn read(map: &InputMap<Action>, input: &Input) -> Controls {
    use Action::*;
    let pressed = |action| map.is_just_pressed(input, action);
    let movement = map.axis_vec2(input, Left, Right, Up, Down);
    Controls {
        x: movement.x,
        y: movement.y,
        adjust: i32::from(pressed(Right)) - i32::from(pressed(Left)),
        run: map.is_down(input, Run),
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
