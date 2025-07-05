use crate::block::BlockId;
use crate::constants::ROTATION_C;
use crate::features::bitmap::options::Location::At;
use crate::features::bitmap::utils::block_offset;
use crate::features::bitmap::{Bitmap, PositionedBitmap};
use crate::features::block::BlockPoints;
use crate::ui::ColorId;
use crate::{Vec2I, range_for};

#[derive(Debug, Clone)]
pub struct FilledBlockBitmaps<const BMP_S: usize, const BMP_C: usize> {
    bitmaps: [[PositionedBitmap<BMP_S>; ROTATION_C]; BMP_C],
}

impl<const BMP_S: usize, const BMP_C: usize> FilledBlockBitmaps<BMP_S, BMP_C> {
    const EMPTY_BLOCKS: [PositionedBitmap<BMP_S>; ROTATION_C] =
        [PositionedBitmap::EMPTY; ROTATION_C];

    #[must_use]
    pub const fn new<const CUBE_BMP_S: usize, const BLOCK_S: usize>(
        block_points: &BlockPoints<BLOCK_S, BMP_C>,
        colors: &[ColorId; BMP_C],
        cube_bitmap: &Bitmap<CUBE_BMP_S>,
    ) -> Self {
        let mut bitmaps = [Self::EMPTY_BLOCKS; BMP_C];
        range_for!(i in 0..BMP_C => {
            range_for!(rotation in 0..ROTATION_C => {
                let points = block_points.get(BlockId(i), rotation);
                let mut cube = cube_bitmap.copied();
                cube.colorize(colors[i]);
                bitmaps[i][rotation] = Self::block_bitmap(points, &cube);
            });
        });
        Self { bitmaps }
    }

    const fn block_bitmap<const CUBE_BMP_S: usize>(
        points: &[Vec2I],
        cube: &Bitmap<CUBE_BMP_S>,
    ) -> PositionedBitmap<BMP_S> {
        let offset = block_offset(points);
        let mut bitmap = Bitmap::new();
        range_for!(i in 0..points.len() => {
            let position = points[i].sub(offset).scaled(CUBE_BMP_S as i16);
            bitmap.draw(At(position), cube);
        });

        let position = offset.scaled(CUBE_BMP_S as i16);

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
