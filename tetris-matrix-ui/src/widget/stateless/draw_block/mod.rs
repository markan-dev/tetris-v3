use tetris_core::app::game::GameEvent;
use tetris_core::app::game::state::GameState;
use tetris_core::enumset::EnumSet;
use tetris_core::features::bitmap::block::FilledBlockBitmaps;
use tetris_core::features::bitmap::{DisplayBuf, PositionedBitmap};
use tetris_core::math::Vec2I;

use crate::widget::stateless::StatelessWidget;

pub struct DrawBlockWidget<'a, const BLOCK_C: usize, const BMP_S: usize> {
    bitmaps: &'a FilledBlockBitmaps<BMP_S, BLOCK_C>,
    board_position: Vec2I,
    cube_size: i16,
}

impl<'a, const BLOCK_C: usize, const BMP_S: usize>
    DrawBlockWidget<'a, BLOCK_C, BMP_S>
{
    #[must_use]
    pub const fn new(
        bitmaps: &'a FilledBlockBitmaps<BMP_S, BLOCK_C>,
        board_position: Vec2I,
        cube_size: usize,
    ) -> Self {
        Self {
            bitmaps,
            board_position,
            cube_size: cube_size as i16,
        }
    }
}

impl<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_C: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
    const CUBE_BMP_S: usize,
>
    StatelessWidget<
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        BLOCK_CUBE_C,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
    > for DrawBlockWidget<'_, BLOCK_C, CUBE_BMP_S>
{
    fn should_render(&self, events: &EnumSet<GameEvent>) -> bool {
        !(*events & GameEvent::GeneratedBlock
            | GameEvent::HardDropped
            | GameEvent::SoftDropped
            | GameEvent::Moved
            | GameEvent::Rotated
            | GameEvent::Held)
            .is_empty()
    }

    fn render(
        &self,
        state: &GameState<
            BOARD_X,
            BOARD_Y,
            BLOCK_QUEUE_L,
            BLOCK_CUBE_C,
            MAX_POINTS_C,
        >,
        buf: &mut DisplayBuf<DISPLAY_X, DISPLAY_Y>,
    ) {
        let cube_size = self.cube_size;
        let block = &state.block;
        let board_pos = self.board_position;
        let bitmap_pos = board_pos + block.position.scaled(cube_size);
        let PositionedBitmap { bitmap, position } =
            self.bitmaps.get(block.id, block.rotation);
        let block_pos = bitmap_pos + *position;
        buf.draw(bitmap, block_pos);
    }
}
