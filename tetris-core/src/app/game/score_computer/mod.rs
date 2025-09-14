mod points;
mod scored_action;

use arrayvec::ArrayVec;
pub use points::*;
pub use scored_action::*;

pub trait ScoreComputer<const MAX_POINTS_C: usize> {
    fn compute(
        &mut self,
        scored_actions: &[ScoredAction],
        level: u64,
        lines: Option<u8>,
    ) -> ArrayVec<Points, MAX_POINTS_C>;
}
