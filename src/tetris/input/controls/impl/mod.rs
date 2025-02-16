use std::collections::HashMap;
use std::hash::Hash;

use crate::config::ControlsConfig;
use crate::input::action::{GameInputAction, InputAction, StateChangeAction};

use super::Controls;

pub struct ControlsImpl<KeyId>
where
    KeyId: Hash + Eq + Copy,
{
    actions: HashMap<KeyId, InputAction>,
}

impl<KeyId> ControlsImpl<KeyId>
where
    KeyId: Hash + Eq + Copy,
{
    pub fn new(config: &ControlsConfig<KeyId>) -> Self {
        Self {
            actions: HashMap::from([
                (
                    config.move_left,
                    InputAction::Game(GameInputAction::Move(-1)),
                ),
                (
                    config.soft_drop,
                    InputAction::Game(GameInputAction::SoftDrop),
                ),
                (
                    config.move_right,
                    InputAction::Game(GameInputAction::Move(1)),
                ),
                (
                    config.rotate_right,
                    InputAction::Game(GameInputAction::Rotate(false)),
                ),
                (
                    config.rotate_left,
                    InputAction::Game(GameInputAction::Rotate(true)),
                ),
                (
                    config.hard_drop,
                    InputAction::Game(GameInputAction::HardDrop(false)),
                ),
                (
                    config.locking_hard_drop,
                    InputAction::Game(GameInputAction::HardDrop(true)),
                ),
                (config.hold, InputAction::Game(GameInputAction::Hold)),
                (config.play, InputAction::State(StateChangeAction::Play)),
                (config.pause, InputAction::State(StateChangeAction::Pause)),
                (config.quit, InputAction::Quit),
            ]),
        }
    }
}

impl<KeyId> Controls for ControlsImpl<KeyId>
where
    KeyId: Hash + Eq + Copy,
{
    type KeyId = KeyId;

    fn get_action(&self, key_id: Option<Self::KeyId>) -> Option<&InputAction> {
        self.actions.get(&key_id?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;
    use test_case::test_case;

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

        let controls = ControlsImpl::new(&INPUT_KEYS);

        assert_eq!(controls.get_action(key_id).copied(), expected_action);
    }
}
