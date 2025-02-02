use std::hash::Hash;

use super::state::GameStateName;
use super::{Game, GameStats};
use crate::config::ControllerConfig;
use crate::input::action::{GameInputAction, InputAction, StateChangeAction};
use crate::input::{InputMap, Keyboard};

pub struct GameController<KeyId: Hash + Eq + Copy> {
    input_map: InputMap<KeyId>,
    keyboard: Box<dyn Keyboard<KeyId = KeyId>>,
    game: Box<dyn Game>,
}

impl<KeyId: Hash + Eq + Copy> GameController<KeyId> {
    pub fn new(
        config: &ControllerConfig<KeyId>,
        keyboard: Box<dyn Keyboard<KeyId = KeyId>>,
        game: Box<dyn Game>,
    ) -> Self {
        Self {
            input_map: InputMap::new(&config.input_keys),
            keyboard,
            game,
        }
    }

    pub fn play(&mut self) -> &GameStats {
        while self.update() {}
        self.game.get_stats()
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
        self.input_map
            .get_action(self.keyboard.get_pressed_key())
            .copied()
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
                self.game.play()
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

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use pretty_assertions::assert_eq;
    use test_case::test_case;

    use super::*;
    use crate::input::Controls;
    use crate::test::mocks::{GameMock, KeyboardMock};

    const CONFIG: ControllerConfig<i32> = ControllerConfig {
        input_keys: Controls {
            move_left: 0,
            soft_drop: 1,
            move_right: 2,
            rotate_right: 3,
            rotate_left: 4,
            hard_drop: 5,
            locking_hard_drop: 6,
            hold: 7,
            play: 8,
            pause: 9,
            quit: 10,
        },
    };

    #[test_case(
        [10, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
        None,
        GameStateName::Initialized,
        vec![];
        "quit"
    )]
    #[test_case(
        [0, 1, 2, 3, 4, 5, 6, 7, 9, 10],
        None,
        GameStateName::Initialized,
        vec![];
        "initialized"
    )]
    #[test_case(
        [8, 0, 1, 2, 3, 4, 5, 6, 7, 8, 10],
        None,
        GameStateName::Active,
        vec![
            "Play",
            "Update",
            "MoveBy(Vector2I { x: -1, y: 0 })",
            "Update",
            "MoveBy(Vector2I { x: 0, y: 1 })",
            "Update",
            "MoveBy(Vector2I { x: 1, y: 0 })",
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
        [8, 9, 0, 1, 2, 3, 4, 5, 6, 7, 8, 10],
        None,
        GameStateName::Paused,
        vec![
            "Play",
            "Update",
            "Pause"
        ];
        "paused"
    )]
    #[test_case(
        [8, 9, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
        None,
        GameStateName::Active,
        vec![
            "Play",
            "Update",
            "Pause", 
            "Resume",
            "Update"
        ];
        "double paused"
    )]
    #[test_case(
        [8, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
        Some("Hold"),
        GameStateName::Ended,
        vec![
            "Play",
            "Update",
            "MoveBy(Vector2I { x: -1, y: 0 })",
            "Update",
            "MoveBy(Vector2I { x: 0, y: 1 })",
            "Update",
            "MoveBy(Vector2I { x: 1, y: 0 })",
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
        key_ids: [i32; N],
        end_on: Option<&str>,
        expected_state: GameStateName,
        expected_called_method_names: Vec<&str>,
    ) {
        let called_method_names = Rc::new(RefCell::new(Vec::<String>::new()));
        let mut controller = GameController::new(
            &CONFIG,
            Box::new(KeyboardMock::new(key_ids, 10)),
            Box::new(GameMock::new(
                called_method_names.clone(),
                end_on.map(String::from),
            )),
        );
        controller.play();

        assert_eq!(controller.game.get_state_name(), &expected_state);
        assert_eq!(*called_method_names.borrow(), expected_called_method_names);
    }
}
