use super::GameController;
use crate::core::game::Game;
use crate::core::game::components::timer::Timer;
use crate::core::game::state::{GameStats, GameStatus};
use crate::input::InputAction;
use crate::input::keyboard::Keyboard;

pub struct GameControllerImpl {
    status: GameStatus,
    timer: Box<dyn Timer>,
    keyboard: Box<dyn Keyboard<Action = InputAction>>,
    game: Box<dyn Game>,
}

impl GameControllerImpl {
    #[must_use]
    pub fn new(
        timer: Box<dyn Timer>,
        keyboard: Box<dyn Keyboard<Action = InputAction>>,
        game: Box<dyn Game>,
    ) -> Self {
        Self {
            status: GameStatus::Initialized,
            timer,
            keyboard,
            game,
        }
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

    fn handle_game_action(&mut self, action: InputAction) {
        match action {
            InputAction::Move(by) => self.game.move_by(by),
            InputAction::Rotate(by) => self.game.rotate(by),
            action => {
                match action {
                    InputAction::HardDrop(lock) => self.game.hard_drop(lock),
                    InputAction::SoftDrop => self.game.soft_drop(false),
                    InputAction::Hold => self.game.hold(),
                    _ => (),
                }
                self.reset_timer();
            }
        }
        self.check_game_end();
    }

    fn toggle_pause(&mut self) {
        match self.status {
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

    fn start_game(&mut self) {
        self.status = GameStatus::Active;
        self.game.play();
        self.reset_timer();
    }
}

impl GameController for GameControllerImpl {
    type Action = InputAction;

    fn play(&mut self) -> GameStats {
        loop {
            if let Some(action) = self.keyboard.action() {
                match (action, self.status) {
                    (InputAction::Play, GameStatus::Initialized) => {
                        self.start_game();
                    }
                    (InputAction::Pause, _) => self.toggle_pause(),
                    (InputAction::Quit, _) => break,
                    (game_action, GameStatus::Active) => {
                        self.handle_game_action(game_action);
                    }
                    _ => (),
                }
            }
            if self.status == GameStatus::Active {
                self.handle_timer();
            }
        }
        self.game.state().into()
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
            InputAction::Quit,
            InputAction::Move(-1),
            InputAction::SoftDrop,
            InputAction::Move(1),
            InputAction::Rotate(1),
            InputAction::Rotate(-1),
            InputAction::HardDrop(false),
            InputAction::HardDrop(true),
            InputAction::Hold,
            InputAction::Play,
            InputAction::Pause,
        ],
        None,
        GameStatus::Initialized,
        &[];
        "quit"
    )]
    #[test_case(
        [
            InputAction::Move(-1),
            InputAction::SoftDrop,
            InputAction::Move(1),
            InputAction::Rotate(1),
            InputAction::Rotate(-1),
            InputAction::HardDrop(false),
            InputAction::HardDrop(true),
            InputAction::Hold,
            InputAction::Pause,
            InputAction::Quit,
        ],
        None,
        GameStatus::Initialized,
        &[];
        "initialized"
    )]
    #[test_case(
        [
            InputAction::Play,
            InputAction::Move(-1),
            InputAction::SoftDrop,
            InputAction::Move(1),
            InputAction::Rotate(1),
            InputAction::Play,
            InputAction::Rotate(-1),
            InputAction::HardDrop(false),
            InputAction::HardDrop(true),
            InputAction::Hold,
        ],
        None,
        GameStatus::Active,
        &[
            "Play",
            "Move(-1)",
            "SoftDrop(false)",
            "Move(1)",
            "Rotate(1)",
            "SoftDrop(true)",
            "Rotate(-1)",
            "HardDrop(false)",
            "HardDrop(true)",
            "Hold",
            "SoftDrop(true)",
        ];
        "active"
    )]
    #[test_case(
        [
            InputAction::Play,
            InputAction::Pause,
            InputAction::Play,
            InputAction::Move(-1),
            InputAction::SoftDrop,
            InputAction::Move(1),
            InputAction::Rotate(1),
            InputAction::Rotate(-1),
            InputAction::HardDrop(false),
            InputAction::HardDrop(true),
            InputAction::Hold,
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
            InputAction::Play,
            InputAction::Pause,
            InputAction::Move(-1),
            InputAction::SoftDrop,
            InputAction::Move(1),
            InputAction::Rotate(1),
            InputAction::Rotate(-1),
            InputAction::Pause,
            InputAction::Play,
            InputAction::HardDrop(false),
            InputAction::HardDrop(true),
            InputAction::Hold,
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
            InputAction::Play,
            InputAction::Move(-1),
            InputAction::SoftDrop,
            InputAction::Rotate(1),
            InputAction::Move(1),
            InputAction::HardDrop(true),
            InputAction::Hold,
        ],
        Some(4),
        GameStatus::Ended,
        &[
            "Play",
            "Move(-1)",
            "SoftDrop(false)",
            "Rotate(1)",
        ];
        "ended"
    )]
    fn test_play<const N: usize>(
        input_actions: [InputAction; N],
        end_after: Option<u32>,
        expected_status: GameStatus,
        expected_called_methods: &[&str],
    ) {
        let called_methods = Rc::new(RefCell::new(Vec::new()));
        let mut controller = GameControllerImpl::new(
            Box::new(TimerMock::new(5)),
            Box::new(KeyboardMock::new(input_actions, InputAction::Quit)),
            Box::new(GameMock::new(called_methods.clone(), end_after)),
        );
        controller.play();

        assert_eq!(*called_methods.borrow(), expected_called_methods);
        assert_eq!(controller.status, expected_status);
    }
}
