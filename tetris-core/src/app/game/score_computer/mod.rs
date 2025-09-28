mod points;

use arrayvec::ArrayVec;
pub use points::*;

use crate::app::game::ScoredAction;

pub trait ScoreComputer<
    const MAX_SCORED_ACTION_C: usize,
    const MAX_POINTS_C: usize,
>
{
    fn compute(
        &mut self,
        scored_actions: ArrayVec<ScoredAction, MAX_SCORED_ACTION_C>,
        level: u64,
        lines: Option<usize>,
    ) -> ArrayVec<Points, MAX_POINTS_C>;
}
