use crate::math::Vec2;

pub const trait Translate {
    #[must_use]
    fn translated(self, offset: Vec2) -> Self;
}

impl<const N: usize> Translate for [Vec2; N] {
    fn translated(self, offset: Vec2) -> Self {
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
        let translated = list.translated(Vec2::new(3, 5));
        let expected = points![(4, 7), (6, 9), (8, 11)];

        assert_eq!(translated, expected);
    }
}
