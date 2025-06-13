use crate::core::Vec2I;
use crate::core::block::BlockRange;
use crate::ui::{
    Bitmap,
    UiBlock,
};

pub trait Translate {
    #[must_use]
    fn translated(self, position: Vec2I) -> Self;
}

impl<const N: usize> Translate for [Vec2I; N] {
    fn translated(self, position: Vec2I) -> Self {
        self.map(|p| p + position)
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

impl<const X: usize, const Y: usize> Translate for Bitmap<X, Y> {
    fn translated(self, position: Vec2I) -> Self {
        Self { position, ..self }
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
        let sprite = Bitmap::new([[]], Vec2I::ZERO);
        let translated = sprite.translated(Vec2I::new(1, 2));

        assert_eq!(translated.position, Vec2I::new(1, 2));
    }
}
