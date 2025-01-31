use crate::core::LevelComputer;
use crate::core::score_computer::ScoreComputer;

pub struct GameComputers<PointsLabel> {
    pub level: Box<dyn LevelComputer>,
    pub score: Box<dyn ScoreComputer<PointsLabel = PointsLabel>>,
}

impl<PointsLabel> GameComputers<PointsLabel> {
    #[must_use]
    pub fn new(
        level_computer: Box<dyn LevelComputer>,
        score_computer: Box<dyn ScoreComputer<PointsLabel = PointsLabel>>,
    ) -> Self {
        Self {
            level: level_computer,
            score: score_computer,
        }
    }
}
