use super::SpriteRenderer;
use crate::core::block::BlockId;
use crate::core::{Vec2I, Vec2U};
use crate::ui::Rectangle;
use crate::ui::color::ColorId;
use crate::ui::sprite::{
    Bitmap, ColoredSprite, Sprite, SpriteRendererConfig, WrapList,
};

pub struct SpriteRendererImpl<'a, const BORDERS: usize> {
    config: &'a SpriteRendererConfig<BORDERS>,
}

impl<'a, const BORDERS: usize> SpriteRendererImpl<'a, BORDERS> {
    #[must_use]
    pub const fn new(config: &'a SpriteRendererConfig<BORDERS>) -> Self {
        Self { config }
    }

    #[allow(clippy::missing_const_for_fn)]
    fn board_cube_position(&self, position: Vec2I) -> Vec2I {
        self.config.board.position + position.scaled(self.config.cube_size)
    }
}

const fn block_color(BlockId(id): BlockId) -> ColorId {
    ColorId(id + 1)
}

impl<
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_SIZE: usize,
    const BORDERS: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const SCORE_TEXT_LENGTH: usize,
    const LEVEL_TEXT_LENGTH: usize,
>
    SpriteRenderer<
        BOARD_WIDTH,
        BOARD_HEIGHT,
        BLOCK_SIZE,
        BORDERS,
        BLOCK_QUEUE_SIZE,
        SCORE_TEXT_LENGTH,
        LEVEL_TEXT_LENGTH,
    > for SpriteRendererImpl<'_, BORDERS>
{
    fn render_background(&self, size: Vec2U) -> ColoredSprite {
        let sprite = Sprite::from(Bitmap::from(size));
        ColoredSprite::new(self.config.colors.bg, sprite)
    }

    fn render_border(&self) -> [ColoredSprite; BORDERS] {
        self.config.border.clone().map(|rect| {
            let sprite = Sprite::from(rect);
            ColoredSprite::new(self.config.colors.border, sprite)
        })
    }

    #[allow(clippy::cast_possible_wrap)]
    #[allow(clippy::cast_possible_truncation)]
    fn render_board(
        &self,
        points: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) -> Vec<ColoredSprite> {
        let bitmap = &Bitmap::from(Vec2U::from(self.config.cube_size));
        points
            .iter()
            .enumerate()
            .flat_map(|(y, e)| {
                e.iter().enumerate().map(move |(x, c)| {
                    let coords = Vec2I::new(x as i32, y as i32);
                    let position = self.board_cube_position(coords);
                    let color_id = c.map_or(self.config.colors.bg, block_color);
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
        let bitmap = Bitmap::from_block(points, self.config.cube_size);
        ColoredSprite::new(block_color(id), Sprite::new(position, bitmap))
    }

    fn render_blocks_queue(
        &self,
        points: [[Vec2I; BLOCK_SIZE]; BLOCK_QUEUE_SIZE],
    ) -> [ColoredSprite; BLOCK_QUEUE_SIZE] {
        let display = Rectangle::from(self.config.block_display_size);
        points
            .map(|p| {
                Bitmap::from_block(&p, self.config.cube_size).centered(&display)
            })
            .wrapped(&self.config.blocks_queue)
            .map(|s| ColoredSprite::new(ColorId::BLACK, s))
    }

    fn render_score(&self, score: u32) -> [ColoredSprite; SCORE_TEXT_LENGTH] {
        let formatted_text = number_as_text(score, SCORE_TEXT_LENGTH);
        let mut chars = formatted_text.chars();
        [(); SCORE_TEXT_LENGTH]
            .map(|()| Bitmap::from(chars.next().unwrap()))
            .wrapped(&self.config.score)
            .map(|s| ColoredSprite::new(self.config.colors.score, s))
    }

    fn render_level(&self, level: u32) -> [ColoredSprite; LEVEL_TEXT_LENGTH] {
        let formatted_text = number_as_text(level, LEVEL_TEXT_LENGTH);
        let mut chars = formatted_text.chars();
        [(); LEVEL_TEXT_LENGTH]
            .map(|()| Bitmap::from(chars.next().unwrap()))
            .wrapped(&self.config.level)
            .map(|s| ColoredSprite::new(self.config.colors.level, s))
    }

    fn render_modal(&self, text: &str) -> ColoredSprite {
        ColoredSprite::default()
    }

    fn render_hold_block(
        &self,
        points: &[Vec2I],
        id: BlockId,
    ) -> ColoredSprite {
        let display = Rectangle::new(
            self.config.hold_block_position,
            self.config.block_display_size,
        );
        let bitmap = Bitmap::from_block(points, self.config.cube_size)
            .centered(&display);
        let sprite = Sprite::from(bitmap);
        ColoredSprite::new(block_color(id), sprite)
    }

    #[allow(clippy::cast_possible_wrap)]
    fn board_cube_position(&self, position: Vec2I) -> Vec2I {
        self.board_cube_position(position)
    }
}

fn number_as_text(value: u32, length: usize) -> String {
    let text = value.to_string();
    if text.len() > length {
        "9".repeat(length)
    } else {
        format!("{text: >length$}")
    }
}
