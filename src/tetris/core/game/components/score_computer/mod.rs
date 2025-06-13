mod config;
mod r#impl;
mod points;
mod scored_action;

pub use config::*;
pub use r#impl::*;
pub use points::*;
pub use scored_action::*;

pub trait ScoreComputer {
    fn compute(
        &mut self,
        scored_actions: &[ScoredAction],
        level: u64,
        lines: Option<u8>,
    ) -> Vec<Points>;
}
