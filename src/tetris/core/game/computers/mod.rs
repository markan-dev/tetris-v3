use crate::tetris::core::computer::level::LevelComputer;
use crate::tetris::core::computer::score::ScoreComputer;

pub struct GameComputers {
    pub level: Box<dyn LevelComputer>,
    pub score: Box<dyn ScoreComputer>,
}

impl GameComputers {
    #[must_use]
    pub fn new(
        level_computer: Box<dyn LevelComputer>,
        score_computer: Box<dyn ScoreComputer>,
    ) -> Self {
        Self {
            level: level_computer,
            score: score_computer,
        }
    }
}
