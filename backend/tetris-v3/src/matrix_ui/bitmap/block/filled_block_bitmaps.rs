use const_for::const_for;

use crate::core::block::{BlockId, BlockPoints, ROTATION_C};
use crate::core::math::Point;
use crate::matrix_ui::bitmap::layout::Layout;
use crate::matrix_ui::bitmap::{Bitmap, BlockBitmaps, Glyph};
use crate::matrix_ui::color::{BlockColors, Color};

#[must_use]
pub const fn block_offset(points: &[Point]) -> Point {
    if points.is_empty() {
        return Point::ZERO;
    }
    let mut offset = Point::new(i32::MAX, i32::MAX);

    const_for!(i in 0..points.len() => {
        offset = offset.min(points[i]);
    });

    if offset == Point::new(i32::MAX, i32::MAX) {
        Point::ZERO
    } else {
        offset
    }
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
        cube_glyph: &Glyph<CUBE_S>,
    ) -> Self {
        let mut bitmaps = [Self::EMPTY_BLOCKS; _];
        const_for!(i in 0..BLOCK_C => {
            const_for!(rotation in 0..ROTATION_C => {
                let points = block_points.get(BlockId(i), rotation);
                let color = block_colors[BlockId(i)];
                bitmaps[i][rotation] =
                    Self::block_bitmap(points, cube_glyph, color);
            });
        });
        Self { bitmaps }
    }

    #[must_use]
    const fn block_bitmap<const CUBE_S: usize>(
        points: &[Point],
        cube_glyph: &Glyph<CUBE_S>,
        color: Color,
    ) -> (Bitmap<BMP_S>, Point) {
        let offset = block_offset(points).scaled(CUBE_S);
        let mut block_bmp = Bitmap::new();
        const_for!(i in 0..points.len() => {
            let position = points[i].scaled(CUBE_S) - offset;
            block_bmp.draw_glyph(Layout::at(position), cube_glyph, color);
        });

        (block_bmp, offset)
    }
}

const impl<const S: usize, const C: usize> BlockBitmaps<S>
    for FilledBlockBitmaps<S, C>
{
    fn get(&self, id: BlockId, rotation: usize) -> (&Bitmap<S>, Point) {
        let (bitmap, offset) = &self.bitmaps[id.0][rotation];
        (bitmap, *offset)
    }
}
