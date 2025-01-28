pub mod t_spin_score;

use t_spin_score::TSpinScore;

pub struct TSpinsScoreTable {
    pub no_lines: TSpinScore,
    pub single: TSpinScore,
    pub double: TSpinScore,
    pub triple: u32,
}
