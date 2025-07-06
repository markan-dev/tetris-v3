use std::borrow::Cow;
use std::format;
use std::time::Duration;

use crate::arrayvec::ArrayVec;
use crate::game::{Game, GameState2, GameStatus};

pub type MethodName = Cow<'static, str>;

#[derive(Debug, Clone)]
pub struct GameMock<const METHOD_NAME_C: usize> {
    pub called_methods: ArrayVec<MethodName, METHOD_NAME_C>,
    end_after: Option<u16>,
    counter: u16,
    state: GameState2,
}

impl<const METHOD_NAME_C: usize> GameMock<METHOD_NAME_C> {
    #[must_use]
    pub const fn new(end_after: Option<u16>) -> Self {
        Self {
            called_methods: ArrayVec::new_const(),
            end_after,
            counter: 0,
            state: GameState2 {
                status: GameStatus::Initialized,
                level: 0,
                score: 0,
            },
        }
    }

    fn add_method_name(&mut self, name: Cow<'static, str>) {
        self.called_methods.push(name);
        self.counter += 1;
        if self.end_after.is_some_and(|max| self.counter >= max) {
            self.state.status = GameStatus::Ended;
        }
    }
}

impl<const METHOD_NAME_C: usize> Game for GameMock<METHOD_NAME_C> {
    fn state(&self) -> &GameState2 {
        &self.state
    }

    fn move_by(&mut self, by: i16) {
        self.add_method_name(format!("move_by({by:?})").into());
    }

    fn rotate(&mut self, by: i16) {
        self.add_method_name(format!("rotate({by:?})").into());
    }

    fn hard_drop(&mut self, lock: bool) {
        self.add_method_name(format!("hard_drop({lock:?})").into());
    }

    fn soft_drop(&mut self) {
        self.add_method_name("soft_drop()".into());
    }

    fn hold(&mut self) {
        self.add_method_name("hold()".into());
    }

    fn play(&mut self) {
        self.state.status = GameStatus::Active;
        self.add_method_name("play()".into());
    }

    fn pause(&mut self) {
        self.state.status = GameStatus::Paused;
        self.add_method_name("pause()".into());
    }

    fn resume(&mut self) {
        self.state.status = GameStatus::Active;
        self.add_method_name("resume()".into());
    }

    fn process(&mut self, delta: Duration) {
        self.add_method_name(format!("process({delta:?})").into());
    }
}
