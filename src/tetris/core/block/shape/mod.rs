use crate::tetris::core::vector2i::Vector2I;

#[derive(Debug, PartialEq, Eq)]
pub struct BlockShape<const S: usize> {
    pub points: [Vector2I; S],
    pub rotation_offset: Vector2I,
}

impl<const S: usize> BlockShape<S> {
    #[must_use]
    pub const fn new(
        points: [Vector2I; S],
        rotation_offset: Option<Vector2I>,
    ) -> Self {
        Self {
            points,
            rotation_offset: match rotation_offset {
                Some(offset) => offset,
                None => Vector2I::ZERO,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;
    use crate::tetris::core::utils::create_points;

    #[test]
    fn test_new() {
        let points = create_points([(1, 2), (3, 4)]);
        let rotation_offset = Vector2I::new(0, 1);
        let shape = BlockShape::new(points, Some(rotation_offset));

        let expected = BlockShape {
            points,
            rotation_offset,
        };

        assert_eq!(shape, expected);
    }
}
