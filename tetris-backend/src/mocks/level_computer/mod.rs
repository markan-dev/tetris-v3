use tetris_core::computers::LevelComputer;

pub struct LevelComputerMock {
    initial_level: u64,
}

impl LevelComputerMock {
    #[must_use]
    pub const fn new(initial_level: u64) -> Self {
        Self { initial_level }
    }
}

impl LevelComputer for LevelComputerMock {
    fn compute(&self, _lines: u64) -> u64 {
        self.initial_level
    }
}
