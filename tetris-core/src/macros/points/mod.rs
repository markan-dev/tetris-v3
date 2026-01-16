#[macro_export]
macro_rules! points {
    ( $( ($x:expr, $y:expr) ),* $(,)? ) => {
        [$( $crate::math::Vec2::new($x, $y) ),*]
    };
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use crate::math::Vec2;

    #[test]
    fn test_points() {
        let points = points![(1, 2), (3, 4), (5, 6)];

        let expected = [Vec2::new(1, 2), Vec2::new(3, 4), Vec2::new(5, 6)];
        assert_eq!(points, expected);
    }
}
