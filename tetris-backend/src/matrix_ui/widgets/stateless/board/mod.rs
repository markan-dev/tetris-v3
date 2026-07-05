use tetris_core::block::BlockId;
use tetris_core::math::Point;
use tetris_core::ui::BlockColors;
use tetris_core::ui::bitmap::layout::Layout;
use tetris_core::ui::bitmap::{Bitmap, Glyph};

use crate::game::GameState;
use crate::matrix_ui::widgets::stateless::StatelessWidget;

pub struct BoardConfig {
    pub position: Point,
    pub cube_size: usize,
}

pub struct BoardWidget<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const BLOCK_C: usize,
    const CUBE_BMP_S: usize,
> {
    position: Point,
    block_colors: &'a BlockColors<BLOCK_C>,
    cube_glyph: &'a Glyph<CUBE_BMP_S>,
}

impl<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const BLOCK_C: usize,
    const CUBE_BMP_S: usize,
>
    BoardWidget<
        'a,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        BLOCK_C,
        CUBE_BMP_S,
    >
{
    #[must_use]
    pub const fn new(
        position: Point,
        block_colors: &'a BlockColors<BLOCK_C>,
        cube_glyph: &'a Glyph<CUBE_BMP_S>,
    ) -> Self {
        Self {
            position,
            block_colors,
            cube_glyph,
        }
    }
}

impl<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const BLOCK_C: usize,
    const CUBE_BMP_S: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> StatelessWidget<DISPLAY_X, DISPLAY_Y>
    for BoardWidget<
        '_,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        BLOCK_C,
        CUBE_BMP_S,
    >
{
    type GameState =
        GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>;

    fn render(
        &self,
        display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>,
        state: &Self::GameState,
    ) {
        let block_color = |id: BlockId| self.block_colors[id];

        for (y, row) in state.board_buf.iter().enumerate() {
            for (x, cube_color) in row.iter().enumerate() {
                if let Some(color) = cube_color {
                    let scaled =
                        Point::new(x as i32, y as i32).scaled(CUBE_BMP_S);
                    let position = self.position + scaled;
                    let block_color = block_color(*color);

                    display.draw_glyph(
                        Layout::fixed(position),
                        self.cube_glyph,
                        block_color,
                    );
                }
            }
        }
    }
}
