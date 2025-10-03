use tetris_core::app::game::state::{GameState, GameStateEvent};
use tetris_core::app::ui::ColorId;
use tetris_core::enumset::EnumSet;
use tetris_core::math::Vec2U;

use crate::ui::UiConfig;
use crate::widget::Widget;

#[derive(Debug, Clone)]
pub struct BoardWidget {
    pub position: Vec2U,
}

impl BoardWidget {
    #[must_use]
    pub const fn new(position: Vec2U) -> Self {
        Self { position }
    }
}

impl<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_CUBE_C: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
>
    Widget<
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        BLOCK_CUBE_C,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
    > for BoardWidget
{
    fn should_render(&self, state: &EnumSet<GameStateEvent>) -> bool {
        state.contains(GameStateEvent::LinesChanged)
    }

    fn render(
        &self,
        config: &UiConfig,
        buf: &mut [[ColorId; DISPLAY_X]; DISPLAY_Y],
        state: &GameState<
            BOARD_X,
            BOARD_Y,
            BLOCK_QUEUE_L,
            BLOCK_CUBE_C,
            MAX_POINTS_C,
        >,
    ) {
        let board = &state.board;
        let theme = &config.theme;
        let cube_size = config.board.cube_size;
        let board_pos = config.board.position;

        for (y, row) in board.iter().enumerate() {
            for (x, cube_color) in row.iter().enumerate() {
                let scaled = Vec2U::new(x, y).scaled(cube_size);
                let color = cube_color.map_or(theme.background, theme.block);
                let pos = scaled.translated(board_pos);
                let x_range = pos.x..pos.x + cube_size;
                for cube_row in 0..cube_size {
                    let y = pos.y + cube_row;
                    buf[y][x_range.clone()].fill(color);
                }
            }
        }
    }
}
