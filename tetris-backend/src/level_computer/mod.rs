use tetris_core::game::computers::LevelComputer;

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
    fn compute(&self, lines: u64) -> u64 {
        self.initial_level + lines / self.interval
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use test_case::test_case;

    use super::*;

    #[test_case(0, 2; "level_0")]
    #[test_case(1, 2; "level_1")]
    #[test_case(5, 2; "level_5")]
    #[test_case(6, 3; "level_6")]
    #[test_case(7, 3; "level_7")]
    #[test_case(18, 5; "level_18")]
    #[test_case(19, 5; "level_19")]
    fn test_compute(lines: u64, expected_level: u64) {
        let level_computer = LevelComputerImpl::new(2, 6);
        assert_eq!(level_computer.compute(lines), expected_level);
        assert_eq!(level_computer.compute(1), 2);
        assert_eq!(level_computer.compute(6), 3);
        assert_eq!(level_computer.compute(8), 3);
        assert_eq!(level_computer.compute(19), 5);
    }
}
