use tetris_core::app::game::LevelComputer;

pub struct LevelComputerImpl {
    interval: u8,
    lines: u64,
}

impl LevelComputerImpl {
    #[must_use]
    pub fn new(per: u8, initial_level: u64) -> Self {
        Self {
            interval: per,
            lines: initial_level * u64::from(per),
        }
    }
}

impl LevelComputer for LevelComputerImpl {
    fn compute(&mut self, line_count: usize) -> u64 {
        self.lines += line_count as u64;
        self.lines / u64::from(self.interval)
    }
}
