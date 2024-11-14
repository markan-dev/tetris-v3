use std::{hash::Hash, time::Duration};

use super::{Game, GameState};
use crate::tetris::{
    config::TimerConfig,
    core::{
        action::{GameAction, StateAction},
        Action, Timer,
    },
    input_map::{InputKeys, InputMap},
    ControllerConfig,
};

pub struct GameController<T> {
    timer: Timer,
    input_map: InputMap<T>,
    input_getter: Box<dyn Fn() -> Option<T>>,
    time_getter: Box<dyn Fn() -> Duration>,
    game: Box<dyn Game>,
}

impl<T> GameController<T>
where
    T: Hash + Eq + Copy,
{
    pub fn new(
        config: &'static ControllerConfig<T>,
        input_getter: Box<dyn Fn() -> Option<T>>,
        time_getter: Box<dyn Fn() -> Duration>,
        game: Box<dyn Game>,
    ) -> Self {
        Self {
            timer: Timer::new(&config.timer),
            input_map: InputMap::new(&config.input_keys),
            input_getter,
            time_getter,
            game,
        }
    }

    pub fn play(&mut self) {
        self.reset_timer();
        while (self.update()) {}
    }

    fn update(&mut self) -> bool {
        let game_state = self.game.get_state();
        let continue_updating = self.handle_some_action(game_state);
        self.handle_timer(game_state);
        continue_updating
    }

    fn reset_timer(&mut self) {
        self.timer.reset((self.time_getter)());
    }

    fn handle_some_action(&mut self, game_state: GameState) -> bool {
        self.input_map
            .get_action((self.input_getter)())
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
        };
        true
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
            (StateAction::Pause, _) => self.toggle_game_state(game_state),
            _ => (),
        }
    }

    fn toggle_game_state(&mut self, game_state: GameState) {
        match game_state {
            GameState::Active => self.game.pause(),
            GameState::Paused => {
                self.game.resume();
                self.reset_timer();
            }
            _ => (),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_play() {
        todo!()
    }
}
