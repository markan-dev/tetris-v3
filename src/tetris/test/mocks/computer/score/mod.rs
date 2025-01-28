use crate::core::computer::ScoreComputer;

pub struct ScoreComputerMock;

impl ScoreComputerMock {
    pub fn new() -> Self {
        Self {}
    }
}

impl ScoreComputer for ScoreComputerMock {}
