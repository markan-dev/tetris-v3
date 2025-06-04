use crate::core::Vec2I;
use crate::ui::UiBlock;

pub trait Translate {
    #[must_use]
    fn translated(self, position: Vec2I) -> Self;
}

impl<const N: usize> Translate for [Vec2I; N] {
    fn translated(self, position: Vec2I) -> Self {
        self.map(|p| p + position)
    }
}

impl Translate for Vec<Vec2I> {
    fn translated(self, position: Vec2I) -> Self {
        self.into_iter().map(|p| p + position).collect()
    }
}

impl<const N: usize> Translate for UiBlock<N> {
    fn translated(self, position: Vec2I) -> Self {
        let points = self.points.translated(position);
        Self { points, ..self }
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;
    use crate::points;
    #[test]
    fn test_translate_list() {
        let list = points![(1, 2), (3, 4), (5, 6)];
        let translated = list.translated(Vec2I::new(3, 5));
        let expected = points![(4, 7), (6, 9), (8, 11)];

        assert_eq!(translated, expected);
    }

    #[test]
    fn test_translate_vec() {
        let list = points![(1, 2), (3, 4), (5, 6)].to_vec();
        let translated = list.translated(Vec2I::new(3, 5));
        let expected = points![(4, 7), (6, 9), (8, 11)].to_vec();

        assert_eq!(translated, expected);
    }
}
