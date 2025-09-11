use tetris_core::ColorId;
use tetris_core::game::{GameState, GameStatus};

use crate::Widget;
use crate::ui::UiConfig;

#[derive(Debug, Clone)]
pub struct BoardWidget;

impl<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> Widget<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, MAX_POINTS_C, DISPLAY_X, DISPLAY_Y>
    for BoardWidget
{
    fn should_render(
        &self,
        state: &GameState<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, MAX_POINTS_C>,
    ) -> bool {
        state.board.changed()
            || state.status.changed()
                && state.status.get() == GameStatus::Active
    }

    fn render(
        &self,
        buf: &mut [[ColorId; DISPLAY_X]; DISPLAY_Y],
        state: &GameState<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, MAX_POINTS_C>,
        config: &UiConfig,
    ) {
        let board = &state.board;
        let theme = &config.theme;
        let cube_size = config.board.cube_size;
        let position = config.board.position;

        for y in 0..BOARD_Y {
            let cube_y = y * cube_size;
            for x in 0..BOARD_X {
                let color = board[y][x].map_or(theme.background, theme.block);
                let cube_x = x * cube_size + position.x;
                for cube_row in 0..cube_size {
                    let row_y = cube_y + cube_row + position.y;
                    buf[row_y][cube_x..cube_x + cube_size].fill(color);
                }
            }
        }
    }
}
