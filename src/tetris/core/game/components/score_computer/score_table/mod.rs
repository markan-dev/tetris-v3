mod drops;
mod line_clears;
mod mini_t_spins;
mod perfect_clear;
mod t_spins;

pub use drops::*;
pub use line_clears::*;
pub use mini_t_spins::*;
pub use perfect_clear::*;
pub use t_spins::*;

pub struct ScoreTable {
    pub line_clears: LineClearsScoreTable,
    pub mini_t_spins: MiniTSpinsScoreTable,
    pub t_spins: TSpinsScoreTable,
    pub drops: DropsScoreTable,
    pub perfect_clear: PerfectClearScoreTable,
    pub combo: usize,
    pub back_to_back_multiplier: f64,
}
