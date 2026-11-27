#[macro_export]
macro_rules! points {
    ( $( ($x:expr, $y:expr) ),* $(,)? ) => {
        [$( $crate::core::math::Point::new($x, $y) ),*]
    };
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use crate::core::math::Point;

    #[test]
    fn test_points() {
        let points = points![(1, 2), (3, 4), (5, 6)];

        let expected = [Point::new(1, 2), Point::new(3, 4), Point::new(5, 6)];
        assert_eq!(points, expected);
    }
}
