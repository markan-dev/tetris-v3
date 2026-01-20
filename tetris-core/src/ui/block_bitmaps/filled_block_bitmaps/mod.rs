use crate::block::{BlockId, BlockPoints};
use crate::const_for;
use crate::constants::ROTATION_C;
use crate::math::Point;
use crate::ui::bitmap::Bitmap;
use crate::ui::bitmap::options::FillType;
use crate::ui::bitmap::options::Location::At;
use crate::ui::block_bitmaps::BlockColors;

#[must_use]
pub const fn block_offset(points: &[Point]) -> Point {
    if points.is_empty() {
        return Point::ZERO;
    }
    let mut offset = Point::MAX;

    const_for!(i in 0..points.len() => {
        offset = offset.min(points[i]);
    });

    offset
}

#[derive(Debug, Clone)]
pub struct FilledBlockBitmaps<const BMP_S: usize, const BLOCK_C: usize> {
    bitmaps: [[(Bitmap<BMP_S>, Point); ROTATION_C]; BLOCK_C],
}

impl<const BMP_S: usize, const BLOCK_C: usize>
    FilledBlockBitmaps<BMP_S, BLOCK_C>
{
    const EMPTY_BLOCK: (Bitmap<BMP_S>, Point) = (Bitmap::EMPTY, Point::ZERO);
    const EMPTY_BLOCKS: [(Bitmap<BMP_S>, Point); ROTATION_C] =
        [Self::EMPTY_BLOCK; _];

    #[must_use]
    pub const fn new<const CUBE_S: usize, const BLOCK_S: usize>(
        block_points: &BlockPoints<BLOCK_S, BLOCK_C>,
        block_colors: &BlockColors<BLOCK_C>,
        cube_bitmap: &Bitmap<CUBE_S>,
    ) -> Self {
        let mut bitmaps = [Self::EMPTY_BLOCKS; _];
        const_for!(i in 0..BLOCK_C => {
            const_for!(rotation in 0..ROTATION_C => {
                let points = block_points.get(BlockId(i), rotation);
                let color = block_colors[BlockId(i)];
                let bitmap = cube_bitmap.cloned().filled(FillType::Fill(color));
                bitmaps[i][rotation] = Self::block_bitmap(points, &bitmap);
            });
        });
        Self { bitmaps }
    }

    #[must_use]
    const fn block_bitmap<const CUBE_S: usize>(
        points: &[Point],
        cube: &Bitmap<CUBE_S>,
    ) -> (Bitmap<BMP_S>, Point) {
        let offset = block_offset(points);
        let mut bitmap = Bitmap::new();
        const_for!(i in 0..points.len() => {
            let position = (points[i] - offset).scaled(CUBE_S);
            bitmap = bitmap.with(At(position), cube);
        });

        let offset = offset.scaled(CUBE_S);

        (bitmap, offset)
    }

    #[must_use]
    pub const fn get(
        &self,
        id: BlockId,
        rotation: usize,
    ) -> (&Bitmap<BMP_S>, Point) {
        let (bitmap, offset) = &self.bitmaps[id.0][rotation];
        (bitmap, *offset)
    }
}
