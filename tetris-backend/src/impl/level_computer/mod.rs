use tetris_core::app::game::LevelComputer;

pub struct LevelComputerImpl {
    per: u8,
    lines: u64,
}

impl LevelComputerImpl {
    #[must_use]
    pub fn new(per: u8, initial_level: u64) -> Self {
        Self {
            per,
            lines: initial_level * u64::from(per),
        }
    }
}

impl LevelComputer for LevelComputerImpl {
    fn compute(&mut self, lines: u8) -> u64 {
        self.lines += u64::from(lines);
        self.lines / u64::from(self.per)
    }
}
