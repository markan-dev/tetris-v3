use super::GameController;
use crate::core::game::Game;
use crate::core::game::state::{
    GameStats,
    GameStatus,
};
use crate::core::game_controller::time::Time;
use crate::input::InputAction;
use crate::input::keyboard::Keyboard;

pub struct GameControllerImpl<'a> {
    time: &'a mut dyn Time,
    keyboard: &'a mut dyn Keyboard<Action = InputAction>,
    game: &'a mut dyn Game,
}

impl<'a> GameControllerImpl<'a> {
    #[must_use]
    pub fn new(
        time: &'a mut dyn Time,
        keyboard: &'a mut dyn Keyboard<Action = InputAction>,
        game: &'a mut dyn Game,
    ) -> Self {
        Self {
            time,
            keyboard,
            game,
        }
    }

    fn game_action(&mut self, action: InputAction) {
        match action {
            InputAction::Move(by) => self.game.move_by(by),
            InputAction::Rotate(by) => self.game.rotate(by),
            InputAction::HardDrop(lock) => self.game.hard_drop(lock),
            InputAction::SoftDrop => self.game.soft_drop(),
            InputAction::Hold => self.game.hold(),
            _ => (),
        }
    }

    fn toggle_pause(&mut self, status: GameStatus) {
        match status {
            GameStatus::Active => {
                self.game.pause();
            }
            GameStatus::Paused => {
                self.game.resume();
            }
            _ => (),
        }
    }
}

impl GameController for GameControllerImpl<'_> {
    type Action = InputAction;

    fn play(&mut self) -> GameStats {
        loop {
            if let Some(action) = self.keyboard.action() {
                match (action, self.game.state().status) {
                    (InputAction::Play, GameStatus::Initialized) => {
                        self.game.play();
                    }
                    (InputAction::Pause, status) => self.toggle_pause(status),
                    (InputAction::Quit, _) => break,
                    (action, GameStatus::Active) => {
                        if !self.game.lines_animation() {
                            self.game_action(action);
                        }
                    }
                    _ => (),
                }
            }
            self.game.process(self.time.elapsed_time());
        }
        self.game.state().into()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use pretty_assertions::assert_eq;
    use test_case::test_case;

    use super::*;
    use crate::test::mocks::{
        GameMock,
        KeyboardMock,
        TimeMock,
    };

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
        &[
            "process(5ms)",
            "process(5ms)",
            "process(5ms)",
            "process(5ms)",
            "process(5ms)",
            "process(5ms)",
            "process(5ms)",
            "process(5ms)",
            "process(5ms)",
        ];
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
            "play()",
            "process(5ms)",
            "move_by(-1)",
            "process(5ms)",
            "soft_drop()",
            "process(5ms)",
            "move_by(1)",
            "process(5ms)",
            "rotate(1)",
            "process(5ms)",
            "process(5ms)",
            "rotate(-1)",
            "process(5ms)",
            "hard_drop(false)",
            "process(5ms)",
            "hard_drop(true)",
            "process(5ms)",
            "hold()",
            "process(5ms)",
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
            "play()",
            "process(5ms)",
            "pause()",
            "process(5ms)",
            "process(5ms)",
            "process(5ms)",
            "process(5ms)",
            "process(5ms)",
            "process(5ms)",
            "process(5ms)",
            "process(5ms)",
            "process(5ms)",
            "process(5ms)",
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
            "play()",
            "process(5ms)",
            "pause()",
            "process(5ms)",
            "process(5ms)",
            "process(5ms)",
            "process(5ms)",
            "process(5ms)",
            "process(5ms)",
            "resume()",
            "process(5ms)",
            "process(5ms)",
            "hard_drop(false)",
            "process(5ms)",
            "hard_drop(true)",
            "process(5ms)",
            "hold()",
            "process(5ms)",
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
            "play()",
            "process(5ms)",
            "move_by(-1)",
            "process(5ms)",
            "process(5ms)",
            "process(5ms)",
            "process(5ms)",
            "process(5ms)",
            "process(5ms)",
        ];
        "ended"
    )]
    fn test_play<const N: usize>(
        input_actions: [InputAction; N],
        end_after: Option<u8>,
        expected_status: GameStatus,
        expected_called_methods: &[&str],
    ) {
        let mut time = TimeMock::new(Duration::from_millis(5));
        let mut keyboard = KeyboardMock::new(input_actions, InputAction::Quit);
        let mut game = GameMock::<32>::new(end_after);

        let mut controller =
            GameControllerImpl::new(&mut time, &mut keyboard, &mut game);
        controller.play();

        assert_eq!(controller.game.state().status, expected_status);
        assert_eq!(game.called_methods.as_slice(), expected_called_methods);
    }
}
