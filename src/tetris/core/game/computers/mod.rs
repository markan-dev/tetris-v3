use crate::tetris::core::computer::level::LevelComputer;

pub struct GameComputers {
    pub level: Box<dyn LevelComputer>,
}

impl GameComputers {
    pub fn new(level_computer: Box<dyn LevelComputer>) -> Self {
        Self {
            level: level_computer,
        }
    }
}
