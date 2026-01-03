use tetris_core::features::bitmap::Bitmap;
use tetris_core::features::bitmap::options::{Alignment, FillType, Location};
use tetris_core::features::bitmap::utils::block_offset;
use tetris_core::game::block::{BlockId, BlockPoints};
use tetris_core::ui::ColorId;

use crate::widget::block_renderer::BlockRenderer;

#[derive(Clone, Debug)]
pub struct CenteredBlockRendererImpl<
    'a,
    const CUBE_C: usize,
    const BLOCK_C: usize,
> {
    block_points: &'a BlockPoints<CUBE_C, BLOCK_C>,
    block_colors: &'a [ColorId; BLOCK_C],
    cube_size: usize,
    bg: ColorId,
}

impl<'a, const CUBE_C: usize, const BLOCK_C: usize>
    CenteredBlockRendererImpl<'a, CUBE_C, BLOCK_C>
{
    #[must_use]
    pub const fn new(
        block_points: &'a BlockPoints<CUBE_C, BLOCK_C>,
        block_colors: &'a [ColorId; BLOCK_C],
        cube_size: usize,
        bg: ColorId,
    ) -> Self {
        Self {
            block_points,
            block_colors,
            cube_size,
            bg,
        }
    }
}

impl<
    const CUBE_C: usize,
    const BLOCK_C: usize,
    const BMP_X: usize,
    const BMP_Y: usize,
> BlockRenderer<BMP_X, BMP_Y>
    for CenteredBlockRendererImpl<'_, CUBE_C, BLOCK_C>
{
    fn render(&self, id: BlockId) -> Bitmap<BMP_X, BMP_Y> {
        let points = self.block_points.get(id, 0);
        let mut buf = [[None; BMP_X]; BMP_Y];
        let offset = block_offset(points);
        let bitmap_points = points.map(|p| (p - offset).as_vec2u());
        let color = self.block_colors[id.0];
        for point in bitmap_points {
            buf[point.y][point.x] = Some(color);
        }
        let block =
            Bitmap::from_buf(buf).scaled::<BMP_X, BMP_Y>(self.cube_size);
        Bitmap::new()
            .with(Location::Align(Alignment::Center), &block)
            .filled(FillType::Fill(self.bg))
    }
}
