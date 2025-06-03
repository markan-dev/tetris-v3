#[allow(unused_imports)]
use crate::core::Vec2I;

#[macro_export]
macro_rules! points {
    ( $( ($x:expr, $y:expr) ),* ) => {
        [$( Vec2I::new($x, $y) ),*]
    };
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
}
