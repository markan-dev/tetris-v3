use crate::core::Vec2I;
use crate::core::block::BlockRange;
use crate::prelude::Shape;
use crate::ui::UiBlock;
use crate::ui::renderer::Sprite;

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

impl Translate for BlockRange {
    fn translated(self, position: Vec2I) -> Self {
        Self {
            min: self.min + position,
            max: self.max + position,
        }
    }
}

impl Translate for Sprite {
    fn translated(self, position: Vec2I) -> Self {
        let pixels = self.pixels.translated(position);
        Self { pixels, ..self }
    }
}

impl Translate for Shape {
    fn translated(self, position: Vec2I) -> Self {
        let pixels = self.pixels.translated(position);
        Self { pixels, ..self }
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;
    use crate::core::block::BlockId;
    use crate::points;
    #[test]
    fn test_translated_list() {
        let list = points![(1, 2), (3, 4), (5, 6)];
        let translated = list.translated(Vec2I::new(3, 5));
        let expected = points![(4, 7), (6, 9), (8, 11)];

        assert_eq!(translated, expected);
    }

    #[test]
    fn test_translated_vec() {
        let list = points![(1, 2), (3, 4), (5, 6)].to_vec();
        let translated = list.translated(Vec2I::new(3, 5));
        let expected = points![(4, 7), (6, 9), (8, 11)].to_vec();

        assert_eq!(translated, expected);
    }

    #[test]
    fn test_translated_ui_block() {
        let ui_block =
            UiBlock::new(BlockId(2), points![(1, 2), (3, 4)], BlockRange::ZERO);
        let translated = ui_block.translated(Vec2I::new(1, 2));
        let expected =
            UiBlock::new(BlockId(2), points![(2, 4), (4, 6)], BlockRange::ZERO);

        assert_eq!(translated, expected);
    }

    #[test]
    fn test_translated_block_range() {
        let y_range = BlockRange::new(&points![(1, 2), (3, 4)]);
        let translated = y_range.translated(Vec2I::new(3, 2));

        assert_eq!(translated, BlockRange::new(&points![(4, 4), (6, 6)]));
    }

    #[test]
    fn test_translated_sprite() {
        panic!();
    }

    #[test]
    fn test_translated_shape() {
        panic!();
    }
}
