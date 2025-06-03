use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;

use crate::core::game::state::GameState;
use crate::core::game::{Game, GameOptions};
pub type MethodName = Cow<'static, str>;

pub struct GameMock {
    called_methods: Rc<RefCell<Vec<MethodName>>>,
    end_after: Option<u32>,
    counter: u32,
    state: GameState,
}

impl GameMock {
    pub const fn new(
        called_methods: Rc<RefCell<Vec<MethodName>>>,
        end_after: Option<u32>,
    ) -> Self {
        Self {
            called_methods,
            end_after,
            counter: 0,
            state: GameState::new(&GameOptions {
                initial_level: 0,
                ghost_enabled: false,
            }),
        }
    }

    fn add_method_name(&mut self, name: Cow<'static, str>) {
        self.called_methods.borrow_mut().push(name);
        self.counter += 1;
        self.state.is_finished =
            self.end_after.is_some_and(|max| self.counter >= max);
    }
}

impl Game for GameMock {
    fn state(&self) -> &GameState {
        &self.state
    }

    fn move_by(&mut self, by: i32) {
        self.add_method_name(format!("Move({by:?})").into());
    }

    fn rotate(&mut self, left: bool) {
        self.add_method_name(format!("Rotate({left:?})").into());
    }

    fn hard_drop(&mut self, lock: bool) {
        self.add_method_name(format!("HardDrop({lock:?})").into());
    }

    fn soft_drop(&mut self, is_auto: bool) {
        self.add_method_name(format!("SoftDrop({is_auto:?})").into());
    }

    fn hold(&mut self) {
        self.add_method_name("Hold".into());
    }

    fn play(&mut self) {
        self.add_method_name("Play".into());
    }

    fn pause(&mut self) {
        self.add_method_name("Pause".into());
    }

    fn resume(&mut self) {
        self.add_method_name("Resume".into());
    }
}
