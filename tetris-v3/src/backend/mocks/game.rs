use core::cell::RefCell;
use core::time::Duration;
use std::format;
use std::rc::Rc;

use crate::backend::game::GameStatus;
use crate::core::Game;

#[derive(Default)]
pub struct GameStateMock {
    pub called_methods: Vec<String>,
    pub status: GameStatus,
}

pub struct GameMock {
    end_after: Option<u32>,
    counter: u32,
    state: Rc<RefCell<GameStateMock>>,
}

impl GameMock {
    #[must_use]
    pub fn new(
        state: Rc<RefCell<GameStateMock>>,
        end_after: Option<u32>,
    ) -> Self {
        Self {
            end_after,
            counter: 0,
            state,
        }
    }

    fn set_status(&self, status: GameStatus) {
        self.state.borrow_mut().status = status;
    }

    #[allow(clippy::needless_pass_by_value)]
    fn add_method_name(&mut self, name: impl ToString) {
        let mut state = self.state.borrow_mut();
        state.called_methods.push(name.to_string());
        self.counter += 1;
        if self.end_after.is_some_and(|max| self.counter >= max) {
            state.status = GameStatus::Ended;
        }
    }
}

impl Game for GameMock {
    type State = u32;

    fn status(&self) -> GameStatus {
        self.state.borrow().status
    }

    fn state(&self) -> &Self::State {
        &self.counter
    }

    fn clear_state(&mut self) {}

    fn move_x(&mut self, by: i32) {
        self.add_method_name(format!("move_by({by:?})"));
    }

    fn rotate(&mut self, by: i32) {
        self.add_method_name(format!("rotate({by:?})"));
    }

    fn hard_drop(&mut self) {
        self.add_method_name("hard_drop()");
    }

    fn soft_drop(&mut self) {
        self.add_method_name("soft_drop()");
    }

    fn hold(&mut self) {
        self.add_method_name("hold()");
    }

    fn play(&mut self) {
        self.set_status(GameStatus::Active);
        self.add_method_name("play()");
    }

    fn pause(&mut self) {
        self.set_status(GameStatus::Paused);
        self.add_method_name("pause()");
    }

    fn resume(&mut self) {
        self.set_status(GameStatus::Active);
        self.add_method_name("resume()");
    }

    fn process(&mut self, delta: Duration) {
        self.add_method_name(format!("process({delta:?})"));
    }
}
