use tetris_core::enumset::EnumSet;
use tetris_core::features::bitmap::DisplayBuf;
use tetris_core::game::GameEvent;
use tetris_core::game::block::BlockId;
use tetris_core::game::state::GameState;
use tetris_core::math::{RectI, Vec2I, Vec2U};
use tetris_core::ui::ColorId;

use crate::widget::stateless::StatelessWidget;

pub struct BoardWidget<'a, const BLOCK_C: usize> {
    cube_size: usize,
    position: Vec2I,
    block_colors: &'a [ColorId; BLOCK_C],
    bg: ColorId,
}

impl<'a, const BLOCK_C: usize> BoardWidget<'a, BLOCK_C> {
    #[must_use]
    pub const fn new(
        cube_size: usize,
        position: Vec2I,
        block_colors: &'a [ColorId; BLOCK_C],
        bg: ColorId,
    ) -> Self {
        Self {
            cube_size,
            position,
            block_colors,
            bg,
        }
    }
}

impl<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_C: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
>
    StatelessWidget<
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
    > for BoardWidget<'_, BLOCK_C>
{
    fn should_render(&self, events: &EnumSet<GameEvent>) -> bool {
        !events.is_disjoint(GameEvent::LinesChanged | GameEvent::StatusChanged)
    }

    fn render(
        &self,
        state: &GameState<
            BOARD_X,
            BOARD_Y,
            BLOCK_CUBE_C,
            BLOCK_QUEUE_L,
            MAX_POINTS_C,
        >,
        buf: &mut DisplayBuf<DISPLAY_X, DISPLAY_Y>,
    ) {
        for (y, row) in state.board.iter().enumerate() {
            for (x, cube_color) in row.iter().enumerate() {
                let color = cube_color
                    .map_or(self.bg, |id: BlockId| self.block_colors[id.0]);
                let position = self.position
                    + Vec2U::new(x, y).as_vec2i().scaled(self.cube_size as i16);
                let size = Vec2U::from_scalar(self.cube_size);
                let cube = RectI::new(position, size);
                buf.draw_rect(cube, color);
            }
        }
    }
}
