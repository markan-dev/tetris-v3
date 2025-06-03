mod translate;

pub use translate::*;

use super::Vec2I;
use crate::core::game::MAX_BLOCK_ROTATION;

#[macro_export]
macro_rules! points {
    ( $( ($x:expr, $y:expr) ),* ) => {
        [$( Vec2I::new($x, $y) ),*]
    };
}

#[must_use]
pub const fn rotate<const N: usize>(
    points: &[Vec2I; N],
    offset: Vec2I,
) -> [Vec2I; N] {
    let mut rotated = [Vec2I::ZERO; N];
    let mut i = 0;
    while i < N {
        rotated[i] = points[i].rotated(offset);
        i += 1;
    }
    rotated
}

#[must_use]
pub const fn next_rotation(initial_rotation: usize, left: bool) -> usize {
    if left {
        (initial_rotation + MAX_BLOCK_ROTATION - 1) % MAX_BLOCK_ROTATION
    } else {
        (initial_rotation + 1) % MAX_BLOCK_ROTATION
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn test_points() {
        let points = points![(1, 2), (3, 4), (5, 6)];

        let expected = [Vec2I::new(1, 2), Vec2I::new(3, 4), Vec2I::new(5, 6)];
        assert_eq!(points, expected);
    }

    #[test]
    fn test_rotate() {
        let rotated_points =
            rotate(&points![(1, 2), (3, 4), (5, 6)], Vec2I::new(0, 1));

        let expected = points![(-2, 2), (-4, 4), (-6, 6)];

        assert_eq!(rotated_points, expected);
    }
}
