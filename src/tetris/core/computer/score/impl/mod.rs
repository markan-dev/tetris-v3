use super::ScoreComputer;
use crate::tetris::config::score_computer::ScoreComputerConfig;

pub struct ScoreComputerImpl<'a> {
    config: &'a ScoreComputerConfig,
}

impl<'a> ScoreComputerImpl<'a> {
    pub fn new(config: &'a ScoreComputerConfig) -> Self {
        Self { config }
    }
}

impl<'a> ScoreComputer for ScoreComputerImpl<'a> {}
