use std::collections::HashMap;
use std::hash::Hash;

use super::Controls;
use crate::config::ControlsConfig;
use crate::input::input_action_id::InputActionId;

pub struct ControlsImpl<KeyId>
where
    KeyId: Hash + Eq + Copy,
{
    actions: HashMap<KeyId, InputActionId>,
}

impl<KeyId> ControlsImpl<KeyId>
where
    KeyId: Hash + Eq + Copy,
{
    pub fn new(config: &ControlsConfig<KeyId>) -> Self {
        Self {
            actions: HashMap::from([
                (config.move_left, InputActionId::Game("move_left")),
                (config.soft_drop, InputActionId::Game("soft_drop")),
                (config.move_right, InputActionId::Game("move_right")),
                (config.rotate_right, InputActionId::Game("rotate_right")),
                (config.rotate_left, InputActionId::Game("rotate_left")),
                (config.hard_drop, InputActionId::Game("hard_drop")),
                (
                    config.locking_hard_drop,
                    InputActionId::Game("locking_hard_drop"),
                ),
                (config.hold, InputActionId::Game("hold")),
                (config.play, InputActionId::State("play")),
                (config.pause, InputActionId::State("pause")),
                (config.quit, InputActionId::Quit),
            ]),
        }
    }
}

impl<KeyId> Controls for ControlsImpl<KeyId>
where
    KeyId: Hash + Eq + Copy,
{
    type KeyId = KeyId;

    fn get_action(
        &self,
        key_id: Option<Self::KeyId>,
    ) -> Option<&InputActionId> {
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
        Some(InputActionId::Game("move_left"));
        "move_left"
    )]
    #[test_case(
        Some("move_right"),
        Some(InputActionId::Game("move_right"));
        "move_right"
    )]
    #[test_case(
        Some("soft_drop"),
        Some(InputActionId::Game("soft_drop"));
        "soft_drop"
    )]
    #[test_case(
        Some("rotate_right"),
        Some(InputActionId::Game("rotate_right"));
        "rotate_right"
    )]
    #[test_case(
        Some("rotate_left"),
        Some(InputActionId::Game("rotate_left"));
        "rotate_left"
    )]
    #[test_case(
        Some("hard_drop"),
        Some(InputActionId::Game("hard_drop"));
        "hard_drop"
    )]
    #[test_case(
        Some("locking_hard_drop"),
        Some(InputActionId::Game("locking_hard_drop"));
        "locking_hard_drop"
    )]
    #[test_case(
        Some("hold"),
        Some(InputActionId::Game("hold"));
        "hold"
    )]
    #[test_case(
        Some("play"),
        Some(InputActionId::State("play"));
        "play"
    )]
    #[test_case(
        Some("pause"),
        Some(InputActionId::State("pause"));
        "pause"
    )]
    #[test_case(
        Some("quit"),
        Some(InputActionId::Quit);
        "quit"
    )]
    #[test_case(
        Some("not exists"),
        None;
        "not exists"
    )]
    fn test_get_action(
        key_id: Option<&str>,
        expected_action: Option<InputActionId>,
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
