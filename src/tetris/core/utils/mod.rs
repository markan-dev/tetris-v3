use super::vector2i::Vector2I;

#[must_use]
pub const fn points<const N: usize>(points: [(i32, i32); N]) -> [Vector2I; N] {
    let mut result = [Vector2I::ZERO; N];
    let mut i = 0;
    while i < N {
        result[i] = Vector2I::from_tuple(points[i]);
        i += 1;
    }
    result
}

#[must_use]
pub const fn rotate<const N: usize>(
    points: &[Vector2I; N],
    offset: Vector2I,
) -> [Vector2I; N] {
    let mut rotated = [Vector2I::ZERO; N];
    let mut i = 0;
    while i < N {
        rotated[i] = points[i].rotated(offset);
        i += 1;
    }
    rotated
}

#[must_use]
pub fn translate<const N: usize>(
    points: [Vector2I; N],
    position: Vector2I,
) -> [Vector2I; N] {
    points.map(|p| p + position)
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn test_points() {
        let points = points([(1, 2), (3, 4), (5, 6)]);

        let expected = [(1, 2).into(), (3, 4).into(), (5, 6).into()];
        assert_eq!(points, expected);
    }

    #[test]
    fn test_rotate() {
        let rotated_points =
            rotate(&points([(1, 2), (3, 4), (5, 6)]), (0, 1).into());

        let expected = points([(-2, 2), (-4, 4), (-6, 6)]);

        assert_eq!(rotated_points, expected);
    }

    #[test]
    fn test_translate() {
        let actual: [Vector2I; 3] = points([(1, 2), (3, 4), (5, 6)]);
        let position = (3, 5).into();
        let expected = points([(4, 7), (6, 9), (8, 11)]);

        assert_eq!(translate(actual, position), expected);
    }
}
