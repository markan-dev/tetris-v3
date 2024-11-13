use std::{collections::HashMap, hash::Hash, process::Output, time::Duration};

use crossterm::{
    event::{poll, read, Event, KeyCode},
    terminal::enable_raw_mode,
};

use crate::tetris::Vector2I;

use super::{Action, Controller, GameAction, InputKeys, StateAction};

pub struct ControllerImpl<T> {
    input_code_to_action: HashMap<T, Action>,
    input_getter: Box<dyn Fn() -> Option<T>>,
}

impl<T> ControllerImpl<T>
where
    T: Hash + Eq + Copy,
{
    pub fn new(
        input_map: &'static InputKeys<T>,
        input_getter: Box<dyn Fn() -> Option<T>>,
    ) -> Self {
        Self {
            input_code_to_action: Self::create_input_code_to_action(input_map),
            input_getter,
        }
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
            (input_map.quit, Action::State(StateAction::Quit)),
        ])
    }
}

impl<T> Controller for ControllerImpl<T>
where
    T: Eq + Hash,
{
    fn get_input_action(&self) -> Option<Action> {
        let key_code = (self.input_getter)()?;
        self.input_code_to_action.get(&key_code).cloned()
    }
}
