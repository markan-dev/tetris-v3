use crate::core::game::components::level_computer::LevelComputer;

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
    fn compute(&mut self, _lines: u32) -> u32 {
        0
    }
}
