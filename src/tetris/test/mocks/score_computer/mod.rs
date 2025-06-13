use arrayvec::ArrayVec;

use crate::core::game::components::score_computer::{
    Points,
    ScoreComputer,
    ScoredAction,
};

pub struct ScoreComputerMock;

impl ScoreComputerMock {
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Default for ScoreComputerMock {
    fn default() -> Self {
        Self::new()
    }
}

impl<const MAX_SCORED_ACTIONS: usize> ScoreComputer<MAX_SCORED_ACTIONS>
    for ScoreComputerMock
{
    fn compute(
        &mut self,
        _actions: &[ScoredAction],
        _level: u64,
        _lines: Option<u8>,
    ) -> ArrayVec<Points, MAX_SCORED_ACTIONS> {
        ArrayVec::new()
    }
}
