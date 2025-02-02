use std::cell::RefCell;
use std::rc::Rc;

use crate::core::game::{Game, GameStateName, GameStats};

pub struct GameMock {
    state: GameStateName,
    called_method_names: Rc<RefCell<Vec<String>>>,
    end_after_method: Option<String>,
}

impl GameMock {
    pub const fn new(
        called_method_names: Rc<RefCell<Vec<String>>>,
        end_after_method: Option<String>,
    ) -> Self {
        Self {
            state: GameStateName::Initialized,
            called_method_names,
            end_after_method,
        }
    }

    fn add_method_name(&mut self, name: &str) {
        let name = name.to_string();
        self.called_method_names.borrow_mut().push(name.clone());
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
        self.add_method_name("Update");
    }

    fn move_by(&mut self, by: i32) {
        self.add_method_name(&format!("Move({by:?})"));
    }

    fn rotate(&mut self, left: bool) {
        self.add_method_name(&format!("Rotate({left:?})"));
    }

    fn hard_drop(&mut self, lock: bool) {
        self.add_method_name(&format!("HardDrop({lock:?})"));
    }

    fn soft_drop(&mut self) {
        self.add_method_name("SoftDrop");
    }

    fn hold(&mut self) {
        self.add_method_name("Hold");
    }

    fn play(&mut self) {
        self.state = GameStateName::Active;
        self.add_method_name("Play");
    }

    fn pause(&mut self) {
        self.state = GameStateName::Paused;
        self.add_method_name("Pause");
    }

    fn resume(&mut self) {
        self.state = GameStateName::Active;
        self.add_method_name("Resume");
    }
}
