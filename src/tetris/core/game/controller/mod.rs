use super::Game;
use super::state::name::GameStateName;
use super::state::stats::GameStats;
use crate::tetris::config::controller::ControllerConfig;
use crate::tetris::core::action::Action;
use crate::tetris::core::action::game::GameAction;
use crate::tetris::core::action::state::StateAction;
use crate::tetris::input::map::InputMap;
use crate::tetris::input::map::controls::KeyId;
use crate::tetris::input::reader::InputReader;

pub struct GameController<T: KeyId> {
    input_map: InputMap<T>,
    input_reader: Box<dyn InputReader<T>>,
    game: Box<dyn Game>,
}

impl<T: KeyId> GameController<T> {
    pub fn new(
        config: &ControllerConfig<T>,
        input_reader: Box<dyn InputReader<T>>,
        game: Box<dyn Game>,
    ) -> Self {
        Self {
            input_map: InputMap::new(&config.input_keys),
            input_reader,
            game,
        }
    }

    pub fn play(&mut self) {
        while self.update() {}
    }

    #[must_use]
    pub fn get_stats(&self) -> &GameStats {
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
            .get_action(self.input_reader.get_char())
            .copied()
            .is_none_or(|a| self.handle_action(a, state_name))
    }

    fn handle_action(
        &mut self,
        action: Action,
        state_name: GameStateName,
    ) -> bool {
        match (action, state_name) {
            (Action::Game(action), GameStateName::Active) => {
                self.handle_game_action(action);
            }
            (Action::State(action), state) => {
                self.handle_state_action(action, state);
            }
            (Action::Quit, _) => return false,
            _ => (),
        };
        true
    }

    fn handle_game_action(&mut self, action: GameAction) {
        match action {
            GameAction::Move(by) => self.game.move_by(by),
            GameAction::Rotate(left) => self.game.rotate(left),
            GameAction::HardDrop(lock) => self.game.hard_drop(lock),
            GameAction::Hold => self.game.hold_and_render(),
        }
    }

    fn handle_state_action(
        &mut self,
        action: StateAction,
        state_name: GameStateName,
    ) {
        match (action, state_name) {
            (StateAction::Play, GameStateName::Initialized) => self.game.play(),
            (StateAction::Pause, _) => self.toggle_state_name(state_name),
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
    use crate::tetris::input::map::controls::Controls;
    use crate::tetris::test::mocks::game::GameMock;
    use crate::tetris::test::mocks::input_reader::InputReaderMock;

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
            Box::new(InputReaderMock::new(key_ids, 10)),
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
