use crate::constants::ROTATION_C;
use crate::game::block::{BlockId, BlockPoints};
use crate::math::Vec2I;
use crate::range_for;
use crate::ui::bitmap::options::FillType;
use crate::ui::bitmap::options::Location::At;
use crate::ui::bitmap::utils::block_offset;
use crate::ui::bitmap::{Bitmap, PositionedBitmap};
use crate::ui::block_bitmaps::BlockColors;

#[derive(Debug, Clone)]
pub struct FilledBlockBitmaps<const BMP_S: usize, const BLOCK_C: usize> {
    bitmaps: [[PositionedBitmap<BMP_S>; ROTATION_C]; BLOCK_C],
}

impl<const BMP_S: usize, const BLOCK_C: usize>
    FilledBlockBitmaps<BMP_S, BLOCK_C>
{
    const EMPTY_BLOCKS: [PositionedBitmap<BMP_S>; ROTATION_C] =
        [PositionedBitmap::EMPTY; _];

    #[must_use]
    pub const fn new<const CUBE_S: usize, const BLOCK_S: usize>(
        block_points: &BlockPoints<BLOCK_S, BLOCK_C>,
        block_colors: &BlockColors<BLOCK_C>,
        cube_bitmap: &Bitmap<CUBE_S>,
    ) -> Self {
        let mut bitmaps = [Self::EMPTY_BLOCKS; _];
        range_for!(i in 0..BLOCK_C => {
            range_for!(rotation in 0..ROTATION_C => {
                let points = block_points.get(BlockId(i), rotation);
                let color = block_colors.get(BlockId(i));
                let bitmap = cube_bitmap.cloned().filled(FillType::Fill(color));
                bitmaps[i][rotation] = Self::block_bitmap(points, &bitmap);
            });
        });
        Self { bitmaps }
    }

    #[must_use]
    const fn block_bitmap<const CUBE_S: usize>(
        points: &[Vec2I],
        cube: &Bitmap<CUBE_S>,
    ) -> PositionedBitmap<BMP_S> {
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
    ) -> &PositionedBitmap<BMP_S> {
        &self.bitmaps[id.0][rotation]
    }
}
