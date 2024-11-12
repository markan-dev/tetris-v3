use std::ops::Add;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct BlockYRange {
    pub min: i32,
    pub max: i32,
}

impl BlockYRange {
    pub const fn new(initial: i32) -> Self {
        Self {
            min: initial,
            max: initial,
        }
    }

    pub const fn get_translated(self, rhs: i32) -> Self {
        Self {
            min: self.min + rhs,
            max: self.max + rhs,
        }
    }

    pub const ZERO: Self = BlockYRange { min: 0, max: 0 };
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_new() {
        const Y_RANGE: BlockYRange = BlockYRange::new(3);

        assert_eq!(Y_RANGE, BlockYRange { min: 3, max: 3 });
    }

    #[test]
    fn test_get_translated() {
        const Y_RANGE: BlockYRange = BlockYRange::new(3);
        const TRANSLATED: BlockYRange = Y_RANGE.get_translated(-2);

        assert_eq!(TRANSLATED, BlockYRange::new(1));
    }
}
