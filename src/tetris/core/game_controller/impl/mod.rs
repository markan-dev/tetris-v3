use super::GameController;
use crate::core::game::Game;
use crate::core::game::components::timer::Timer;
use crate::core::game::state::{GameState, GameStats, GameStatus};
use crate::input::input_action_id::InputActionId;
use crate::input::keyboard::Keyboard;

pub struct GameControllerImpl {
    status: GameStatus,
    timer: Box<dyn Timer>,
    keyboard: Box<dyn Keyboard<Action = InputActionId>>,
    game: Box<dyn Game>,
}

impl GameControllerImpl {
    #[must_use]
    pub fn new(
        timer: Box<dyn Timer>,
        keyboard: Box<dyn Keyboard<Action = InputActionId>>,
        game: Box<dyn Game>,
    ) -> Self {
        Self {
            status: GameStatus::Initialized,
            timer,
            keyboard,
            game,
        }
    }

    fn update(&mut self) -> bool {
        let quit = self.handle_some_action();
        if self.status == GameStatus::Active {
            self.handle_timer();
        }
        quit
    }

    fn handle_timer(&mut self) {
        if self.timer.update() {
            self.game.soft_drop(true);
            self.check_game_end();
            self.reset_timer();
        }
    }

    fn check_game_end(&mut self) {
        if self.game.state().is_finished {
            self.status = GameStatus::Ended;
        }
    }

    fn reset_timer(&mut self) {
        self.timer.set_tick_duration(self.game.state().level);
        self.timer.reset();
    }

    fn handle_some_action(&mut self) -> bool {
        self.keyboard.action().is_none_or(|a| self.handle_action(a))
    }

    fn handle_action(&mut self, action: InputActionId) -> bool {
        match (action, self.status) {
            (InputActionId::Game(action), GameStatus::Active) => {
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
            action => {
                match action {
                    "hard_drop" => self.game.hard_drop(false),
                    "locking_hard_drop" => self.game.hard_drop(true),
                    "soft_drop" => self.game.soft_drop(false),
                    "hold" => self.game.hold(),
                    _ => (),
                }
                self.reset_timer();
            }
        }
        self.check_game_end();
    }

    fn handle_state_action(
        &mut self,
        action: &'static str,
        status: GameStatus,
    ) {
        match (action, status) {
            ("play", GameStatus::Initialized) => {
                self.status = GameStatus::Active;
                self.game.play();
                self.reset_timer();
            }
            ("pause", _) => self.toggle_state_name(status),
            _ => (),
        }
    }

    fn toggle_state_name(&mut self, status: GameStatus) {
        match status {
            GameStatus::Active => {
                self.status = GameStatus::Paused;
                self.game.pause();
            }
            GameStatus::Paused => {
                self.status = GameStatus::Active;
                self.game.resume();
            }
            _ => (),
        }
    }
}

impl GameController for GameControllerImpl {
    type Action = InputActionId;

    fn play(&mut self) -> GameStats {
        while self.update() {}
        let GameState { level, score, .. } = self.game.state();
        GameStats::new(*level, *score)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use pretty_assertions::assert_eq;
    use test_case::test_case;

    use super::*;
    use crate::test::mocks::{GameMock, KeyboardMock, TimerMock};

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
        GameStatus::Initialized,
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
        GameStatus::Initialized,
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
            InputActionId::State("play"),
            InputActionId::Game("rotate_left"),
            InputActionId::Game("hard_drop"),
            InputActionId::Game("locking_hard_drop"),
            InputActionId::Game("hold"),
        ],
        None,
        GameStatus::Active,
        &[
            "Play",
            "Move(-1)",
            "SoftDrop(false)",
            "Move(1)",
            "Rotate(false)",
            "SoftDrop(true)",
            "Rotate(true)",
            "HardDrop(false)",
            "HardDrop(true)",
            "Hold",
            "SoftDrop(true)",
        ];
        "active"
    )]
    #[test_case(
        [
            InputActionId::State("play"),
            InputActionId::State("pause"),
            InputActionId::State("play"),
            InputActionId::Game("move_left"),
            InputActionId::Game("soft_drop"),
            InputActionId::Game("move_right"),
            InputActionId::Game("rotate_right"),
            InputActionId::Game("rotate_left"),
            InputActionId::Game("hard_drop"),
            InputActionId::Game("locking_hard_drop"),
            InputActionId::Game("hold"),
        ],
        None,
        GameStatus::Paused,
        &[
            "Play",
            "Pause",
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
            InputActionId::State("pause"),
            InputActionId::State("play"),
            InputActionId::Game("hard_drop"),
            InputActionId::Game("locking_hard_drop"),
            InputActionId::Game("hold"),
        ],
        None,
        GameStatus::Active,
        &[
            "Play",
            "Pause",
            "Resume",
            "HardDrop(false)",
            "HardDrop(true)",
            "SoftDrop(true)",
            "Hold",
        ];
        "double paused"
    )]
    #[test_case(
        [
            InputActionId::State("play"),
            InputActionId::Game("move_left"),
            InputActionId::Game("soft_drop"),
            InputActionId::Game("rotate_right"),
            InputActionId::Game("move_right"),
            InputActionId::Game("locking_hard_drop"),
            InputActionId::Game("hold"),
        ],
        Some(4),
        GameStatus::Ended,
        &[
            "Play",
            "Move(-1)",
            "SoftDrop(false)",
            "Rotate(false)",
        ];
        "ended"
    )]
    fn test_play<const N: usize>(
        input_actions: [InputActionId; N],
        end_after: Option<u32>,
        expected_status: GameStatus,
        expected_called_methods: &[&str],
    ) {
        let called_methods = Rc::new(RefCell::new(Vec::new()));
        let mut controller = GameControllerImpl::new(
            Box::new(TimerMock::new(5)),
            Box::new(KeyboardMock::new(input_actions, InputActionId::Quit)),
            Box::new(GameMock::new(called_methods.clone(), end_after)),
        );
        controller.play();

        assert_eq!(*called_methods.borrow(), expected_called_methods);
        assert_eq!(controller.status, expected_status);
    }
}
