pub(crate) use name::*;

mod name;

pub struct GameState {
    pub name: GameStateName,
    pub level: usize,
    pub score: usize,
}

impl GameState {
    pub fn new(level: usize) -> Self {
        Self {
            name: GameStateName::Initialized,
            level,
            score: 0,
        }
    }
}
