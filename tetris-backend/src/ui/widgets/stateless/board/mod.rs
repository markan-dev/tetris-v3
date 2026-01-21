use tetris_core::block::BlockId;
use tetris_core::enumset::EnumSet;
use tetris_core::game::GameEvent;
use tetris_core::math::Point;
use tetris_core::ui::bitmap::Bitmap;
use tetris_core::ui::bitmap::options::Location;
use tetris_core::ui::block_bitmaps::BlockColors;
use tetris_core::ui::{Glyph, Rgba};

use crate::game::GameState;
use crate::ui::widgets::stateless::StatelessWidget;

pub struct BoardWidget<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const BLOCK_C: usize,
    const CUBE_BMP_S: usize,
> {
    cube_glyph: &'a Glyph<CUBE_BMP_S>,
    position: Point,
    block_colors: &'a BlockColors<BLOCK_C>,
    bg: Rgba,
}

impl<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const BLOCK_C: usize,
    const CUBE_BMP_S: usize,
>
    BoardWidget<
        'a,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        BLOCK_C,
        CUBE_BMP_S,
    >
{
    #[must_use]
    pub const fn new(
        cube_glyph: &'a Glyph<CUBE_BMP_S>,
        position: Point,
        block_colors: &'a BlockColors<BLOCK_C>,
        bg: Rgba,
    ) -> Self {
        Self {
            cube_glyph,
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
    const MAX_POINTS_C: usize,
    const BLOCK_C: usize,
    const CUBE_BMP_S: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> StatelessWidget<DISPLAY_X, DISPLAY_Y>
    for BoardWidget<
        '_,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        BLOCK_C,
        CUBE_BMP_S,
    >
{
    type GameState =
        GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>;

    fn should_render(&self, events: &EnumSet<GameEvent>) -> bool {
        !events.is_disjoint(GameEvent::LinesChanged | GameEvent::StatusChanged)
    }

    fn render(
        &self,
        state: &Self::GameState,
        display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>,
    ) {
        let block_color = |id: BlockId| self.block_colors[id];

        for (y, row) in state.board_buf.iter().enumerate() {
            for (x, cube_color) in row.iter().enumerate() {
                let color = cube_color.map_or(self.bg, block_color);
                let scaled = Point::new(x as i32, y as i32).scaled(CUBE_BMP_S);
                let position = self.position + scaled;
                let glyph = self.cube_glyph;
                display.draw_glyph(Location::At(position), glyph, color);
            }
        }
    }
}
