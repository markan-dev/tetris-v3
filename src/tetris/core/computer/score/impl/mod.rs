use super::ScoreComputer;
use super::score_table::ScoreTable;
use crate::config::ScoreComputerConfig;

pub struct ScoreComputerImpl<'a> {
    score_table: &'a ScoreTable,
}

impl<'a> ScoreComputerImpl<'a> {
    #[must_use]
    pub const fn new(config: &'a ScoreComputerConfig) -> Self {
        Self {
            score_table: &config.score_table,
        }
    }
}

impl ScoreComputer for ScoreComputerImpl<'_> {}
