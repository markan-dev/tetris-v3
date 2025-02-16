use crate::core::game::level_computer::LevelComputer;

pub struct LevelComputerMock;

impl LevelComputerMock {
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Default for LevelComputerMock {
    fn default() -> Self {
        Self::new()
    }
}

impl LevelComputer for LevelComputerMock {
    fn compute_level_delta(&mut self, _lines: usize) -> usize {
        0
    }
}
