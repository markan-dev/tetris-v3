mod r#impl;
mod points;
mod score_table;
mod scored_action;
mod state;

pub use r#impl::*;
pub use points::*;
pub use score_table::*;
pub use scored_action::*;
pub use state::*;

pub trait ScoreComputer {
    type PointsLabel;

    fn reset_combo(&mut self);
    fn compute_score(
        &mut self,
        actions: &[ScoredAction],
        level: usize,
    ) -> Vec<Points<Self::PointsLabel>>;
}
