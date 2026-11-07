use crate::backend::score_computer::ScoredActionConfig;

#[derive(Debug, Clone)]
pub struct ScoreComputerConfig {
    pub single: ScoredActionConfig,
    pub double: ScoredActionConfig,
    pub triple: ScoredActionConfig,
    pub tetris: ScoredActionConfig,
    pub mini_t_spin: ScoredActionConfig,
    pub t_spin: ScoredActionConfig,
    pub mini_t_spin_single: ScoredActionConfig,
    pub t_spin_single: ScoredActionConfig,
    pub mini_t_spin_double: ScoredActionConfig,
    pub t_spin_double: ScoredActionConfig,
    pub t_spin_triple: ScoredActionConfig,
    pub soft_drop: ScoredActionConfig,
    pub hard_drop: ScoredActionConfig,
    pub perfect_clear_single: ScoredActionConfig,
    pub perfect_clear_double: ScoredActionConfig,
    pub perfect_clear_triple: ScoredActionConfig,
    pub perfect_clear_tetris: ScoredActionConfig,
    pub combo: ScoredActionConfig,
    pub cancel_combo: ScoredActionConfig,
    pub back_to_back: ScoredActionConfig,
    pub cancel_back_to_back: ScoredActionConfig,
}
