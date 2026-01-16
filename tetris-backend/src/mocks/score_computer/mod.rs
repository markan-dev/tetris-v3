use core::iter;

use tetris_core::arrayvec::ArrayVec;
use tetris_core::computers::score_computer::{
    Points,
    ScoreComputer,
    ScoredAction,
};

#[derive(Debug, Clone)]
pub struct ScoreComputerMock;

#[must_use]
const fn label(action: ScoredAction) -> &'static str {
    match action {
        ScoredAction::MiniTSpin => "MiniTSpin",
        ScoredAction::TSpin => "TSpin",
        ScoredAction::SoftDrop => "SoftDrop",
        ScoredAction::HardDrop(_) => "HardDrop",
        ScoredAction::PerfectClear => "PerfectClear",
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
            lines.map(|line_count| Points::new("Lines", line_count as u64)),
        );
        actions
            .into_iter()
            .map(|a| Points::new(label(a), level))
            .chain(lines_action.flatten())
            .collect()
    }
}
