use core::iter;

use crate::arrayvec::ArrayVec;
use crate::core::computer::ScoreComputer;
use crate::core::{Points, ScoredAction};

#[derive(Debug, Clone)]
pub struct ScoreComputerMock;

#[must_use]
const fn label(action: ScoredAction) -> &'static [u8] {
    match action {
        ScoredAction::MiniTSpin => b"MiniTSpin",
        ScoredAction::TSpin => b"TSpin",
        ScoredAction::SoftDrop => b"SoftDrop",
        ScoredAction::HardDrop(_) => b"HardDrop",
        ScoredAction::PerfectClear => b"PerfectClear",
    }
}

impl<const MAX_SCORED_ACTION_C: usize, const MAX_POINTS_C: usize>
    ScoreComputer<MAX_SCORED_ACTION_C, MAX_POINTS_C> for ScoreComputerMock
{
    fn compute(
        &mut self,
        actions: ArrayVec<ScoredAction, MAX_SCORED_ACTION_C>,
        level: u64,
        lines: Option<usize>,
    ) -> ArrayVec<Points, MAX_POINTS_C> {
        let lines_action = iter::once(
            lines.map(|line_count| Points::new(b"Lines", line_count as u64)),
        );
        actions
            .into_iter()
            .map(|a| Points::new(label(a), level))
            .chain(lines_action.flatten())
            .collect()
    }
}
