use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;

use crate::core::game::{Game, GameStateName, GameStats};
pub type MethodName = Cow<'static, str>;

pub struct GameMock {
    state: GameStateName,
    called_methods: Rc<RefCell<Vec<MethodName>>>,
    end_after_method: Option<MethodName>,
}

impl GameMock {
    pub fn new(
        called_methods: Rc<RefCell<Vec<MethodName>>>,
        end_after_method: Option<&'static str>,
    ) -> Self {
        Self {
            state: GameStateName::Initialized,
            called_methods,
            end_after_method: end_after_method.map(Cow::from),
        }
    }

    fn add_method_name(&mut self, name: Cow<'static, str>) {
        self.called_methods.borrow_mut().push(name.clone());
        if Some(name) == self.end_after_method {
            self.state = GameStateName::Ended;
        }
    }
}

impl Game for GameMock {
    fn get_state_name(&self) -> &GameStateName {
        &self.state
    }

    fn get_stats(&self) -> &GameStats {
        &GameStats { level: 0, score: 0 }
    }

    fn update(&mut self) {
        self.add_method_name("Update".into());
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

    fn soft_drop(&mut self) {
        self.add_method_name("SoftDrop".into());
    }

    fn hold(&mut self) {
        self.add_method_name("Hold".into());
    }

    fn play(&mut self) {
        self.state = GameStateName::Active;
        self.add_method_name("Play".into());
    }

    fn pause(&mut self) {
        self.state = GameStateName::Paused;
        self.add_method_name("Pause".into());
    }

    fn resume(&mut self) {
        self.state = GameStateName::Active;
        self.add_method_name("Resume".into());
    }
}
