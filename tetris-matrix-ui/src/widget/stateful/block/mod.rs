use core::time::Duration;

use tetris_core::enumset::EnumSet;
use tetris_core::features::bitmap::DisplayBuf;
use tetris_core::game::GameEvent;
use tetris_core::game::block::{Block, BlockPoints};
use tetris_core::game::state::GameState;
use tetris_core::math::{RectI, Vec2I, Vec2U};
use tetris_core::ui::ColorId;

use crate::widget::stateful::StatefulWidget;

pub struct BlockWidget<
    'a,
    const CUBE_C: usize,
    const BLOCK_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> {
    block_points: &'a BlockPoints<CUBE_C, BLOCK_C>,
    block_colors: &'a [ColorId; BLOCK_C],
    board_pos: Vec2I,
    cube_size: usize,
    bg: ColorId,
    cache: Option<(Block, i16)>,
}

impl<
    'a,
    const CUBE_C: usize,
    const BLOCK_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> BlockWidget<'a, CUBE_C, BLOCK_C, DISPLAY_X, DISPLAY_Y>
{
    #[must_use]
    pub const fn new(
        block_points: &'a BlockPoints<CUBE_C, BLOCK_C>,
        block_colors: &'a [ColorId; BLOCK_C],
        board_pos: Vec2I,
        cube_size: usize,
        bg: ColorId,
    ) -> Self {
        Self {
            block_points,
            block_colors,
            board_pos,
            cube_size,
            bg,
            cache: None,
        }
    }

    fn draw_block(
        &self,
        block: &Block,
        color: ColorId,
        buf: &mut DisplayBuf<DISPLAY_X, DISPLAY_Y>,
    ) {
        let block_pos =
            self.board_pos + block.position.scaled(self.cube_size as i16);
        let points = self.block_points.get(block.id, block.rotation);
        for point in points {
            let cube_pos = block_pos + point.scaled(self.cube_size as i16);
            let cube = RectI::new(cube_pos, Vec2U::from_scalar(self.cube_size));
            buf.draw_rect(cube, color);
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
    StatefulWidget<
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
    > for BlockWidget<'_, BLOCK_CUBE_C, BLOCK_C, DISPLAY_X, DISPLAY_Y>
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
            BLOCK_CUBE_C,
            BLOCK_QUEUE_L,
            MAX_POINTS_C,
        >,
        events: &EnumSet<GameEvent>,
        _delta: Duration,
        buf: &mut DisplayBuf<DISPLAY_X, DISPLAY_Y>,
    ) {
        if let Some((prev, drop_distance)) = self.cache.take() {
            if !events
                .is_superset(GameEvent::SoftDropped | GameEvent::GeneratedBlock)
            {
                self.draw_block(&prev, self.bg, buf);
            }
            if events.contains(GameEvent::HardDropped)
                && !events.contains(GameEvent::LinesChanged)
            {
                let position = prev.position + Vec2I::new(0, drop_distance);
                let placed = Block { position, ..prev };
                let prev_color = self.block_colors[prev.id.0];
                self.draw_block(&placed, prev_color, buf);
            }
        }
        let color = self.block_colors[state.block.id.0];
        self.draw_block(&state.block, color, buf);
        self.cache = Some((state.block.clone(), state.drop_distance));
    }
}
