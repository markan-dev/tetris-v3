use crate::app::game::block::{BlockId, BlockPoints};
use crate::app::ui::ColorId;
use crate::constants::ROTATION_C;
use crate::features::bitmap::options::Location::At;
use crate::features::bitmap::utils::block_offset;
use crate::features::bitmap::{Bitmap, PositionedBitmap};
use crate::math::Vec2I;
use crate::range_for;

#[derive(Debug, Clone)]
pub struct FilledBlockBitmaps<const S: usize, const C: usize> {
    bitmaps: [[PositionedBitmap<S>; ROTATION_C]; C],
}

impl<const S: usize, const C: usize> FilledBlockBitmaps<S, C> {
    const EMPTY_BLOCKS: [PositionedBitmap<S>; ROTATION_C] =
        [PositionedBitmap::EMPTY; _];

    #[must_use]
    pub const fn new<const CUBE_S: usize, const BLOCK_S: usize>(
        block_points: &BlockPoints<BLOCK_S, C>,
        colors: &[ColorId; C],
        cube_bitmap: &Bitmap<CUBE_S>,
    ) -> Self {
        let mut bitmaps = [Self::EMPTY_BLOCKS; _];
        range_for!(i in 0..C => {
            range_for!(rotation in 0..ROTATION_C => {
                let points = block_points.get(BlockId(i), rotation);
                let cube_bitmap = cube_bitmap.cloned().colored(colors[i]);
                bitmaps[i][rotation] = Self::block_bitmap(points, &cube_bitmap);
            });
        });
        Self { bitmaps }
    }

    const fn block_bitmap<const CUBE_S: usize>(
        points: &[Vec2I],
        cube: &Bitmap<CUBE_S>,
    ) -> PositionedBitmap<S> {
        let offset = block_offset(points);
        let mut bitmap = Bitmap::new();
        range_for!(i in 0..points.len() => {
            let position = points[i].sub(offset).scaled(CUBE_S as i16);
            bitmap = bitmap.with(At(position), cube);
        });

        let position = offset.scaled(CUBE_S as i16);

        PositionedBitmap::new(bitmap, position)
    }

    #[must_use]
    pub const fn get(
        &self,
        id: BlockId,
        rotation: usize,
    ) -> &PositionedBitmap<S> {
        &self.bitmaps[id.0][rotation]
    }
}
