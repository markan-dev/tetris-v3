use core::time::Duration;

use tetris_core::block::Block;
use tetris_core::enumset::EnumSet;
use tetris_core::game::GameEvent;
use tetris_core::math::Vec2;
use tetris_core::ui::bitmap::{Bitmap, PositionedBitmap};
use tetris_core::ui::block_bitmaps::FilledBlockBitmaps;
use tetris_core::ui::{ColorId, DisplayBuf};

use crate::game::GameState;
use crate::ui::widgets::stateful::StatefulWidget;

pub struct BlockWidget<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const BMP_S: usize,
    const BMP_C: usize,
> {
    bitmaps: &'a FilledBlockBitmaps<BMP_S, BMP_C>,
    board_pos: Vec2,
    cube_size: usize,
    bg: ColorId,
    cache: Option<(Block, i32)>,
}

impl<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const BMP_S: usize,
    const BMP_C: usize,
>
    BlockWidget<
        'a,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        BMP_S,
        BMP_C,
    >
{
    #[must_use]
    pub const fn new(
        bitmaps: &'a FilledBlockBitmaps<BMP_S, BMP_C>,
        board_pos: Vec2,
        cube_size: usize,
        bg: ColorId,
    ) -> Self {
        Self {
            bitmaps,
            board_pos,
            cube_size,
            bg,
            cache: None,
        }
    }

    const fn block_bitmap(&self, state: &Block) -> (&'a Bitmap<BMP_S>, Vec2) {
        let bitmap_pos = self.board_pos + state.position.scaled(self.cube_size);
        let PositionedBitmap { bitmap, position } =
            self.bitmaps.get(state.id, state.rotation);
        let block_pos = bitmap_pos + *position;
        (bitmap, block_pos)
    }
}

impl<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const BMP_S: usize,
    const BMP_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> StatefulWidget<DISPLAY_X, DISPLAY_Y>
    for BlockWidget<
        '_,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        BMP_S,
        BMP_C,
    >
{
    type GameState =
        GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>;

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
        state: &Self::GameState,
        events: &EnumSet<GameEvent>,
        _delta: Duration,
        buf: &mut DisplayBuf<DISPLAY_X, DISPLAY_Y>,
    ) {
        if let Some((prev_block, drop_distance)) = self.cache.take() {
            let (bitmap, position) = self.block_bitmap(&prev_block);
            if !events
                .is_superset(GameEvent::SoftDropped | GameEvent::GeneratedBlock)
            {
                let colored = bitmap.cloned().colored(self.bg);
                buf.draw(&colored, position);
            }
            if events.contains(GameEvent::HardDropped)
                && !events.contains(GameEvent::LinesChanged)
            {
                let ghost_offset = drop_distance * self.cube_size as i32;
                let ghost_pos = position + Vec2::new(0, ghost_offset);
                buf.draw(bitmap, ghost_pos);
            }
        }
        let cur_block = &state.block;
        let (bitmap, position) = self.block_bitmap(cur_block);
        buf.draw(bitmap, position);
        self.cache = Some((cur_block.clone(), state.drop_distance));
    }
}
