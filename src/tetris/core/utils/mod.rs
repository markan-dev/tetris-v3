use super::vector2i::Vector2I;

#[macro_export]
macro_rules! points {
    ( $( ($x:expr, $y:expr) ),* ) => {
        [$( Vector2I::new($x, $y) ),*]
    };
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

#[must_use]
pub fn translate_vec(
    points: Vec<Vector2I>,
    position: Vector2I,
) -> Vec<Vector2I> {
    points.into_iter().map(|p| p + position).collect()
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn test_points() {
        let points = points![(1, 2), (3, 4), (5, 6)];

        let expected = [(1, 2).into(), (3, 4).into(), (5, 6).into()];
        assert_eq!(points, expected);
    }

    #[test]
    fn test_rotate() {
        let rotated_points =
            rotate(&points![(1, 2), (3, 4), (5, 6)], (0, 1).into());

        let expected = points![(-2, 2), (-4, 4), (-6, 6)];

        assert_eq!(rotated_points, expected);
    }

    #[test]
    fn test_translate() {
        let actual = points![(1, 2), (3, 4), (5, 6)];
        let position = (3, 5).into();
        let expected = points![(4, 7), (6, 9), (8, 11)];

        assert_eq!(translate(actual, position), expected);
    }

    #[test]
    fn test_translate_vec() {
        let actual = points![(1, 2), (3, 4), (5, 6)].to_vec();
        let position = (3, 5).into();
        let expected = points![(4, 7), (6, 9), (8, 11)].to_vec();

        assert_eq!(translate_vec(actual, position), expected);
    }
}
