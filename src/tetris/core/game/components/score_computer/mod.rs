mod config;
mod r#impl;
mod points;
mod scored_action;

use arrayvec::ArrayVec;
pub use config::*;
pub use r#impl::*;
pub use points::*;
pub use scored_action::*;

pub trait ScoreComputer<const MAX_SCORED_ACTIONS: usize> {
    fn compute(
        &mut self,
        scored_actions: &[ScoredAction],
        level: u64,
        lines: Option<u8>,
    ) -> ArrayVec<Points, MAX_SCORED_ACTIONS>;
}
