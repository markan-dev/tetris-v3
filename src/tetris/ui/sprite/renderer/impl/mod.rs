use super::SpriteRenderer;
use crate::core::utils::Translate;
use crate::core::{Vec2I, Vec2U};
use crate::prelude::{BlockId, ColorId, UiConfig};
use crate::ui::Bitmap;
use crate::ui::sprite::{ColoredSprite, Sprite};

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

    #[allow(clippy::cast_possible_wrap)]
    fn compute_cube_position(&self, point: Vec2I) -> Vec2I {
        point.scaled(Vec2I::from(self.config.block.cube_size as i32))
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
        ColoredSprite::new(self.config.background.color, sprite)
    }

    fn render_border(&self) -> Vec<ColoredSprite> {
        self.config
            .border
            .rectangles
            .iter()
            .map(|r| {
                let sprite = Sprite::from(r.clone());
                ColoredSprite::new(self.config.border.color, sprite)
            })
            .collect()
    }

    #[allow(clippy::cast_possible_wrap)]
    #[allow(clippy::cast_possible_truncation)]
    fn render_board(
        &self,
        fields: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) -> Vec<ColoredSprite> {
        let bitmap = &Bitmap::from(Vec2U::from(self.config.block.cube_size));
        fields
            .iter()
            .enumerate()
            .flat_map(|(y, e)| {
                e.iter().enumerate().map(move |(x, c)| {
                    let point = Vec2I::new(x as i32, y as i32);
                    let position = self.compute_cube_position(point)
                        + self.config.board.position;
                    let color_id = c.map_or(ColorId::BLACK, block_color);
                    let sprite = Sprite::new(position, bitmap.clone());
                    ColoredSprite::new(color_id, sprite)
                })
            })
            .collect()
    }

    fn render_block(
        &self,
        points: &[Vec2I],
        id: BlockId,
        position: Vec2I,
    ) -> ColoredSprite {
        let cube = Bitmap::from(Vec2U::from(self.config.block.cube_size));
        let pixels = points
            .iter()
            .flat_map(|p| {
                let position = self.compute_cube_position(*p);
                cube.pixels.clone().translated(position)
            })
            .collect();
        let bitmap = Bitmap::new(Vec2U::ZERO, pixels);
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
        ColoredSprite::default()
    }

    #[allow(clippy::cast_possible_wrap)]
    fn compute_block_position(
        &self,
        position: Vec2I,
        ghost_y_offset: Option<u32>,
    ) -> (Vec2I, Option<Vec2I>) {
        let block_position =
            self.config.board.position + self.compute_cube_position(position);
        let ghost_position = ghost_y_offset.map(|o| {
            block_position + self.compute_cube_position(Vec2I::new(0, o as i32))
        });
        (block_position, ghost_position)
    }
}
