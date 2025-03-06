use super::GameController;
use crate::core::game::{Game, GameStateName, GameStats};
use crate::input::Keyboard;
use crate::input::input_action_id::InputActionId;

pub struct GameControllerImpl {
    keyboard: Box<dyn Keyboard<Action = InputActionId>>,
    game: Box<dyn Game>,
}

impl GameControllerImpl {
    #[must_use]
    pub fn new(
        keyboard: Box<dyn Keyboard<Action = InputActionId>>,
        game: Box<dyn Game>,
    ) -> Self {
        Self { keyboard, game }
    }

    fn update(&mut self) -> bool {
        if self.handle_some_action(*self.game.get_state_name()) {
            self.update_game(*self.game.get_state_name());
            return true;
        }
        false
    }

    fn update_game(&mut self, state_name: GameStateName) {
        if state_name == GameStateName::Active {
            self.game.update();
        }
    }

    fn handle_some_action(&mut self, state_name: GameStateName) -> bool {
        self.keyboard
            .get_input_action()
            .is_none_or(|a| self.handle_action(a, state_name))
    }

    fn handle_action(
        &mut self,
        action: InputActionId,
        state_name: GameStateName,
    ) -> bool {
        match (action, state_name) {
            (InputActionId::Game(action), GameStateName::Active) => {
                self.handle_game_action(action);
            }
            (InputActionId::State(action), state) => {
                self.handle_state_action(action, state);
            }
            (InputActionId::Quit, _) => return false,
            _ => (),
        }
        true
    }

    fn handle_game_action(&mut self, action: &'static str) {
        match action {
            "move_left" => self.game.move_by(-1),
            "move_right" => self.game.move_by(1),
            "rotate_left" => self.game.rotate(true),
            "rotate_right" => self.game.rotate(false),
            "hard_drop" => self.game.hard_drop(false),
            "locking_hard_drop" => self.game.hard_drop(true),
            "soft_drop" => self.game.soft_drop(),
            "hold" => self.game.hold(),
            _ => (),
        }
    }

    fn handle_state_action(
        &mut self,
        action: &'static str,
        state_name: GameStateName,
    ) {
        match (action, state_name) {
            ("play", GameStateName::Initialized) => {
                self.game.play();
            }
            ("pause", _) => self.toggle_state_name(state_name),
            _ => (),
        }
    }

    fn toggle_state_name(&mut self, state_name: GameStateName) {
        match state_name {
            GameStateName::Active => self.game.pause(),
            GameStateName::Paused => {
                self.game.resume();
            }
            _ => (),
        }
    }
}

impl GameController for GameControllerImpl {
    type Action = InputActionId;

    fn play(&mut self) -> &GameStats {
        while self.update() {}
        self.game.get_stats()
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use pretty_assertions::assert_eq;
    use test_case::test_case;

    use super::*;
    use crate::test::mocks::{GameMock, KeyboardMock};

    #[test_case(
        [
            InputActionId::Quit,
            InputActionId::Game("move_left"),
            InputActionId::Game("soft_drop"),
            InputActionId::Game("move_right"),
            InputActionId::Game("rotate_right"),
            InputActionId::Game("rotate_left"),
            InputActionId::Game("hard_drop"),
            InputActionId::Game("locking_hard_drop"),
            InputActionId::Game("hold"),
            InputActionId::State("play"),
            InputActionId::State("pause"),
        ],
        None,
        GameStateName::Initialized,
        &[];
        "quit"
    )]
    #[test_case(
        [
            InputActionId::Game("move_left"),
            InputActionId::Game("soft_drop"),
            InputActionId::Game("move_right"),
            InputActionId::Game("rotate_right"),
            InputActionId::Game("rotate_left"),
            InputActionId::Game("hard_drop"),
            InputActionId::Game("locking_hard_drop"),
            InputActionId::Game("hold"),
            InputActionId::State("pause"),
            InputActionId::Quit,
        ],
        None,
        GameStateName::Initialized,
        &[];
        "initialized"
    )]
    #[test_case(
        [
            InputActionId::State("play"),
            InputActionId::Game("move_left"),
            InputActionId::Game("soft_drop"),
            InputActionId::Game("move_right"),
            InputActionId::Game("rotate_right"),
            InputActionId::Game("rotate_left"),
            InputActionId::Game("hard_drop"),
            InputActionId::Game("locking_hard_drop"),
            InputActionId::Game("hold"),
            InputActionId::State("play"),
        ],
        None,
        GameStateName::Active,
        &[
            "Play",
            "Update",
            "Move(-1)",
            "Update",
            "SoftDrop",
            "Update",
            "Move(1)",
            "Update",
            "Rotate(false)",
            "Update",
            "Rotate(true)",
            "Update",
            "HardDrop(false)",
            "Update",
            "HardDrop(true)",
            "Update",
            "Hold",
            "Update",
            "Update",
        ];
        "active"
    )]
    #[test_case(
        [
            InputActionId::State("play"),
            InputActionId::State("pause"),
            InputActionId::Game("move_left"),
            InputActionId::Game("soft_drop"),
            InputActionId::Game("move_right"),
            InputActionId::Game("rotate_right"),
            InputActionId::Game("rotate_left"),
            InputActionId::Game("hard_drop"),
            InputActionId::Game("locking_hard_drop"),
            InputActionId::Game("hold"),
            InputActionId::State("play"),
        ],
        None,
        GameStateName::Paused,
        &[
            "Play",
            "Update",
            "Pause"
        ];
        "paused"
    )]
    #[test_case(
        [
            InputActionId::State("play"),
            InputActionId::State("pause"),
            InputActionId::Game("move_left"),
            InputActionId::Game("soft_drop"),
            InputActionId::Game("move_right"),
            InputActionId::Game("rotate_right"),
            InputActionId::Game("rotate_left"),
            InputActionId::Game("hard_drop"),
            InputActionId::Game("locking_hard_drop"),
            InputActionId::Game("hold"),
            InputActionId::State("play"),
            InputActionId::State("pause"),
        ],
        None,
        GameStateName::Active,
        &[
            "Play",
            "Update",
            "Pause",
            "Resume",
            "Update"
        ];
        "double paused"
    )]
    #[test_case(
        [
            InputActionId::State("play"),
            InputActionId::Game("move_left"),
            InputActionId::Game("soft_drop"),
            InputActionId::Game("move_right"),
            InputActionId::Game("rotate_right"),
            InputActionId::Game("rotate_left"),
            InputActionId::Game("hard_drop"),
            InputActionId::Game("locking_hard_drop"),
            InputActionId::Game("hold"),
            InputActionId::State("play"),
            InputActionId::State("pause"),
        ],
        Some("Hold"),
        GameStateName::Ended,
        &[
            "Play",
            "Update",
            "Move(-1)",
            "Update",
            "SoftDrop",
            "Update",
            "Move(1)",
            "Update",
            "Rotate(false)",
            "Update",
            "Rotate(true)",
            "Update",
            "HardDrop(false)",
            "Update",
            "HardDrop(true)",
            "Update",
            "Hold",
        ];
        "ended"
    )]
    fn test_play<const N: usize>(
        input_actions: [InputActionId; N],
        end_on: Option<&'static str>,
        expected_state: GameStateName,
        expected_called_method_names: &[&str],
    ) {
        let called_method_names = Rc::new(RefCell::new(Vec::new()));
        let mut controller = GameControllerImpl::new(
            Box::new(KeyboardMock::new(input_actions, InputActionId::Quit)),
            Box::new(GameMock::new(called_method_names.clone(), end_on)),
        );
        controller.play();

        assert_eq!(controller.game.get_state_name(), &expected_state);
        assert_eq!(*called_method_names.borrow(), expected_called_method_names);
    }
}
