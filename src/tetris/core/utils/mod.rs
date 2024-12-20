use super::{BlockYRange, Vector2I};

pub const fn create_points<const N: usize>(
    points: [(i32, i32); N],
) -> [Vector2I; N] {
    let mut result = [Vector2I::ZERO; N];
    let mut i = 0;
    while i < N {
        result[i] = Vector2I::from_tuple(points[i]);
        i += 1;
    }
    result
}

pub const fn get_rotated_points<const N: usize>(
    points: &[Vector2I; N],
    offset: &Vector2I,
) -> [Vector2I; N] {
    let mut rotated_points = [Vector2I::ZERO; N];
    let mut i = 0;
    while i < N {
        rotated_points[i] = points[i].get_rotated_clockwise(offset);
        i += 1;
    }
    rotated_points
}

pub const fn get_y_range(points: &[Vector2I]) -> BlockYRange {
    if points.is_empty() {
        return BlockYRange::ZERO;
    }
    let mut range = BlockYRange::new(points.first().unwrap().y);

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

pub fn get_translated_points<const N: usize>(
    points: [Vector2I; N],
    position: Vector2I,
) -> [Vector2I; N] {
    let mut translated_points = points;
    for point in &mut translated_points {
        *point += position
    }
    translated_points
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_create_points() {
        const POINTS: [Vector2I; 3] = create_points([(1, 2), (3, 4), (5, 6)]);

        let expected = [
            Vector2I::new(1, 2),
            Vector2I::new(3, 4),
            Vector2I::new(5, 6),
        ];
        assert_eq!(POINTS, expected);
    }

    #[test]
    fn test_get_rotated_points() {
        const ROTATED_POINTS: [Vector2I; 3] = get_rotated_points(
            &create_points([(1, 2), (3, 4), (5, 6)]),
            &Vector2I::new(0, 1),
        );

        let expected = create_points([(-2, 2), (-4, 4), (-6, 6)]);

        assert_eq!(ROTATED_POINTS, expected);
    }

    #[test]
    fn test_get_y_range() {
        const Y_RANGE: BlockYRange =
            get_y_range(&create_points([(1, 2), (3, 4), (5, 6)]));

        let expected = BlockYRange { min: 2, max: 6 };

        assert_eq!(Y_RANGE, expected);
    }

    #[test]
    fn test_get_translated_points() {
        let points: [Vector2I; 3] = create_points([(1, 2), (3, 4), (5, 6)]);
        let position = Vector2I::new(3, 5);
        let expected = create_points([(4, 7), (6, 9), (8, 11)]);

        assert_eq!(get_translated_points(points, position), expected);
    }
}
