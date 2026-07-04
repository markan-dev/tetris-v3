use core::time::Duration;

use tetris_core::block::Block;
use tetris_core::enumset::EnumSet;
use tetris_core::game::GameEvent;
use tetris_core::math::Point;
use tetris_core::ui::Rgba;
use tetris_core::ui::bitmap::{Bitmap, FillType, Location};
use tetris_core::ui::block_bitmaps::BlockOutlineBitmaps;

use crate::game::GameState;
use crate::matrix_ui::widgets::stateful::StatefulWidget;

pub struct GhostWidget<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const BMP_S: usize,
    const BMP_C: usize,
> {
    board_pos: Point,
    cube_size: usize,
    bitmaps: &'a BlockOutlineBitmaps<BMP_S, BMP_C>,
    bg: Rgba,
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
    GhostWidget<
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
        bitmaps: &'a BlockOutlineBitmaps<BMP_S, BMP_C>,
        board_pos: Point,
        cube_size: usize,
        bg: Rgba,
    ) -> Self {
        Self {
            board_pos,
            cube_size,
            bitmaps,
            bg,
            cache: None,
        }
    }

    const fn ghost_bitmap(
        &self,
        block: &Block,
        drop_distance: i32,
    ) -> (&'a Bitmap<BMP_S>, Point) {
        let board_offset = block.position + Point::new(0, drop_distance);
        let bitmap_pos = self.board_pos + board_offset.scaled(self.cube_size);
        let (bitmap, offset) = self.bitmaps.get(block.id, block.rotation);
        let block_pos = bitmap_pos + offset;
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
    for GhostWidget<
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

    fn should_render(
        &self,
        events: &tetris_core::enumset::EnumSet<GameEvent>,
    ) -> bool {
        !events.is_disjoint(
            GameEvent::GeneratedBlock
                | GameEvent::Moved
                | GameEvent::Held
                | GameEvent::Rotated
                | GameEvent::StatusChanged,
        )
    }

    fn render(
        &mut self,
        state: &Self::GameState,
        events: &EnumSet<GameEvent>,
        _delta: Duration,
        display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>,
    ) {
        if let Some((prev_block, drop_distance)) = self.cache.take()
            && (!events.contains(GameEvent::GeneratedBlock)
                || events.contains(GameEvent::Held))
        {
            let (prev_bmp, mask_pos) =
                self.ghost_bitmap(&prev_block, drop_distance);
            let mut mask_bmp = prev_bmp.to_owned();
            mask_bmp.fill(FillType::Foreground, self.bg);
            display.draw_bitmap(Location::At(mask_pos), &mask_bmp);
        }
        let (ghost_bmp, ghost_pos) =
            self.ghost_bitmap(&state.block, state.drop_distance);
        display.draw_bitmap(Location::At(ghost_pos), ghost_bmp);
        self.cache = Some((state.block.clone(), state.drop_distance));
    }
}
