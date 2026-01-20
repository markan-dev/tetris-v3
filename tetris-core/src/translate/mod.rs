use crate::math::Point;

pub const trait Translate {
    #[must_use]
    fn translated(self, offset: Point) -> Self;
}

impl<const N: usize> Translate for [Point; N] {
    fn translated(self, offset: Point) -> Self {
        self.map(|p| p + offset)
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;
    use crate::points;
    #[test]
    fn test_translated() {
        let list = points![(1, 2), (3, 4), (5, 6)];
        let translated = list.translated(Point::new(3, 5));
        let expected = points![(4, 7), (6, 9), (8, 11)];

        assert_eq!(translated, expected);
    }
}
