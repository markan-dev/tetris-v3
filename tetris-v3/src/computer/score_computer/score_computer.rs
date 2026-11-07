use arrayvec::ArrayVec;

use crate::computer::score_computer::{Points, ScoredAction};

pub trait ScoreComputer<
    const MAX_SCORED_ACTION_C: usize,
    const MAX_POINTS_C: usize,
>
{
    #[must_use]
    fn compute(
        &mut self,
        scored_actions: ArrayVec<ScoredAction, MAX_SCORED_ACTION_C>,
        level: u64,
        lines: Option<usize>,
    ) -> ArrayVec<Points, MAX_POINTS_C>;
}
