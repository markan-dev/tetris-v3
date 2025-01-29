use crate::core::score_computer::{Points, ScoreComputer, ScoredAction};

pub struct ScoreComputerMock;

impl ScoreComputerMock {
    pub fn new() -> Self {
        Self {}
    }
}

impl ScoreComputer for ScoreComputerMock {
    fn compute_score(
        &mut self,
        _actions: &[ScoredAction],
        _level: usize,
    ) -> Vec<Points> {
        Vec::new()
    }

    fn reset_combo(&mut self) {}
}
