use super::LevelComputer;

pub struct FixedLevelComputerImpl {
    lines_per_level: usize,
    line_count: usize,
}

impl FixedLevelComputerImpl {
    #[must_use]
    pub const fn new(lines_per_level: usize) -> Self {
        Self {
            lines_per_level,
            line_count: 0,
        }
    }
}

impl LevelComputer for FixedLevelComputerImpl {
    fn compute_level_delta(&mut self, lines: usize) -> usize {
        self.line_count += lines;
        let levels = self.line_count / self.lines_per_level;
        self.line_count %= self.lines_per_level;
        levels
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_new() {
        let level_computer = FixedLevelComputerImpl::new(0);

        assert_eq!(level_computer.line_count, 0);
    }

    #[test]
    fn test_compute_level_delta() {
        let mut level_computer = FixedLevelComputerImpl::new(3);
        let lines = [0, 1, 2, 4, 5];
        let expected = [0, 0, 1, 1, 2];

        let mut actual = [0; 5];
        lines.iter().enumerate().for_each(|(i, lines)| {
            actual[i] = level_computer.compute_level_delta(*lines);
        });

        assert_eq!(actual, expected);
    }
}
