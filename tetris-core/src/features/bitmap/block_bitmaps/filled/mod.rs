use crate::block::BlockId;
use crate::const_for::const_for;
use crate::constants::ROTATION_COUNT;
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
    pub const fn new<const S: usize>(
        block_points: &BlockPoints<S, N>,
        block_colors: &[ColorId; N],
        cube_size: usize,
    ) -> Self {
        let mut blocks = [Self::EMPTY_BLOCKS; N];
        const_for!(i in 0..N => {
            const_for!(rotation in 0..ROTATION_COUNT => {
                let points = block_points.get(BlockId(i), rotation);
                let color_id = block_colors[i];
                let (bitmap, offset) = Bitmap::<X, Y>::block(points, color_id);
                blocks[i][rotation] = PositionedBitmap::new(
                    bitmap.scaled(cube_size),
                    offset.scaled(cube_size as i16),
                );
            });
        });
        Self { blocks }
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
