use crate::core::Vec2I;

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
        let mut range = Self {
            min: points[0],
            max: points[0],
        };

        let mut i = 1;
        while i < points.len() {
            let point = points[i];
            if point.x > range.max.x {
                range.max.x = point.x;
            } else if point.x < range.min.x {
                range.min.x = point.x;
            }
            if point.y > range.max.y {
                range.max.y = point.y;
            } else if point.y < range.min.y {
                range.min.y = point.y;
            }
            i += 1;
        }
        range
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
