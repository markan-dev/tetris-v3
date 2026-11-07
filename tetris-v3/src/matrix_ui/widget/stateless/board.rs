use crate::core::block::BlockId;
use crate::core::math::Point;
use crate::matrix_ui::bitmap::layout::Layout;
use crate::matrix_ui::bitmap::{Bitmap, Glyph};
use crate::matrix_ui::color::BlockColors;
use crate::matrix_ui::widget::stateless::StatelessWidget;

pub struct BoardConfig {
    pub position: Point,
    pub cube_size: usize,
}

pub struct BoardWidget<
    'a,
    S,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_C: usize,
    const CUBE_BMP_S: usize,
> {
    get_buf: fn(&S) -> &[[Option<BlockId>; BOARD_X]; BOARD_Y],
    position: Point,
    block_colors: &'a BlockColors<BLOCK_C>,
    cube_glyph: &'a Glyph<CUBE_BMP_S>,
}

impl<
    'a,
    S,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_C: usize,
    const CUBE_BMP_S: usize,
> BoardWidget<'a, S, BOARD_X, BOARD_Y, BLOCK_C, CUBE_BMP_S>
{
    #[must_use]
    pub const fn new(
        get_buf: fn(&S) -> &[[Option<BlockId>; BOARD_X]; BOARD_Y],
        position: Point,
        block_colors: &'a BlockColors<BLOCK_C>,
        cube_glyph: &'a Glyph<CUBE_BMP_S>,
    ) -> Self {
        Self {
            get_buf,
            position,
            block_colors,
            cube_glyph,
        }
    }
}

impl<
    S,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_C: usize,
    const CUBE_BMP_S: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> StatelessWidget<DISPLAY_X, DISPLAY_Y>
    for BoardWidget<'_, S, BOARD_X, BOARD_Y, BLOCK_C, CUBE_BMP_S>
{
    type GameState = S;

    fn render(
        &self,
        display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>,
        state: &Self::GameState,
    ) {
        let buf = (self.get_buf)(state);
        for (y, row) in buf.iter().enumerate() {
            for (x, cube_color) in row.iter().enumerate() {
                if let Some(color) = cube_color {
                    let offset = Point::new(x as i32, y as i32);
                    let position = self.position + offset.scaled(CUBE_BMP_S);
                    let block_color = self.block_colors[*color];
                    let layout = Layout::at(position);

                    display.draw_glyph(layout, self.cube_glyph, block_color);
                }
            }
        }
    }
}
