mod t_spin_score;

pub use t_spin_score::*;

pub struct TSpinsScoreTable {
    pub no_lines: TSpinScore,
    pub single: TSpinScore,
    pub double: TSpinScore,
    pub triple: u32,
}
