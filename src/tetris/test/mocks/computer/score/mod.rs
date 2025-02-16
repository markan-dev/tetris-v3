use crate::core::game::score_computer::{
    Points, PointsLabel, ScoreComputer, ScoredAction,
};

pub struct ScoreComputerMock;

impl ScoreComputerMock {
    #[must_use]
    pub const fn new() -> Self {
        Self {}
    }
}

impl Default for ScoreComputerMock {
    fn default() -> Self {
        Self::new()
    }
}

impl ScoreComputer for ScoreComputerMock {
    type PointsLabel = PointsLabel;

    fn compute_score(
        &mut self,
        _actions: &[ScoredAction],
        _level: usize,
    ) -> Vec<Points<PointsLabel>> {
        Vec::new()
    }

    fn reset_combo(&mut self) {}
}
