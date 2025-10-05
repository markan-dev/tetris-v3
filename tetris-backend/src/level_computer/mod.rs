use tetris_core::game::LevelComputer;

pub struct LevelComputerImpl {
    initial_level: u64,
    interval: u64,
}

impl LevelComputerImpl {
    #[must_use]
    pub const fn new(initial_level: u64, interval: u64) -> Self {
        Self {
            initial_level,
            interval,
        }
    }
}

impl LevelComputer for LevelComputerImpl {
    fn compute(&mut self, lines: u64) -> u64 {
        self.initial_level + lines / self.interval
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn test_compute() {
        todo!()
    }
}
