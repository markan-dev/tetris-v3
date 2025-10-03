use tetris_core::app::game::state::GameState;
use tetris_core::features::bitmap::block::{
    BlockOutlineBitmaps,
    FilledBlockBitmaps,
};
use tetris_core::features::bitmap::{DisplayBuf, PositionedBitmap};
use tetris_core::math::Vec2I;

use crate::ui::config::UiConfig;

pub const fn create_block_gen_widget<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_C: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
    const BLOCK_BMP_S: usize,
>(
    filled_bitmaps: &'a FilledBlockBitmaps<BLOCK_BMP_S, BLOCK_C>,
    outline_bitmaps: &'a BlockOutlineBitmaps<BLOCK_BMP_S, BLOCK_C>,
) -> impl Fn(
    &UiConfig<BLOCK_C>,
    &GameState<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, BLOCK_CUBE_C, MAX_POINTS_C>,
    &mut DisplayBuf<DISPLAY_X, DISPLAY_Y>,
) {
    move |config: &UiConfig<BLOCK_C>,
          state: &GameState<
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        BLOCK_CUBE_C,
        MAX_POINTS_C,
    >,
          buf: &mut DisplayBuf<DISPLAY_X, DISPLAY_Y>| {
        let cube_size = config.board.cube_size as i16;
        let block = &state.block;
        let board_pos = config.board.position;
        let scaled = state.block.position.scaled(cube_size);
        let block_offset = (board_pos.as_vec2i() + scaled).as_vec2u();
        let PositionedBitmap { bitmap, position } =
            filled_bitmaps.get(block.id, block.rotation);
        let block_pos = *position + block_offset.as_vec2i();
        buf.draw(bitmap, block_pos);
        let ghost_bmp = outline_bitmaps.get(block.id, block.rotation);
        let ghost_offset = Vec2I::new(0, i16::from(block.ghost_offset));
        let ghost_pos = block_pos + ghost_offset.scaled(cube_size);
        buf.draw(ghost_bmp, ghost_pos);
    }
}
