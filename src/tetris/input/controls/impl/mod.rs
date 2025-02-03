use std::collections::HashMap;
use std::hash::Hash;

use crate::config::ControlsConfig;
use crate::input::action::{GameInputAction, InputAction, StateChangeAction};

use super::Controls;

pub struct ControlsImpl<KeyId: Hash + Eq + Copy> {
    actions: HashMap<KeyId, InputAction>,
}

impl<KeyId: Hash + Eq + Copy> ControlsImpl<KeyId> {
    pub fn new(input_keys: &ControlsConfig<KeyId>) -> Self {
        Self {
            actions: Self::create_actions(input_keys),
        }
    }

    fn create_actions(
        input_map: &ControlsConfig<KeyId>,
    ) -> HashMap<KeyId, InputAction> {
        HashMap::from([
            (
                input_map.move_left,
                InputAction::Game(GameInputAction::Move(-1)),
            ),
            (
                input_map.soft_drop,
                InputAction::Game(GameInputAction::SoftDrop),
            ),
            (
                input_map.move_right,
                InputAction::Game(GameInputAction::Move(1)),
            ),
            (
                input_map.rotate_right,
                InputAction::Game(GameInputAction::Rotate(false)),
            ),
            (
                input_map.rotate_left,
                InputAction::Game(GameInputAction::Rotate(true)),
            ),
            (
                input_map.hard_drop,
                InputAction::Game(GameInputAction::HardDrop(false)),
            ),
            (
                input_map.locking_hard_drop,
                InputAction::Game(GameInputAction::HardDrop(true)),
            ),
            (input_map.hold, InputAction::Game(GameInputAction::Hold)),
            (input_map.play, InputAction::State(StateChangeAction::Play)),
            (
                input_map.pause,
                InputAction::State(StateChangeAction::Pause),
            ),
            (input_map.quit, InputAction::Quit),
        ])
    }
}

impl<KeyId: Hash + Eq + Copy> Controls for ControlsImpl<KeyId> {
    type KeyId = KeyId;

    fn get_action(&self, key_id: Option<Self::KeyId>) -> Option<&InputAction> {
        self.actions.get(&key_id?)
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use test_case::test_case;

    use super::*;

    #[test_case(
        Some("move_left"),
        Some(InputAction::Game(GameInputAction::Move(-1)));
        "move_left"
    )]
    #[test_case(
        Some("move_right"),
        Some(InputAction::Game(GameInputAction::Move(1)));
        "move_right"
    )]
    #[test_case(
        Some("soft_drop"),
        Some(InputAction::Game(GameInputAction::SoftDrop));
        "soft_drop"
    )]
    #[test_case(
        Some("rotate_right"),
        Some(InputAction::Game(GameInputAction::Rotate(false)));
        "rotate_right"
    )]
    #[test_case(
        Some("rotate_left"),
        Some(InputAction::Game(GameInputAction::Rotate(true)));
        "rotate_left"
    )]
    #[test_case(
        Some("hard_drop"),
        Some(InputAction::Game(GameInputAction::HardDrop(false)));
        "hard_drop"
    )]
    #[test_case(
        Some("locking_hard_drop"),
        Some(InputAction::Game(GameInputAction::HardDrop(true)));
        "locking_hard_drop"
    )]
    #[test_case(
        Some("hold"),
        Some(InputAction::Game(GameInputAction::Hold));
        "hold"
    )]
    #[test_case(
        Some("play"),
        Some(InputAction::State(StateChangeAction::Play));
        "play"
    )]
    #[test_case(
        Some("pause"),
        Some(InputAction::State(StateChangeAction::Pause));
        "pause"
    )]
    #[test_case(
        Some("quit"),
        Some(InputAction::Quit);
        "quit"
    )]
    #[test_case(
        Some("not exists"),
        None;
        "not exists"
    )]
    fn test_get_action(
        key_id: Option<&str>,
        expected_action: Option<InputAction>,
    ) {
        const INPUT_KEYS: ControlsConfig<&str> = ControlsConfig {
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

        let input_map = ControlsImpl::new(&INPUT_KEYS);

        assert_eq!(input_map.get_action(key_id).copied(), expected_action);
    }
}
