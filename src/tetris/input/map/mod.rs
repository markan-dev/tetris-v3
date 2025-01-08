pub mod controls;

use std::collections::HashMap;

use controls::{Controls, KeyId};

use crate::tetris::core::action::Action;
use crate::tetris::core::action::game::GameAction;
use crate::tetris::core::action::state::StateAction;
use crate::tetris::core::vector2i::Vector2I;

pub struct InputMap<T: KeyId> {
    actions: HashMap<T, Action>,
}

impl<T: KeyId> InputMap<T> {
    pub fn new(input_keys: &Controls<T>) -> Self {
        Self {
            actions: Self::create_actions(input_keys),
        }
    }

    pub fn get_action(&self, key_id: Option<T>) -> Option<&Action> {
        self.actions.get(&key_id?)
    }

    fn create_actions(input_map: &Controls<T>) -> HashMap<T, Action> {
        HashMap::from([
            (
                input_map.move_left,
                Action::Game(GameAction::Move(Vector2I::LEFT)),
            ),
            (
                input_map.soft_drop,
                Action::Game(GameAction::Move(Vector2I::DOWN)),
            ),
            (
                input_map.move_right,
                Action::Game(GameAction::Move(Vector2I::RIGHT)),
            ),
            (
                input_map.rotate_right,
                Action::Game(GameAction::Rotate(false)),
            ),
            (
                input_map.rotate_left,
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
    use controls::Controls;
    use pretty_assertions::assert_eq;
    use test_case::test_case;

    use super::*;

    #[test_case(
        Some("move_left"),
        Some(Action::Game(GameAction::Move(Vector2I::LEFT)));
        "move_left"
    )]
    #[test_case(
        Some("soft_drop"),
        Some(Action::Game(GameAction::Move(Vector2I::DOWN)));
        "soft_drop"
    )]
    #[test_case(
        Some("rotate_right"),
        Some(Action::Game(GameAction::Rotate(false)));
        "rotate_right"
    )]
    #[test_case(
        Some("rotate_left"),
        Some(Action::Game(GameAction::Rotate(true)));
        "rotate_left"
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
    fn test_get_action(key_id: Option<&str>, expected_action: Option<Action>) {
        const INPUT_KEYS: Controls<&str> = Controls {
            move_left: "move_left",
            soft_drop: "soft_drop",
            move_right: "move_right",
            rotate_right: "rotate_right",
            rotate_left: "rotate_left",
            hard_drop: "hard_drop",
            locking_hard_drop: "locking_hard_drop",
            hold: "hold",
            play: "play",
            pause: "pause",
            quit: "quit",
        };

        let input_map = InputMap::new(&INPUT_KEYS);

        assert_eq!(input_map.get_action(key_id).copied(), expected_action);
    }
}
