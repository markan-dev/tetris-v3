use core::time::Duration;

use tetris_core::enumset::EnumSet;
use tetris_core::features::bitmap::block::FilledBlockBitmaps;
use tetris_core::features::bitmap::{
    DisplayBuf,
    PositionedBitmap,
    PositionedBitmapView,
};
use tetris_core::game::GameEvent;
use tetris_core::game::block::Block;
use tetris_core::game::state::GameState;
use tetris_core::math::Vec2I;
use tetris_core::ui::ColorId;

use crate::widget::stateful::StatefulWidget;

pub struct BlockWidget<'a, const BLOCK_C: usize, const CUBE_BMP_S: usize> {
    bitmaps: &'a FilledBlockBitmaps<CUBE_BMP_S, BLOCK_C>,
    board_pos: Vec2I,
    cube_size: i16,
    bg: ColorId,
    cache: Option<(Block, i16)>,
}

impl<'a, const BLOCK_C: usize, const CUBE_BMP_S: usize>
    BlockWidget<'a, BLOCK_C, CUBE_BMP_S>
{
    #[must_use]
    pub const fn new(
        bitmaps: &'a FilledBlockBitmaps<CUBE_BMP_S, BLOCK_C>,
        board_pos: Vec2I,
        cube_size: usize,
        bg: ColorId,
    ) -> Self {
        Self {
            bitmaps,
            board_pos,
            cube_size: cube_size as i16,
            bg,
            cache: None,
        }
    }

    fn block_bitmap(
        &self,
        state: &Block,
    ) -> PositionedBitmapView<'a, CUBE_BMP_S> {
        let bitmap_pos = self.board_pos + state.position.scaled(self.cube_size);
        let PositionedBitmap { bitmap, position } =
            self.bitmaps.get(state.id, state.rotation);
        let block_pos = bitmap_pos + *position;
        PositionedBitmapView::new(bitmap, block_pos)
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
    StatefulWidget<
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        BLOCK_CUBE_C,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
    > for BlockWidget<'_, BLOCK_C, CUBE_BMP_S>
{
    fn should_render(&self, events: &EnumSet<GameEvent>) -> bool {
        !events.is_disjoint(
            GameEvent::GeneratedBlock
                | GameEvent::HardDropped
                | GameEvent::SoftDropped
                | GameEvent::Moved
                | GameEvent::Rotated
                | GameEvent::Held
                | GameEvent::StatusChanged,
        )
    }

    fn render(
        &mut self,
        state: &GameState<
            BOARD_X,
            BOARD_Y,
            BLOCK_QUEUE_L,
            BLOCK_CUBE_C,
            MAX_POINTS_C,
        >,
        events: &EnumSet<GameEvent>,
        _delta: Duration,
        buf: &mut DisplayBuf<DISPLAY_X, DISPLAY_Y>,
    ) {
        if let Some((prev_block, hard_drop_distance)) = self.cache.take() {
            let PositionedBitmapView { bitmap, position } =
                self.block_bitmap(&prev_block);
            if !events
                .is_superset(GameEvent::SoftDropped | GameEvent::GeneratedBlock)
            {
                let colored = bitmap.cloned().colored(self.bg);
                buf.draw(&colored, position);
            }
            if events.contains(GameEvent::HardDropped)
                && !events.contains(GameEvent::LinesChanged)
            {
                let ghost_offset = hard_drop_distance * self.cube_size;
                let ghost_pos = position + Vec2I::new(0, ghost_offset);
                buf.draw(bitmap, ghost_pos);
            }
        }
        let cur_block = &state.block;
        let PositionedBitmapView { bitmap, position } =
            self.block_bitmap(cur_block);
        buf.draw(bitmap, position);
        self.cache = Some((cur_block.clone(), state.hard_drop_distance));
    }
}
