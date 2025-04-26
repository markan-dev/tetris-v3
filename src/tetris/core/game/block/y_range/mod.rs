use crate::core::Vector2I;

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
    pub const fn from_points(points: &[Vector2I]) -> Self {
        if points.is_empty() {
            return Self::ZERO;
        }
        let mut range = Self::new(points.first().unwrap().y);

        let mut i = 1;
        while i < points.len() {
            let y = points[i].y;
            if y > range.max {
                range.max = y;
            } else if y < range.min {
                range.min = y;
            }
            i += 1;
        }
        range
    }

    #[must_use]
    pub const fn translated(self, rhs: i32) -> Self {
        Self {
            min: self.min + rhs,
            max: self.max + rhs,
        }
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;
    use crate::core::utils::points;

    #[test]
    fn test_new() {
        let y_range = BlockYRange::new(3);

        assert_eq!(y_range, BlockYRange { min: 3, max: 3 });
    }

    #[test]
    fn test_from_points() {
        const Y_RANGE: BlockYRange =
            BlockYRange::from_points(&points([(1, 2), (3, 4), (5, 6)]));

        let expected = BlockYRange { min: 2, max: 6 };

        assert_eq!(Y_RANGE, expected);
    }

    #[test]
    fn test_get_translated() {
        let y_range = BlockYRange::new(3);
        let translated = y_range.translated(-2);

        assert_eq!(translated, BlockYRange::new(1));
    }
}
