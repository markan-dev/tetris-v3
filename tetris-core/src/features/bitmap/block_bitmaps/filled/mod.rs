use crate::Vec2I;
use crate::block::BlockId;
use crate::const_for::const_for;
use crate::constants::ROTATION_COUNT;
use crate::features::bitmap::utils::block_offset;
use crate::features::bitmap::{Bitmap, PositionedBitmap};
use crate::features::block::BlockPoints;
use crate::ui::ColorId;

#[derive(Debug)]
pub struct FilledBlockBitmaps<const X: usize, const Y: usize, const N: usize> {
    blocks: [[PositionedBitmap<X, Y>; ROTATION_COUNT]; N],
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
        let mut blocks = [Self::EMPTY_BLOCKS; N];
        const_for!(i in 0..N => {
            const_for!(rotation in 0..ROTATION_COUNT => {
                let points = block_points.get(BlockId(i), rotation);
                let color_id = colors[i];
                let cube = cube_bitmap.copy().colorize(color_id);
                blocks[i][rotation] = Self::create_bitmap(points, &cube);
            });
        });
        Self { blocks }
    }

    const fn create_bitmap<const CUBE_SIZE: usize>(
        points: &[Vec2I],
        cube: &Bitmap<CUBE_SIZE>,
    ) -> PositionedBitmap<X, Y> {
        let offset = block_offset(points);
        let mut bitmap = Bitmap::EMPTY;
        const_for!(i in 0..points.len() => {
            let position = points[i].sub(offset).scaled(CUBE_SIZE as i16);
            bitmap = bitmap.insert(position, cube);
        });

        PositionedBitmap::new(bitmap, offset.scaled(CUBE_SIZE as i16))
    }

    #[must_use]
    pub const fn bitmap(
        &self,
        id: BlockId,
        rotation: usize,
    ) -> &PositionedBitmap<X, Y> {
        &self.blocks[id.0][rotation]
    }
}
