mod r#impl;
mod points;
mod scored_action;

pub use r#impl::*;
pub use points::*;
pub use scored_action::*;

pub trait ScoreComputer {
    fn compute_score(
        &mut self,
        scored_actions: &[ScoredAction],
        level: usize,
        lines: Option<usize>,
    ) -> Vec<Points>;
}
