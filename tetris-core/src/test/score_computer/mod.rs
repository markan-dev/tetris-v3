use arrayvec::ArrayVec;

use crate::app::game::ScoredAction;
use crate::app::game::score_computer::{Points, ScoreComputer};

#[derive(Debug, Clone)]
pub struct ScoreComputerMock;

impl<const MAX_SCORED_ACTION_C: usize, const MAX_POINTS_C: usize>
    ScoreComputer<MAX_SCORED_ACTION_C, MAX_POINTS_C> for ScoreComputerMock
{
    fn compute(
        &mut self,
        _actions: ArrayVec<ScoredAction, MAX_SCORED_ACTION_C>,
        _level: u64,
        _lines: Option<usize>,
    ) -> ArrayVec<Points, MAX_POINTS_C> {
        ArrayVec::new()
    }
}
