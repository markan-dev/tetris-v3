use crate::tetris::core::computer::level::LevelComputer;

pub struct LevelComputerMock;

impl LevelComputerMock {
    pub fn new() -> Self {
        Self
    }
}

impl LevelComputer for LevelComputerMock {
    fn compute_level_delta(&mut self, _lines: usize) -> usize {
        0
    }
}
