use core::ops::ControlFlow;

use crate::{Game, GameStatus, InputEvent, Keyboard, Timer, Ui};

pub struct App<T, K, G, U> {
    timer: T,
    keyboard: K,
    game: G,
    ui: U,
    ui_lock: bool,
}

impl<T, K, G, U, S> App<T, K, G, U>
where
    T: Timer,
    K: Keyboard,
    G: Game<State = S>,
    U: Ui<GameState = S>,
{
    #[must_use]
    pub const fn new(timer: T, keyboard: K, game: G, ui: U) -> Self {
        Self {
            timer,
            keyboard,
            game,
            ui,
            ui_lock: false,
        }
    }

    pub fn run(mut self) {
        loop {
            let status = self.game.status();
            if let Some(event) = self.keyboard.pool_event()
                && self.handle_event(status, event) == ControlFlow::Break(())
            {
                return;
            }
            let delta_time = self.timer.elapsed_time();
            if self.game.status() == GameStatus::Active && !self.ui_lock {
                self.game.process(delta_time);
            }
            self.ui_lock = self.ui.render(self.game.state(), delta_time);
            self.game.clear_state();
        }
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
