use crate::math::Vec2I;

pub trait Translate {
    #[must_use]
    fn translated(self, position: Vec2I) -> Self;
}

impl<const N: usize> Translate for [Vec2I; N] {
    fn translated(self, position: Vec2I) -> Self {
        self.map(|p| p + position)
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
        let translated = list.translated(Vec2I::new(3, 5));
        let expected = points![(4, 7), (6, 9), (8, 11)];

        assert_eq!(translated, expected);
    }
}
