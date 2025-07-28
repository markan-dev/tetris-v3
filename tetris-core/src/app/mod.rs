use core::ops::ControlFlow;

use crate::game::{Game, GameStats, GameStatus};
use crate::ui::Ui;
use crate::{EventEmitter, GameEvent, Time};

pub struct App<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
> {
    time: &'a mut dyn Time,
    event_emitter: &'a mut dyn EventEmitter,
    game: &'a mut dyn Game<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, MAX_POINTS_C>,
    ui: &'a mut dyn Ui<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, MAX_POINTS_C>,
}

impl<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
> App<'a, BOARD_X, BOARD_Y, BLOCK_QUEUE_L, MAX_POINTS_C>
{
    #[must_use]
    pub fn new(
        time: &'a mut dyn Time,
        event_emitter: &'a mut dyn EventEmitter,
        game: &'a mut dyn Game<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, MAX_POINTS_C>,
        ui: &'a mut dyn Ui<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, MAX_POINTS_C>,
    ) -> Self {
        Self {
            time,
            event_emitter,
            game,
            ui,
        }
    }

    pub fn run(&mut self) -> GameStats {
        loop {
            if let Some(event) = self.event_emitter.pool() {
                let status = *self.game.state().status.get();
                let anim = self.ui.lines_anim_active();
                let result = Self::handle_event(self.game, status, anim, event);
                if let ControlFlow::Break(stats) = result {
                    break stats;
                }
            }
            let delta_time = self.time.elapsed_time();
            self.game.process(delta_time);
            let state = self.game.state();
            self.ui.render(state, delta_time);
            self.game.reset_state_changes();
        }
    }

    fn handle_event(
        game: &mut dyn Game<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, MAX_POINTS_C>,
        status: GameStatus,
        lines_animation_active: bool,
        action: GameEvent,
    ) -> ControlFlow<GameStats> {
        match (action, status) {
            (GameEvent::Quit, _) => {
                return ControlFlow::Break(GameStats::from(game.state()));
            }
            (GameEvent::Play, GameStatus::Initialized) => game.play(),
            (GameEvent::Pause, GameStatus::Active) => game.pause(),
            (GameEvent::Pause, GameStatus::Paused) => game.resume(),
            (action, GameStatus::Active) if !lines_animation_active => {
                match action {
                    GameEvent::Move(by) => game.move_x(by),
                    GameEvent::Rotate(by) => game.rotate(by),
                    GameEvent::HardDrop(lock) => game.hard_drop(lock),
                    GameEvent::SoftDrop => game.soft_drop(),
                    GameEvent::Hold => game.hold(),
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
    use std::time::Duration;

    use pretty_assertions::assert_eq;
    use test_case::test_case;

    use super::*;
    use crate::test::mocks::{EventEmitterMock, GameMock, TimeMock, UiMock};

    #[test_case(
        [
            GameEvent::Quit,
            GameEvent::Move(-1),
            GameEvent::SoftDrop,
            GameEvent::Move(1),
            GameEvent::Rotate(1),
            GameEvent::Rotate(-1),
            GameEvent::HardDrop(false),
            GameEvent::HardDrop(true),
            GameEvent::Hold,
            GameEvent::Play,
            GameEvent::Pause,
        ],
        None,
        GameStatus::Initialized,
        &[];
        "quit"
    )]
    #[test_case(
        [
            GameEvent::Move(-1),
            GameEvent::SoftDrop,
            GameEvent::Move(1),
            GameEvent::Rotate(1),
            GameEvent::Rotate(-1),
            GameEvent::HardDrop(false),
            GameEvent::HardDrop(true),
            GameEvent::Hold,
            GameEvent::Pause,
            GameEvent::Quit,
        ],
        None,
        GameStatus::Initialized,
        &[
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
        ];
        "initialized"
    )]
    #[test_case(
        [
            GameEvent::Play,
            GameEvent::Move(-1),
            GameEvent::SoftDrop,
            GameEvent::Move(1),
            GameEvent::Rotate(1),
            GameEvent::Play,
            GameEvent::Rotate(-1),
            GameEvent::HardDrop(false),
            GameEvent::HardDrop(true),
            GameEvent::Hold,
        ],
        None,
        GameStatus::Active,
        &[
            "play()",
            "process(5ms)",
            "reset_state_changes()",
            "move_by(-1)",
            "process(5ms)",
            "reset_state_changes()",
            "soft_drop()",
            "process(5ms)",
            "reset_state_changes()",
            "move_by(1)",
            "process(5ms)",
            "reset_state_changes()",
            "rotate(1)",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
            "rotate(-1)",
            "process(5ms)",
            "reset_state_changes()",
            "hard_drop(false)",
            "process(5ms)",
            "reset_state_changes()",
            "hard_drop(true)",
            "process(5ms)",
            "reset_state_changes()",
            "hold()",
            "process(5ms)",
            "reset_state_changes()",
        ];
        "active"
    )]
    #[test_case(
        [
            GameEvent::Play,
            GameEvent::Pause,
            GameEvent::Play,
            GameEvent::Move(-1),
            GameEvent::SoftDrop,
            GameEvent::Move(1),
            GameEvent::Rotate(1),
            GameEvent::Rotate(-1),
            GameEvent::HardDrop(false),
            GameEvent::HardDrop(true),
            GameEvent::Hold,
        ],
        None,
        GameStatus::Paused,
        &[
            "play()",
            "process(5ms)",
            "reset_state_changes()",
            "pause()",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
        ];
        "paused"
    )]
    #[test_case(
        [
            GameEvent::Play,
            GameEvent::Pause,
            GameEvent::Move(-1),
            GameEvent::SoftDrop,
            GameEvent::Move(1),
            GameEvent::Rotate(1),
            GameEvent::Rotate(-1),
            GameEvent::Pause,
            GameEvent::Play,
            GameEvent::HardDrop(false),
            GameEvent::HardDrop(true),
            GameEvent::Hold,
        ],
        None,
        GameStatus::Active,
        &[
            "play()",
            "process(5ms)",
            "reset_state_changes()",
            "pause()",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
            "resume()",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
            "hard_drop(false)",
            "process(5ms)",
            "reset_state_changes()",
            "hard_drop(true)",
            "process(5ms)",
            "reset_state_changes()",
            "hold()",
            "process(5ms)",
            "reset_state_changes()",
        ];
        "double paused"
    )]
    #[test_case(
        [
            GameEvent::Play,
            GameEvent::Move(-1),
            GameEvent::SoftDrop,
            GameEvent::Rotate(1),
            GameEvent::Move(1),
            GameEvent::HardDrop(true),
            GameEvent::Hold,
        ],
        Some(4),
        GameStatus::Ended,
        &[
            "play()",
            "process(5ms)",
            "reset_state_changes()",
            "move_by(-1)",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
            "process(5ms)",
            "reset_state_changes()",
        ];
        "ended"
    )]
    fn test_play<const N: usize>(
        input_actions: [GameEvent; N],
        end_after: Option<u16>,
        _expected_status: GameStatus,
        expected_called_methods: &[&str],
    ) {
        let mut time = TimeMock::new(Duration::from_millis(5));
        let mut emitter = EventEmitterMock::new(input_actions, GameEvent::Quit);
        let mut game = GameMock::<0, 0, 0, 0, 32>::new(end_after);
        let mut ui = UiMock::new();

        let mut app = App::new(&mut time, &mut emitter, &mut game, &mut ui);
        app.run();

        assert_eq!(game.called_methods.as_slice(), expected_called_methods);
    }
}
