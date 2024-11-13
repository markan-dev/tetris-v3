use std::{hash::Hash, time::Duration};

use super::{Game, GameState};
use crate::tetris::{
    config::TimerConfig,
    core::Timer,
    input_controller::{
        Action, GameAction, InputController, InputGetter, InputKeys, KeyCode,
        StateAction,
    },
};

pub type TimeGetter = Box<dyn Fn() -> Duration>;

pub struct GameController<T> {
    timer: Timer,
    controller: InputController<T>,
    time_getter: TimeGetter,
    game: Box<dyn Game>,
}

impl<T> GameController<T>
where
    T: KeyCode,
{
    pub fn new(
        timer_config: &'static TimerConfig,
        input_map: &'static InputKeys<T>,
        input_getter: InputGetter<T>,
        time_getter: TimeGetter,
        game: Box<dyn Game>,
    ) -> Self {
        Self {
            timer: Timer::new(timer_config),
            controller: InputController::new(input_map, input_getter),
            time_getter,
            game,
        }
    }

    pub fn play(&mut self) {
        self.start_timer();
        while (self.update()) {}
    }

    fn update(&mut self) -> bool {
        let game_state = self.game.get_state();
        let continue_updating = self.handle_some_action(game_state);
        self.handle_timer(game_state);
        continue_updating
    }

    fn start_timer(&mut self) {
        self.timer.start((self.time_getter)());
    }

    fn handle_some_action(&mut self, game_state: GameState) -> bool {
        self.controller
            .get_input_action()
            .map_or(true, |a| self.handle_action(a, game_state))
    }

    fn handle_action(&mut self, action: Action, game_state: GameState) -> bool {
        match (action, game_state) {
            (Action::Game(action), GameState::Active) => {
                self.handle_game_action(action);
            }
            (Action::State(action), _) => {
                self.handle_state_action(action, game_state)
            }
            (Action::Quit, _) => return false,
            _ => (),
        }
        return true;
    }

    fn handle_timer(&mut self, game_state: GameState) {
        if self.timer.update((self.time_getter)()).unwrap()
            && game_state == GameState::Active
        {
            self.game.tick();
        }
    }

    fn handle_game_action(&mut self, action: GameAction) {
        match action {
            GameAction::Move(by) => self.game.move_by(by),
            GameAction::Rotate(counter_clk) => self.game.rotate(counter_clk),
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
            (StateAction::Pause, GameState::Active) => self.game.pause(),
            (StateAction::Resume, GameState::Paused) => self.game.resume(),
            _ => (),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;
}
