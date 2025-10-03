use tetris_core::app::game::block::BlockId;
use tetris_core::app::game::state::GameState;
use tetris_core::features::bitmap::DisplayBuf;
use tetris_core::math::{RectU, Vec2U};

use crate::ui::config::UiConfig;

pub fn board_widget<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_C: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
>(
    config: &UiConfig<BLOCK_C>,
    state: &GameState<
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        BLOCK_CUBE_C,
        MAX_POINTS_C,
    >,
    buf: &mut DisplayBuf<DISPLAY_X, DISPLAY_Y>,
) {
    let board = &state.board;
    let theme = &config.theme;
    let cube_size = config.board.cube_size;
    let board_pos = config.board.position;

    for (y, row) in board.iter().enumerate() {
        for (x, cube_color) in row.iter().enumerate() {
            let block_color = |id: BlockId| theme.block[id.0];
            let color = cube_color.map_or(theme.background, block_color);
            let scaled = Vec2U::new(x, y).scaled(cube_size);
            let position = scaled.translated(board_pos);
            let rect_size = Vec2U::from_scalar(cube_size);
            let rect = RectU::new(position, rect_size);
            buf.draw_rect(rect.as_rect_i(), color);
        }
    }
}
