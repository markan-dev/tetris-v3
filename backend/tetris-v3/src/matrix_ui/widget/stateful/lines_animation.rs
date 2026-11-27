use core::time::Duration;

use crate::arrayvec::ArrayVec;
use crate::core::Timer;
use crate::core::block::{Block, BlockId};
use crate::core::math::{Point, Size};
use crate::matrix_ui::bitmap::layout::Layout;
use crate::matrix_ui::bitmap::{
    Bitmap,
    BlockBitmaps,
    FilledBlockBitmaps,
    Glyph,
};
use crate::matrix_ui::color::{BlockColors, Color};
use crate::matrix_ui::widget::stateful::StatefulWidget;
use crate::matrix_ui::widget::stateless::BoardConfig;

pub struct LinesAnimationConfig {
    pub duration: Duration,
    pub bg_color: Color,
}

pub struct LinesAnimationWidget<
    'a,
    S,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_C: usize,
    const BMP_S: usize,
    const BMP_C: usize,
    const CUBE_BMP_S: usize,
> {
    get_line_indices: fn(&S) -> &ArrayVec<usize, BLOCK_CUBE_C>,
    get_line_board_buf: fn(&S) -> &[[Option<BlockId>; BOARD_X]; BOARD_Y],
    get_block: fn(&S) -> Block,
    get_drop_distance: fn(&S) -> i32,
    line_indices: ArrayVec<usize, BLOCK_CUBE_C>,
    board_cfg: &'a BoardConfig,
    block_colors: &'a BlockColors<BLOCK_C>,
    cube_glyph: &'a Glyph<CUBE_BMP_S>,
    bg_color: Color,
    mask_width: usize,
    timer: Timer,
    board_buf: [[Option<BlockId>; BOARD_X]; BOARD_Y],
    cache: Option<(Block, i32)>,
    block_bitmaps: &'a FilledBlockBitmaps<BMP_S, BMP_C>,
}

impl<
    'a,
    S,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_C: usize,
    const BMP_S: usize,
    const BMP_C: usize,
    const CUBE_BMP_S: usize,
>
    LinesAnimationWidget<
        'a,
        S,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_C,
        BMP_S,
        BMP_C,
        CUBE_BMP_S,
    >
{
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        get_line_indices: fn(&S) -> &ArrayVec<usize, BLOCK_CUBE_C>,
        get_line_board_buf: fn(&S) -> &[[Option<BlockId>; BOARD_X]; BOARD_Y],
        get_block: fn(&S) -> Block,
        get_drop_distance: fn(&S) -> i32,
        cfg: &LinesAnimationConfig,
        board_cfg: &'a BoardConfig,
        block_colors: &'a BlockColors<BLOCK_C>,
        cube_glyph: &'a Glyph<CUBE_BMP_S>,
        block_bitmaps: &'a FilledBlockBitmaps<BMP_S, BMP_C>,
    ) -> Self {
        let frame_count = BOARD_X * board_cfg.cube_size;
        Self {
            get_line_indices,
            get_line_board_buf,
            get_block,
            get_drop_distance,
            line_indices: ArrayVec::new(),
            board_cfg,
            block_colors,
            cube_glyph,
            bg_color: cfg.bg_color,
            timer: Timer::new(cfg.duration / frame_count as u32),
            mask_width: 0,
            board_buf: [[None; _]; _],
            cache: None,
            block_bitmaps,
        }
    }
}

impl<
    S,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
    const BLOCK_C: usize,
    const BMP_S: usize,
    const BMP_C: usize,
    const CUBE_BMP_S: usize,
> StatefulWidget<DISPLAY_X, DISPLAY_Y>
    for LinesAnimationWidget<
        '_,
        S,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_C,
        BMP_S,
        BMP_C,
        CUBE_BMP_S,
    >
{
    type GameState = S;

    fn update(&mut self, state: &Self::GameState, delta: Duration) -> bool {
        let line_indices = (self.get_line_indices)(state);
        if !line_indices.is_empty() {
            self.mask_width = 0;
            self.timer.reset();
            self.line_indices.clone_from(line_indices);
        }
        let max_width = BOARD_X * self.board_cfg.cube_size;
        let tick_count = self.timer.tick_count(delta);
        self.mask_width = (self.mask_width + tick_count).min(max_width);

        if self.mask_width == max_width {
            self.line_indices.clear();
        }

        let animation_active = !self.line_indices.is_empty();
        if !animation_active {
            self.cache = Some((
                (self.get_block)(state),
                (self.get_drop_distance)(state),
            ));
            self.board_buf = *(self.get_line_board_buf)(state);
        }
        animation_active
    }

    fn render(&self, display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>) {
        if self.line_indices.is_empty() {
            return;
        }
        let Some((block, drop_distance)) = self.cache.as_ref() else {
            return;
        };

        for (y, row) in self.board_buf.iter().enumerate() {
            for (x, cube_color) in row.iter().enumerate() {
                let offset = Point::new(x as i32, y as i32);
                let position = self.board_cfg.position
                    + offset.scaled(self.board_cfg.cube_size);

                let layout = Layout::at(position);
                let color = cube_color
                    .map_or(self.bg_color, |id| self.block_colors[id]);
                display.draw_glyph(layout, self.cube_glyph, color);
            }
        }

        let (block_bmp, bmp_offset) =
            self.block_bitmaps.get(block.id, block.rotation);
        let ghost_offset = (block.position + Point::new(0, *drop_distance))
            .scaled(self.board_cfg.cube_size);
        let ghost_pos = self.board_cfg.position + bmp_offset + ghost_offset;

        display.draw_bitmap(Layout::at(ghost_pos), block_bmp);

        for line_y in &self.line_indices {
            let y_offset = (line_y * self.board_cfg.cube_size) as i32;
            let position = self.board_cfg.position + Point::new(0, y_offset);
            let layout = Layout::at(position);
            let mask_size =
                Size::new(self.mask_width, self.board_cfg.cube_size);
            display.draw_rect(layout, mask_size, self.bg_color);
        }
    }
}
