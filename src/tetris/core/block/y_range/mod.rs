#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub struct BlockYRange {
    pub min: i32,
    pub max: i32,
}

impl BlockYRange {
    pub const ZERO: Self = Self { min: 0, max: 0 };

    #[must_use]
    pub const fn new(initial: i32) -> Self {
        Self {
            min: initial,
            max: initial,
        }
    }

    #[must_use]
    pub const fn get_translated(self, rhs: i32) -> Self {
        Self {
            min: self.min + rhs,
            max: self.max + rhs,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_new() {
        let y_range = BlockYRange::new(3);

        assert_eq!(y_range, BlockYRange { min: 3, max: 3 });
    }

    #[test]
    fn test_get_translated() {
        let y_range = BlockYRange::new(3);
        let translated = y_range.get_translated(-2);

        assert_eq!(translated, BlockYRange::new(1));
    }
}
