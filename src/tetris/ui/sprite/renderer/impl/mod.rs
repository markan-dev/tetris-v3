use super::SpriteRenderer;
use crate::core::{Vec2I, Vec2U};
use crate::prelude::{BlockId, ColorId, UiConfig};
use crate::ui::sprite::{Bitmap, ColoredSprite, Sprite};

pub struct SpriteRendererImpl<
    'a,
    const X: usize,
    const Y: usize,
    const BORDERS: usize,
> {
    config: &'a UiConfig<BORDERS>,
}

impl<'a, const X: usize, const Y: usize, const BORDERS: usize>
    SpriteRendererImpl<'a, X, Y, BORDERS>
{
    #[must_use]
    pub const fn new(config: &'a UiConfig<BORDERS>) -> Self {
        Self { config }
    }
}

const fn block_color(BlockId(id): BlockId) -> ColorId {
    ColorId(id + 1)
}

impl<
    const X: usize,
    const Y: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_SIZE: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const BORDERS: usize,
> SpriteRenderer<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_SIZE, BLOCK_QUEUE_SIZE>
    for SpriteRendererImpl<'_, X, Y, BORDERS>
{
    #[allow(clippy::cast_possible_truncation)]
    fn render_background(&self) -> ColoredSprite {
        let sprite = Sprite::from(Vec2U::new(X as u32, Y as u32));
        ColoredSprite::new(self.config.bg.color, sprite)
    }

    fn render_border(&self) -> Vec<ColoredSprite> {
        self.config
            .bg
            .border
            .rectangles
            .iter()
            .map(|r| {
                let sprite = Sprite::from(r.clone());
                ColoredSprite::new(self.config.bg.border.color, sprite)
            })
            .collect()
    }

    #[allow(clippy::cast_possible_wrap)]
    #[allow(clippy::cast_possible_truncation)]
    fn render_board(
        &self,
        points: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) -> Vec<ColoredSprite> {
        let bitmap = &Bitmap::from(Vec2U::from(self.config.block.cube_size));
        points
            .iter()
            .enumerate()
            .flat_map(|(y, e)| {
                e.iter().enumerate().map(move |(x, c)| {
                    let coords = Vec2I::new(x as i32, y as i32);
                    let position = coords.scaled(self.config.block.cube_size)
                        + self.config.board.position;
                    let color_id = c.map_or(ColorId::BLACK, block_color);
                    let sprite = Sprite::new(position, bitmap.clone());
                    ColoredSprite::new(color_id, sprite)
                })
            })
            .collect()
    }

    fn render_falling_block(
        &self,
        points: &[Vec2I],
        id: BlockId,
        position: Vec2I,
    ) -> ColoredSprite {
        let bitmap = Bitmap::from_block(points, self.config.block.cube_size);
        ColoredSprite::new(block_color(id), Sprite::new(position, bitmap))
    }

    fn render_blocks_queue(
        &self,
        points: [[Vec2I; BLOCK_SIZE]; BLOCK_QUEUE_SIZE],
    ) -> Vec<ColoredSprite> {
        Vec::new()
    }

    fn render_score(&self, score: u32) -> ColoredSprite {
        ColoredSprite::default()
    }

    fn render_level(&self, level: u32) -> ColoredSprite {
        ColoredSprite::default()
    }

    fn render_modal(&self, text: &str) -> ColoredSprite {
        ColoredSprite::default()
    }

    fn render_hold_block(
        &self,
        points: &[Vec2I],
        id: BlockId,
    ) -> ColoredSprite {
        let bitmap = Bitmap::from_block(points, self.config.block.cube_size);
        let sprite = Sprite::centered(&self.config.block.hold, bitmap);
        ColoredSprite::new(block_color(id), sprite)
    }

    #[allow(clippy::cast_possible_wrap)]
    fn board_cube_position(&self, position: Vec2I) -> Vec2I {
        self.config.board.position
            + position.scaled(self.config.block.cube_size)
    }
}
