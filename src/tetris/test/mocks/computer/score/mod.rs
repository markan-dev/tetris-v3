use crate::core::game::score_computer::{Points, ScoreComputer, ScoredAction};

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
    fn compute_score(
        &mut self,
        _actions: &[ScoredAction],
        _level: usize,
        _lines: Option<usize>,
    ) -> Vec<Points> {
        Vec::new()
    }
}
