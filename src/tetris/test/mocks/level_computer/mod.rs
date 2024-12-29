use crate::tetris::LevelComputer;

pub struct LevelComputerMock;

impl LevelComputerMock {
    pub fn new() -> Self {
        Self
    }
}

impl LevelComputer for LevelComputerMock {
    fn compute_level_delta(&mut self, lines: usize) -> usize {
        0
    }
}
