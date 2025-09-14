use arrayvec::ArrayVec;

use crate::app::game::score_computer::{Points, ScoreComputer, ScoredAction};

#[derive(Debug, Clone)]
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

impl<const MAX_POINTS_C: usize> ScoreComputer<MAX_POINTS_C>
    for ScoreComputerMock
{
    fn compute(
        &mut self,
        _actions: &[ScoredAction],
        _level: u64,
        _lines: Option<u8>,
    ) -> ArrayVec<Points, MAX_POINTS_C> {
        ArrayVec::new()
    }
}
