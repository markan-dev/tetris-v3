pub(crate) use input_keys::*;

mod input_keys;

use std::{collections::HashMap, hash::Hash, process::Output, time::Duration};

use super::{Action, Game, GameAction, StateAction, Vector2I};

pub struct InputMap<T> {
    actions: HashMap<T, Action>,
}

impl<T> InputMap<T>
where
    T: Hash + Eq + Copy,
{
    pub fn new(input_keys: &'static InputKeys<T>) -> Self {
        Self {
            actions: Self::create_input_code_to_action(input_keys),
        }
    }

    pub fn get_action(&self, key_code: Option<T>) -> Option<Action> {
        self.actions.get(&key_code?).cloned()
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
                Action::Game(GameAction::Move(Vector2I::DOWN)),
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
            (input_map.quit, Action::Quit),
        ])
    }
}

#[cfg(test)]
mod tests {
    use crate::tetris::input_map;

    use super::*;

    use pretty_assertions::assert_eq;
    use test_case::test_case;

    #[test_case(
        Some("move_left"),
        Some(Action::Game(GameAction::Move(Vector2I::LEFT)));
        "move_left"
    )]
    #[test_case(
        Some("move_down"),
        Some(Action::Game(GameAction::Move(Vector2I::DOWN)));
        "move_down"
    )]
    #[test_case(
        Some("rotate_clockwise"),
        Some(Action::Game(GameAction::Rotate(false)));
        "rotate_clockwise"
    )]
    #[test_case(
        Some("rotate_counter_clockwise"),
        Some(Action::Game(GameAction::Rotate(true)));
        "rotate_counter_clockwise"
    )]
    #[test_case(
        Some("hard_drop"),
        Some(Action::Game(GameAction::HardDrop(false)));
        "hard_drop"
    )]
    #[test_case(
        Some("locking_hard_drop"),
        Some(Action::Game(GameAction::HardDrop(true)));
        "locking_hard_drop"
    )]
    #[test_case(
        Some("hold"),
        Some(Action::Game(GameAction::Hold));
        "hold"
    )]
    #[test_case(
        Some("play"),
        Some(Action::State(StateAction::Play));
        "play"
    )]
    #[test_case(
        Some("pause"),
        Some(Action::State(StateAction::Pause));
        "pause"
    )]
    #[test_case(
        Some("quit"),
        Some(Action::Quit);
        "quit"
    )]
    #[test_case(
        Some("not exists"),
        None;
        "not exists"
    )]
    fn test_get_action(
        key_code: Option<&str>,
        expected_action: Option<Action>,
    ) {
        const INPUT_KEYS: InputKeys<&str> = InputKeys {
            move_left: "move_left",
            move_down: "move_down",
            move_right: "move_right",
            rotate_clockwise: "rotate_clockwise",
            rotate_counter_clockwise: "rotate_counter_clockwise",
            hard_drop: "hard_drop",
            locking_hard_drop: "locking_hard_drop",
            hold: "hold",
            play: "play",
            pause: "pause",
            quit: "quit",
        };

        let input_map = InputMap::new(&INPUT_KEYS);

        assert_eq!(input_map.get_action(key_code), expected_action);
    }
}
