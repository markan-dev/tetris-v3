use core::ops::ControlFlow;

use tetris_core::event_emitter::{EventEmitter, InputEvent};
use tetris_core::game::Game;
use tetris_core::time::Time;
use tetris_core::ui::Ui;

use crate::game::{GameState, GameStatus};

pub struct App<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
> {
    time: &'a mut dyn Time,
    event_emitter: &'a mut dyn EventEmitter,
    game: &'a mut dyn Game<
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        State = GameState<
            BOARD_X,
            BOARD_Y,
            BLOCK_CUBE_C,
            BLOCK_QUEUE_L,
            MAX_POINTS_C,
        >,
    >,
    ui: &'a mut dyn Ui<
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        GameState = GameState<
            BOARD_X,
            BOARD_Y,
            BLOCK_CUBE_C,
            BLOCK_QUEUE_L,
            MAX_POINTS_C,
        >,
    >,
}

impl<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
> App<'a, BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>
{
    #[must_use]
    pub fn new(
        time: &'a mut dyn Time,
        event_emitter: &'a mut dyn EventEmitter,
        game: &'a mut dyn Game<
            BOARD_X,
            BOARD_Y,
            BLOCK_CUBE_C,
            BLOCK_QUEUE_L,
            MAX_POINTS_C,
            State = GameState<
                BOARD_X,
                BOARD_Y,
                BLOCK_CUBE_C,
                BLOCK_QUEUE_L,
                MAX_POINTS_C,
            >,
        >,
        ui: &'a mut dyn Ui<
            BOARD_X,
            BOARD_Y,
            BLOCK_CUBE_C,
            BLOCK_QUEUE_L,
            MAX_POINTS_C,
            GameState = GameState<
                BOARD_X,
                BOARD_Y,
                BLOCK_CUBE_C,
                BLOCK_QUEUE_L,
                MAX_POINTS_C,
            >,
        >,
    ) -> Self {
        Self {
            time,
            event_emitter,
            game,
            ui,
        }
    }

    #[must_use]
    pub fn run(
        mut self,
    ) -> GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>
    {
        loop {
            if let Some(event) = self.event_emitter.read() {
                let status = self.game.state().status;
                let blocking_animation = self.ui.blocking_animation();
                if let ControlFlow::Break(state) =
                    self.handle_event(status, blocking_animation, event)
                {
                    break state;
                }
            }
            let delta_time = self.time.elapsed_time();
            if self.game.state().status == GameStatus::Active {
                self.game.process(delta_time);
            }
            let game_events = self.game.read_events();
            self.ui.render(self.game.state(), &game_events, delta_time);
        }
    }

    fn handle_event(
        &mut self,
        status: GameStatus,
        lines_animation_active: bool,
        action: InputEvent,
    ) -> ControlFlow<
        GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>,
    > {
        match (action, status) {
            (InputEvent::Quit, _) => {
                return ControlFlow::Break(self.game.state().clone());
            }
            (InputEvent::Play, GameStatus::Initialized) => self.game.play(),
            (InputEvent::Pause, GameStatus::Active) => self.game.pause(),
            (InputEvent::Pause, GameStatus::Paused) => self.game.resume(),
            (action, GameStatus::Active) if !lines_animation_active => {
                match action {
                    InputEvent::Move(by) => self.game.move_x(by),
                    InputEvent::Rotate(by) => self.game.rotate(by),
                    InputEvent::HardDrop(lock) => self.game.hard_drop(lock),
                    InputEvent::SoftDrop => self.game.soft_drop(),
                    InputEvent::Hold => self.game.hold(),
                    _ => (),
                }
            }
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
    use crate::mocks::{EventEmitterMock, GameMock, TimeMock, UiMock};

    #[test_case(
        [
            InputEvent::Quit,
            InputEvent::Move(-1),
            InputEvent::SoftDrop,
            InputEvent::Move(1),
            InputEvent::Rotate(1),
            InputEvent::Rotate(-1),
            InputEvent::HardDrop(false),
            InputEvent::HardDrop(true),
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
            InputEvent::HardDrop(false),
            InputEvent::HardDrop(true),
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
            InputEvent::HardDrop(false),
            InputEvent::HardDrop(true),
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
            InputEvent::Play,
            InputEvent::Pause,
            InputEvent::Play,
            InputEvent::Move(-1),
            InputEvent::SoftDrop,
            InputEvent::Move(1),
            InputEvent::Rotate(1),
            InputEvent::Rotate(-1),
            InputEvent::HardDrop(false),
            InputEvent::HardDrop(true),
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
            InputEvent::HardDrop(false),
            InputEvent::HardDrop(true),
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
            InputEvent::Play,
            InputEvent::Move(-1),
            InputEvent::SoftDrop,
            InputEvent::Rotate(1),
            InputEvent::Move(1),
            InputEvent::HardDrop(true),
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
        let mut emitter = EventEmitterMock::new(input_events, InputEvent::Quit);
        let mut game = GameMock::<0, 0, 0, 0, 0, 32>::new(end_after);
        let mut ui = UiMock;

        let app = App::new(&mut time, &mut emitter, &mut game, &mut ui);
        let _ = app.run();

        assert_eq!(game.called_methods.as_slice(), expected_called_methods);
        assert_eq!(game.state().status, expected_status);
    }
}
