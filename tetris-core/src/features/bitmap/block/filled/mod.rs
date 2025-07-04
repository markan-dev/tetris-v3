use crate::block::BlockId;
use crate::constants::ROTATION_COUNT;
use crate::features::bitmap::options::Location::At;
use crate::features::bitmap::utils::block_offset;
use crate::features::bitmap::{Bitmap, PositionedBitmap};
use crate::features::block::BlockPoints;
use crate::ui::ColorId;
use crate::{Vec2I, range_for};

#[derive(Debug, Clone)]
pub struct FilledBlockBitmaps<const X: usize, const Y: usize, const N: usize> {
    bitmaps: [[PositionedBitmap<X, Y>; ROTATION_COUNT]; N],
}

impl<const X: usize, const Y: usize, const N: usize>
    FilledBlockBitmaps<X, Y, N>
{
    const EMPTY_BLOCKS: [PositionedBitmap<X, Y>; ROTATION_COUNT] =
        [PositionedBitmap::EMPTY; ROTATION_COUNT];

    #[must_use]
    pub const fn new<const CUBE_SIZE: usize, const S: usize>(
        block_points: &BlockPoints<S, N>,
        colors: &[ColorId; N],
        cube_bitmap: &Bitmap<CUBE_SIZE>,
    ) -> Self {
        let mut bitmaps = [Self::EMPTY_BLOCKS; N];
        range_for!(i in 0..N => {
            range_for!(rotation in 0..ROTATION_COUNT => {
                let points = block_points.get(BlockId(i), rotation);
                let mut cube = cube_bitmap.copied();
                cube.colorize(colors[i]);
                bitmaps[i][rotation] = Self::block_bitmap(points, &cube);
            });
        });
        Self { bitmaps }
    }

    const fn block_bitmap<const CUBE_SIZE: usize>(
        points: &[Vec2I],
        cube: &Bitmap<CUBE_SIZE>,
    ) -> PositionedBitmap<X, Y> {
        let offset = block_offset(points);
        let mut bitmap = Bitmap::new();
        range_for!(i in 0..points.len() => {
            let position = points[i].sub(offset).scaled(CUBE_SIZE as i16);
            bitmap.draw(At(position), cube);
        });

        let position = offset.scaled(CUBE_SIZE as i16);

        PositionedBitmap::new(bitmap, position)
    }

    #[must_use]
    pub const fn get(
        &self,
        id: BlockId,
        rotation: usize,
    ) -> &PositionedBitmap<X, Y> {
        &self.bitmaps[id.0][rotation]
    }
}
