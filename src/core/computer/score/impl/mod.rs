use super::ScoreComputer;
use crate::config::score_computer::ScoreComputerConfig;

pub struct ScoreComputerImpl<'a> {
    config: &'a ScoreComputerConfig,
}

impl<'a> ScoreComputerImpl<'a> {
    #[must_use]
    pub const fn new(config: &'a ScoreComputerConfig) -> Self {
        Self { config }
    }
}

impl ScoreComputer for ScoreComputerImpl<'_> {}
