use crate::core::score_computer::{
    Points, PointsLabel, ScoreComputer, ScoredAction,
};

pub struct ScoreComputerMock;

impl ScoreComputerMock {
    pub fn new() -> Self {
        Self {}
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
