use core::ops::ControlFlow;

use crate::Game;
use crate::backend::game::GameStatus;
use crate::input_source::{InputEvent, InputSource};
use crate::time::Time;
use crate::ui::Ui;

pub struct App<'a, S> {
    get_status: fn(&S) -> GameStatus,
    time: &'a mut dyn Time,
    input: &'a mut dyn InputSource,
    game: &'a mut dyn Game<State = S>,
    ui: &'a mut dyn Ui<GameState = S>,
    ui_lock: bool,
}

impl<'a, S> App<'a, S> {
    #[must_use]
    pub fn new(
        get_status: fn(&S) -> GameStatus,
        time: &'a mut dyn Time,
        input: &'a mut dyn InputSource,
        game: &'a mut dyn Game<State = S>,
        ui: &'a mut dyn Ui<GameState = S>,
    ) -> Self {
        Self {
            get_status,
            time,
            input,
            game,
            ui,
            ui_lock: false,
        }
    }

    pub fn run(mut self) {
        loop {
            let status = self.status();
            if let Some(event) = self.input.read()
                && self.handle_event(status, event) == ControlFlow::Break(())
            {
                return;
            }
            let delta_time = self.time.elapsed_time();
            if self.status() == GameStatus::Active && !self.ui_lock {
                self.game.process(delta_time);
            }
            self.ui_lock = self.ui.render(self.game.state(), delta_time);
            self.game.clear_state();
        }
    }

    fn status(&self) -> GameStatus {
        (self.get_status)(self.game.state())
    }

    fn handle_event(
        &mut self,
        status: GameStatus,
        action: InputEvent,
    ) -> ControlFlow<()> {
        match (action, status) {
            (InputEvent::Quit, _) => {
                return ControlFlow::Break(());
            }
            (InputEvent::Play, GameStatus::Initialized) => self.game.play(),
            (InputEvent::Pause, GameStatus::Active) => self.game.pause(),
            (InputEvent::Pause, GameStatus::Paused) => self.game.resume(),
            (action, GameStatus::Active) if !self.ui_lock => match action {
                InputEvent::Move(by) => self.game.move_x(by),
                InputEvent::Rotate(by) => self.game.rotate(by),
                InputEvent::HardDrop => self.game.hard_drop(),
                InputEvent::SoftDrop => self.game.soft_drop(),
                InputEvent::Hold => self.game.hold(),
                _ => (),
            },
            _ => (),
        }
        ControlFlow::Continue(())
    }
}

#[cfg(test)]
mod tests {
    use core::time::Duration;

    use pretty_assertions::assert_eq;
    use test_case::test_case;

    use super::*;
    use crate::backend::mocks::{GameMock, InputSourceMock, TimeMock, UiMock};

    #[test_case(
        [
            InputEvent::Quit,
            InputEvent::Move(-1),
            InputEvent::SoftDrop,
            InputEvent::Move(1),
            InputEvent::Rotate(1),
            InputEvent::Rotate(-1),
            InputEvent::HardDrop,
            InputEvent::Hold,
            InputEvent::Play,
            InputEvent::Pause,
        ],
        None,
        GameStatus::Initialized,
        &[];
        "quit"
    )]
    #[test_case(
        [
            InputEvent::Move(-1),
            InputEvent::SoftDrop,
            InputEvent::Move(1),
            InputEvent::Rotate(1),
            InputEvent::Rotate(-1),
            InputEvent::HardDrop,
            InputEvent::Hold,
            InputEvent::Pause,
            InputEvent::Quit,
        ],
        None,
        GameStatus::Initialized,
        &[];
        "initialized"
    )]
    #[test_case(
        [
            InputEvent::Play,
            InputEvent::Move(-1),
            InputEvent::SoftDrop,
            InputEvent::Move(1),
            InputEvent::Rotate(1),
            InputEvent::Play,
            InputEvent::Rotate(-1),
            InputEvent::HardDrop,
            InputEvent::Hold,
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
            "hard_drop()",
            "process(5ms)",
            "hold()",
            "process(5ms)",
        ];
        "active"
    )]
    #[test_case(
        [
            InputEvent::Play,
            InputEvent::Pause,
            InputEvent::Play,
            InputEvent::Move(-1),
            InputEvent::SoftDrop,
            InputEvent::Move(1),
            InputEvent::Rotate(1),
            InputEvent::Rotate(-1),
            InputEvent::HardDrop,
            InputEvent::Hold,
        ],
        None,
        GameStatus::Paused,
        &[
            "play()",
            "process(5ms)",
            "pause()",
        ];
        "paused"
    )]
    #[test_case(
        [
            InputEvent::Play,
            InputEvent::Pause,
            InputEvent::Move(-1),
            InputEvent::SoftDrop,
            InputEvent::Move(1),
            InputEvent::Rotate(1),
            InputEvent::Rotate(-1),
            InputEvent::Pause,
            InputEvent::Play,
            InputEvent::HardDrop,
            InputEvent::Hold,
        ],
        None,
        GameStatus::Active,
        &[
            "play()",
            "process(5ms)",
            "pause()",
            "resume()",
            "process(5ms)",
            "process(5ms)",
            "hard_drop()",
            "process(5ms)",
            "hold()",
            "process(5ms)",
        ];
        "double paused"
    )]
    #[test_case(
        [
            InputEvent::Play,
            InputEvent::Move(-1),
            InputEvent::SoftDrop,
            InputEvent::Rotate(1),
            InputEvent::Move(1),
            InputEvent::HardDrop,
            InputEvent::Hold,
        ],
        Some(4),
        GameStatus::Ended,
        &[
            "play()",
            "process(5ms)",
            "move_by(-1)",
            "process(5ms)",
        ];
        "ended"
    )]
    fn test_play<const N: usize>(
        input_events: [InputEvent; N],
        end_after: Option<u32>,
        expected_status: GameStatus,
        expected_called_methods: &[&str],
    ) {
        let mut time = TimeMock::new(Duration::from_millis(5));
        let mut input = InputSourceMock::new(input_events, InputEvent::Quit);
        let mut game = GameMock::<32>::new(end_after);
        let mut ui = UiMock::<GameStatus>::new();

        let app = App::new(
            |status| *status,
            &mut time,
            &mut input,
            &mut game,
            &mut ui,
        );
        app.run();

        assert_eq!(game.called_methods.as_slice(), expected_called_methods);
        assert_eq!(*game.state(), expected_status);
    }
}
