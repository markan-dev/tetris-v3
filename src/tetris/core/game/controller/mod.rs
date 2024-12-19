use std::hash::Hash;

use crate::tetris::{
    Action, ControllerConfig, GameAction, InputMap, InputReader, StateAction,
};

use super::{Game, GameState};

pub struct GameController<T> {
    input_map: InputMap<T>,
    input_reader: Box<dyn InputReader<T>>,
    game: Box<dyn Game>,
}

impl<T> GameController<T>
where
    T: Hash + Eq + Copy,
{
    pub fn new(
        config: &'static ControllerConfig<T>,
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

    fn update(&mut self) -> bool {
        if self.handle_some_action(*self.game.get_state()) {
            self.update_game(*self.game.get_state());
            true
        } else {
            false
        }
    }

    fn update_game(&mut self, game_state: GameState) {
        if game_state == GameState::Active {
            self.game.update();
        }
    }

    fn handle_some_action(&mut self, game_state: GameState) -> bool {
        self.input_map
            .get_action(self.input_reader.get_char())
            .cloned()
            .map_or(true, |a| self.handle_action(a, game_state))
    }

    fn handle_action(&mut self, action: Action, game_state: GameState) -> bool {
        match (action, game_state) {
            (Action::Game(action), GameState::Active) => {
                self.handle_game_action(action);
            }
            (Action::State(action), state) => {
                self.handle_state_action(action, state)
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
            GameAction::Hold => self.game.hold(),
        }
    }

    fn handle_state_action(
        &mut self,
        action: StateAction,
        game_state: GameState,
    ) {
        match (action, game_state) {
            (StateAction::Play, GameState::Initialized) => self.game.play(),
            (StateAction::Pause, _) => self.toggle_game_state(game_state),
            _ => (),
        }
    }

    fn toggle_game_state(&mut self, game_state: GameState) {
        match game_state {
            GameState::Active => self.game.pause(),
            GameState::Paused => {
                self.game.resume();
            }
            _ => (),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use crate::tetris::{
        test::{GameMock, InputReaderMock},
        InputKeys,
    };

    use super::*;

    use pretty_assertions::assert_eq;
    use test_case::test_case;

    const CONFIG: ControllerConfig<i32> = ControllerConfig {
        input_keys: InputKeys {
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
        &GameState::Initialized,
        vec![];
        "quit"
    )]
    #[test_case(
        [0, 1, 2, 3, 4, 5, 6, 7, 9, 10],
        None,
        &GameState::Initialized,
        vec![];
        "initialized"
    )]
    #[test_case(
        [8, 0, 1, 2, 3, 4, 5, 6, 7, 8, 10],
        None,
        &GameState::Active,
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
        &GameState::Paused,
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
        &GameState::Active,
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
        &GameState::Ended,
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
        key_codes: [i32; N],
        end_on: Option<&str>,
        expected_state: &GameState,
        expected_called_method_names: Vec<&str>,
    ) {
        let called_method_names = Rc::new(RefCell::new(Vec::<String>::new()));
        let mut controller = GameController::new(
            &CONFIG,
            Box::new(InputReaderMock::new(key_codes, 10)),
            Box::new(GameMock::new(
                called_method_names.clone(),
                end_on.map(String::from),
            )),
        );
        controller.play();

        assert_eq!(controller.game.get_state(), expected_state);
        assert_eq!(*called_method_names.borrow(), expected_called_method_names);
    }
}
