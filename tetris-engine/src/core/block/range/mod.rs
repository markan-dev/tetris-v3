use crate::core::Vec2I;
use crate::core::utils::{RangeUsize, max_i16, min_i16};

#[derive(Debug, Default, PartialEq, Eq, Clone)]
pub struct BlockRange {
    pub min: Vec2I,
    pub max: Vec2I,
}

impl BlockRange {
    pub const ZERO: Self = Self {
        min: Vec2I::ZERO,
        max: Vec2I::ZERO,
    };

    #[must_use]
    pub const fn new(points: &[Vec2I]) -> Self {
        if points.is_empty() {
            return Self::ZERO;
        }
        let mut min = points[0];
        let mut max = min;

        let mut range = RangeUsize(0, points.len());
        while let Some(i) = range.next() {
            min.x = min_i16(min.x, points[i].x);
            max.x = max_i16(max.x, points[i].x);
            min.y = min_i16(min.y, points[i].y);
            max.y = max_i16(max.y, points[i].y);
        }
        Self { min, max }
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;
    use crate::points;

    #[test]
    fn test_new() {
        let y_range = BlockRange::new(&points![(5, 1), (7, 2), (0, 4)]);

        assert_eq!(
            y_range,
            BlockRange {
                min: Vec2I::new(0, 1),
                max: Vec2I::new(7, 4)
            }
        );
    }
}
