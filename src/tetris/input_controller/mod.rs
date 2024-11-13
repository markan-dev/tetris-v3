pub(crate) use action::*;
pub(crate) use input_keys::*;

mod action;
mod input_keys;

use std::{collections::HashMap, hash::Hash, process::Output, time::Duration};

use crate::tetris::core::Vector2I;

pub type InputGetter<T> = Box<dyn Fn() -> Option<T>>;
pub trait KeyCode: Hash + Eq + Copy {}

pub struct InputController<T> {
    input_code_to_action: HashMap<T, Action>,
    input_getter: InputGetter<T>,
}

impl<T> InputController<T>
where
    T: KeyCode,
{
    pub fn new(
        input_map: &'static InputKeys<T>,
        input_getter: InputGetter<T>,
    ) -> Self {
        Self {
            input_code_to_action: Self::create_input_code_to_action(input_map),
            input_getter,
        }
    }

    pub fn get_input_action(&self) -> Option<Action> {
        let key_code = (self.input_getter)()?;
        self.input_code_to_action.get(&key_code).cloned()
    }

    fn create_input_code_to_action(
        input_map: &'static InputKeys<T>,
    ) -> HashMap<T, Action> {
        HashMap::from([
            (
                input_map.move_left,
                Action::Game(GameAction::Move(Vector2I::LEFT)),
            ),
            (
                input_map.move_down,
                Action::Game(GameAction::Move(Vector2I::BOTTOM)),
            ),
            (
                input_map.move_right,
                Action::Game(GameAction::Move(Vector2I::RIGHT)),
            ),
            (
                input_map.rotate_clockwise,
                Action::Game(GameAction::Rotate(false)),
            ),
            (
                input_map.rotate_counter_clockwise,
                Action::Game(GameAction::Rotate(true)),
            ),
            (
                input_map.hard_drop,
                Action::Game(GameAction::HardDrop(false)),
            ),
            (
                input_map.locking_hard_drop,
                Action::Game(GameAction::HardDrop(true)),
            ),
            (input_map.hold, Action::Game(GameAction::Hold)),
            (input_map.play, Action::State(StateAction::Play)),
            (input_map.pause, Action::State(StateAction::Pause)),
            (input_map.resume, Action::State(StateAction::Resume)),
            (input_map.quit, Action::Quit),
        ])
    }
}
