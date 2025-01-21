use crate::core::computer::score::ScoreComputer;

pub struct ScoreComputerMock;

impl ScoreComputerMock {
    pub fn new() -> Self {
        Self {}
    }
}

impl ScoreComputer for ScoreComputerMock {}
