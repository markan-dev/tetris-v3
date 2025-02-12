use crate::core::game::{Game, GameStateName, GameStats};
use crate::input::Keyboard;
use crate::input::action::{GameInputAction, InputAction, StateChangeAction};

use super::GameController;

pub struct GameControllerImpl {
    keyboard: Box<dyn Keyboard<Action = InputAction>>,
    game: Box<dyn Game>,
}

impl GameControllerImpl {
    #[must_use]
    pub fn new(
        keyboard: Box<dyn Keyboard<Action = InputAction>>,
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
        action: InputAction,
        state_name: GameStateName,
    ) -> bool {
        match (action, state_name) {
            (InputAction::Game(action), GameStateName::Active) => {
                self.handle_game_action(action);
            }
            (InputAction::State(action), state) => {
                self.handle_state_action(action, state);
            }
            (InputAction::Quit, _) => return false,
            _ => (),
        }
        true
    }

    fn handle_game_action(&mut self, action: GameInputAction) {
        match action {
            GameInputAction::Move(by) => self.game.move_by(by),
            GameInputAction::Rotate(left) => self.game.rotate(left),
            GameInputAction::HardDrop(lock) => self.game.hard_drop(lock),
            GameInputAction::SoftDrop => self.game.soft_drop(),
            GameInputAction::Hold => self.game.hold(),
        }
    }

    fn handle_state_action(
        &mut self,
        action: StateChangeAction,
        state_name: GameStateName,
    ) {
        match (action, state_name) {
            (StateChangeAction::Play, GameStateName::Initialized) => {
                self.game.play();
            }
            (StateChangeAction::Pause, _) => self.toggle_state_name(state_name),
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
    type Action = InputAction;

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
            InputAction::Quit,
            InputAction::Game(GameInputAction::Move(-1)),
            InputAction::Game(GameInputAction::SoftDrop),
            InputAction::Game(GameInputAction::Move(1)),
            InputAction::Game(GameInputAction::Rotate(false)),
            InputAction::Game(GameInputAction::Rotate(true)),
            InputAction::Game(GameInputAction::HardDrop(false)),
            InputAction::Game(GameInputAction::HardDrop(true)),
            InputAction::Game(GameInputAction::Hold),
            InputAction::State(StateChangeAction::Play),
            InputAction::State(StateChangeAction::Pause),
        ],
        None,
        GameStateName::Initialized,
        &[];
        "quit"
    )]
    #[test_case(
        [
            InputAction::Game(GameInputAction::Move(-1)),
            InputAction::Game(GameInputAction::SoftDrop),
            InputAction::Game(GameInputAction::Move(1)),
            InputAction::Game(GameInputAction::Rotate(false)),
            InputAction::Game(GameInputAction::Rotate(true)),
            InputAction::Game(GameInputAction::HardDrop(false)),
            InputAction::Game(GameInputAction::HardDrop(true)),
            InputAction::Game(GameInputAction::Hold),
            InputAction::State(StateChangeAction::Pause),
            InputAction::Quit,
        ],
        None,
        GameStateName::Initialized,
        &[];
        "initialized"
    )]
    #[test_case(
        [
            InputAction::State(StateChangeAction::Play),
            InputAction::Game(GameInputAction::Move(-1)),
            InputAction::Game(GameInputAction::SoftDrop),
            InputAction::Game(GameInputAction::Move(1)),
            InputAction::Game(GameInputAction::Rotate(false)),
            InputAction::Game(GameInputAction::Rotate(true)),
            InputAction::Game(GameInputAction::HardDrop(false)),
            InputAction::Game(GameInputAction::HardDrop(true)),
            InputAction::Game(GameInputAction::Hold),
            InputAction::State(StateChangeAction::Play),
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
            InputAction::State(StateChangeAction::Play),
            InputAction::State(StateChangeAction::Pause),
            InputAction::Game(GameInputAction::Move(-1)),
            InputAction::Game(GameInputAction::SoftDrop),
            InputAction::Game(GameInputAction::Move(1)),
            InputAction::Game(GameInputAction::Rotate(false)),
            InputAction::Game(GameInputAction::Rotate(true)),
            InputAction::Game(GameInputAction::HardDrop(false)),
            InputAction::Game(GameInputAction::HardDrop(true)),
            InputAction::Game(GameInputAction::Hold),
            InputAction::State(StateChangeAction::Play),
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
            InputAction::State(StateChangeAction::Play),
            InputAction::State(StateChangeAction::Pause),
            InputAction::Game(GameInputAction::Move(-1)),
            InputAction::Game(GameInputAction::SoftDrop),
            InputAction::Game(GameInputAction::Move(1)),
            InputAction::Game(GameInputAction::Rotate(false)),
            InputAction::Game(GameInputAction::Rotate(true)),
            InputAction::Game(GameInputAction::HardDrop(false)),
            InputAction::Game(GameInputAction::HardDrop(true)),
            InputAction::Game(GameInputAction::Hold),
            InputAction::State(StateChangeAction::Play),
            InputAction::State(StateChangeAction::Pause),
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
            InputAction::State(StateChangeAction::Play),
            InputAction::Game(GameInputAction::Move(-1)),
            InputAction::Game(GameInputAction::SoftDrop),
            InputAction::Game(GameInputAction::Move(1)),
            InputAction::Game(GameInputAction::Rotate(false)),
            InputAction::Game(GameInputAction::Rotate(true)),
            InputAction::Game(GameInputAction::HardDrop(false)),
            InputAction::Game(GameInputAction::HardDrop(true)),
            InputAction::Game(GameInputAction::Hold),
            InputAction::State(StateChangeAction::Play),
            InputAction::State(StateChangeAction::Pause),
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
        input_actions: [InputAction; N],
        end_on: Option<&'static str>,
        expected_state: GameStateName,
        expected_called_method_names: &[&str],
    ) {
        let called_method_names = Rc::new(RefCell::new(Vec::new()));
        let mut controller = GameControllerImpl::new(
            Box::new(KeyboardMock::new(input_actions, InputAction::Quit)),
            Box::new(GameMock::new(called_method_names.clone(), end_on)),
        );
        controller.play();

        assert_eq!(controller.game.get_state_name(), &expected_state);
        assert_eq!(*called_method_names.borrow(), expected_called_method_names);
    }
}
