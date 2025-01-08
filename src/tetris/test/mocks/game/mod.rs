use std::cell::RefCell;
use std::rc::Rc;

use crate::tetris::core::game::Game;
use crate::tetris::core::game::state::name::GameStateName;
use crate::tetris::core::game::state::stats::GameStats;
use crate::tetris::core::vector2i::Vector2I;

pub struct GameMock {
    state: GameStateName,
    called_method_names: Rc<RefCell<Vec<String>>>,
    end_after_method: Option<String>,
}

impl GameMock {
    pub fn new(
        called_method_names: Rc<RefCell<Vec<String>>>,
        end_after_method: Option<String>,
    ) -> Self {
        Self {
            state: GameStateName::Initialized,
            called_method_names,
            end_after_method,
        }
    }

    fn add_method_name<T>(&mut self, name: T)
    where
        T: ToString,
    {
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
        unimplemented!()
    }

    fn update(&mut self) {
        self.add_method_name("Update");
    }

    fn move_by(&mut self, by: Vector2I) {
        self.add_method_name(format!("MoveBy({:?})", by));
    }

    fn rotate(&mut self, left: bool) {
        self.add_method_name(format!("Rotate({:?})", left));
    }

    fn hard_drop(&mut self, lock: bool) {
        self.add_method_name(format!("HardDrop({:?})", lock));
    }

    fn hold_and_render(&mut self) {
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
