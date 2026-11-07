use core::time::Duration;
use std::borrow::Cow;
use std::format;

use crate::arrayvec::ArrayVec;
use crate::backend::game::GameStatus;
use crate::core::Game;

#[derive(Debug, Clone)]
pub struct GameMock<const MAX_METHOD_NAME_C: usize> {
    pub called_methods: ArrayVec<Cow<'static, str>, MAX_METHOD_NAME_C>,
    end_after: Option<u32>,
    counter: u32,
    status: GameStatus,
}

impl<const MAX_METHOD_NAME_C: usize> GameMock<MAX_METHOD_NAME_C> {
    #[must_use]
    pub fn new(end_after: Option<u32>) -> Self {
        Self {
            called_methods: ArrayVec::new(),
            end_after,
            counter: 0,
            status: GameStatus::Initialized,
        }
    }

    fn add_method_name(&mut self, name: Cow<'static, str>) {
        self.called_methods.push(name);
        self.counter += 1;
        if self.end_after.is_some_and(|max| self.counter >= max) {
            self.status = GameStatus::Ended;
        }
    }
}

impl<const MAX_METHOD_NAME_C: usize> Game for GameMock<MAX_METHOD_NAME_C> {
    type State = GameStatus;

    fn state(&self) -> &Self::State {
        &self.status
    }

    fn clear_state(&mut self) {}

    fn move_x(&mut self, by: i32) {
        self.add_method_name(format!("move_by({by:?})").into());
    }

    fn rotate(&mut self, by: i32) {
        self.add_method_name(format!("rotate({by:?})").into());
    }

    fn hard_drop(&mut self) {
        self.add_method_name("hard_drop()".into());
    }

    fn soft_drop(&mut self) {
        self.add_method_name("soft_drop()".into());
    }

    fn hold(&mut self) {
        self.add_method_name("hold()".into());
    }

    fn play(&mut self) {
        self.status = GameStatus::Active;
        self.add_method_name("play()".into());
    }

    fn pause(&mut self) {
        self.status = GameStatus::Paused;
        self.add_method_name("pause()".into());
    }

    fn resume(&mut self) {
        self.status = GameStatus::Active;
        self.add_method_name("resume()".into());
    }

    fn process(&mut self, delta: Duration) {
        self.add_method_name(format!("process({delta:?})").into());
    }
}
