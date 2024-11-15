use std::{
    cell::{RefCell, RefMut},
    rc::Rc,
};

use crossterm::style::SetUnderlineColor;

use crate::tetris::{Game, GameState, Vector2I};

pub struct GameMock {
    state: GameState,
    called_method_names: Rc<RefCell<Vec<String>>>,
    end_after_method: Option<String>,
}

impl GameMock {
    pub fn new(
        called_method_names: Rc<RefCell<Vec<String>>>,
        end_after_method: Option<String>,
    ) -> Self {
        Self {
            state: GameState::Initialized,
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
        if let Some(method_name) = &self.end_after_method {
            if name == *method_name {
                self.state = GameState::Ended;
            }
        }
    }
}

impl Game for GameMock {
    fn get_state(&self) -> GameState {
        self.state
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

    fn hold(&mut self) {
        self.add_method_name("Hold");
    }

    fn play(&mut self) {
        self.state = GameState::Active;
        self.add_method_name("Play");
    }

    fn pause(&mut self) {
        self.state = GameState::Paused;
        self.add_method_name("Pause");
    }

    fn resume(&mut self) {
        self.state = GameState::Active;
        self.add_method_name("Resume");
    }
}
