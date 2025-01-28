pub mod drops;
pub mod line_clears;
pub mod perfect_clear;
pub mod t_spins;

use drops::DropsScoreTable;
use line_clears::LineClearsScoreTable;
use perfect_clear::PerfectClearScoreTable;
use t_spins::TSpinsScoreTable;

pub struct ScoreTable {
    pub line_clears: LineClearsScoreTable,
    pub t_spins: TSpinsScoreTable,
    pub drops: DropsScoreTable,
    pub perfect_clear: PerfectClearScoreTable,
    pub combo: u32,
    pub back_to_back_multiplier: f32,
}
