use crate::core::game::components::score_computer::{
    Points, ScoreComputer, ScoredAction,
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
    fn compute(
        &mut self,
        _actions: &[ScoredAction],
        _level: u32,
        _lines: Option<u32>,
    ) -> Vec<Points> {
        Vec::new()
    }
}
