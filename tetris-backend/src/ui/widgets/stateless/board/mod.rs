use tetris_core::block::BlockId;
use tetris_core::enumset::EnumSet;
use tetris_core::game::GameEvent;
use tetris_core::math::Point;
use tetris_core::ui::bitmap::Bitmap;
use tetris_core::ui::bitmap::options::FillType;
use tetris_core::ui::block_bitmaps::BlockColors;
use tetris_core::ui::{ColorId, DisplayBuf};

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
    cube_bitmap: &'a Bitmap<CUBE_BMP_S>,
    position: Point,
    block_colors: &'a BlockColors<BLOCK_C>,
    bg: ColorId,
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
        cube_bitmap: &'a Bitmap<CUBE_BMP_S>,
        position: Point,
        block_colors: &'a BlockColors<BLOCK_C>,
        bg: ColorId,
    ) -> Self {
        Self {
            cube_bitmap,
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
        buf: &mut DisplayBuf<DISPLAY_X, DISPLAY_Y>,
    ) {
        let block_color = |id: BlockId| self.block_colors[id];

        for (y, row) in state.board_buf.iter().enumerate() {
            for (x, cube_color) in row.iter().enumerate() {
                let color = cube_color.map_or(self.bg, block_color);
                let scaled = Point::new(x as i32, y as i32).scaled(CUBE_BMP_S);
                let position = self.position + scaled;
                let fill_type = FillType::Fill(color);
                let bitmap = self.cube_bitmap.cloned().filled(fill_type);
                buf.draw(&bitmap, position);
            }
        }
    }
}
