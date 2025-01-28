mod drops;
mod line_clears;
mod perfect_clear;
mod t_spins;

pub use drops::*;
pub use line_clears::*;
pub use perfect_clear::*;
pub use t_spins::*;

pub struct ScoreTable {
    pub line_clears: LineClearsScoreTable,
    pub t_spins: TSpinsScoreTable,
    pub drops: DropsScoreTable,
    pub perfect_clear: PerfectClearScoreTable,
    pub combo: u32,
    pub back_to_back_multiplier: f32,
}
