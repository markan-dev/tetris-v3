use std::collections::HashMap;
use std::iter::once;

use super::SpriteRenderer;
use crate::core::block::{BlockId, BlockRange};
use crate::core::utils::{Scale, Translate};
use crate::core::{Vec2I, Vec2U};
use crate::ui::color::ColorId;
use crate::ui::renderer::config::SpriteRendererConfig;
use crate::ui::sprite::{Sprite, Wrap};
use crate::ui::utils::rectangle_pixels;
use crate::ui::{Rectangle, UiBlock, WrappedArgs};

pub struct SpriteRendererImpl<
    'a,
    'b,
    const BLOCK_SIZE: usize,
    const BORDERS: usize,
> {
    config: &'a SpriteRendererConfig<BORDERS>,
    font: &'b HashMap<char, Sprite>,
}

impl<'a, 'b, const BLOCK_SIZE: usize, const BORDERS: usize>
    SpriteRendererImpl<'a, 'b, BLOCK_SIZE, BORDERS>
{
    #[must_use]
    pub const fn new(
        config: &'a SpriteRendererConfig<BORDERS>,
        font: &'b HashMap<char, Sprite>,
    ) -> Self {
        Self { config, font }
    }

    #[allow(clippy::missing_const_for_fn)]
    fn board_cube_position(&self, position: Vec2I) -> Vec2I {
        self.config.board.position + position.scaled(self.config.cube_size)
    }

    fn block_size(&self, block_range: &BlockRange) -> Vec2U {
        Vec2U::from(block_range.max - block_range.min + Vec2I::from(1))
            .scaled(self.config.cube_size)
    }

    #[must_use]
    fn block_sprite(&self, block: &UiBlock<BLOCK_SIZE>) -> Sprite {
        let cube_pixels = rectangle_pixels(Vec2U::from(self.config.cube_size));
        let pixels = block
            .points
            .iter()
            .flat_map(|p| {
                let pos = (*p - block.range.min).scaled(self.config.cube_size);
                cube_pixels.clone().translated(pos)
            })
            .collect();
        let size = self.block_size(&block.range);
        Sprite::new(size, pixels, block_color(block.id))
    }

    #[must_use]
    fn char_sprite(&self, char: char, color_id: ColorId) -> Sprite {
        self.font
            .get(&char)
            .cloned()
            .map(|c| c.colored(color_id))
            .unwrap_or_default()
    }

    fn str_sprite(
        &self,
        text: impl AsRef<str>,
        color_id: ColorId,
        wrapped_args: &WrappedArgs,
    ) -> Vec<Sprite> {
        text.as_ref()
            .chars()
            .map(|c| self.char_sprite(c, color_id))
            .collect::<Vec<_>>()
            .wrapped(wrapped_args)
    }
}

const fn block_color(BlockId(id): BlockId) -> ColorId {
    ColorId(id + 1)
}

fn format_value(value: u32, length: usize) -> String {
    let text = value.to_string();
    if text.len() > length {
        "9".repeat(length)
    } else {
        format!("{text: >length$}")
    }
}

impl<
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_SIZE: usize,
    const BORDERS: usize,
    const BLOCK_QUEUE_SIZE: usize,
>
    SpriteRenderer<
        BOARD_WIDTH,
        BOARD_HEIGHT,
        BLOCK_SIZE,
        BORDERS,
        BLOCK_QUEUE_SIZE,
    > for SpriteRendererImpl<'_, '_, BLOCK_SIZE, BORDERS>
{
    fn render_bg(&self, size: Vec2U) -> Vec<Sprite> {
        let rect = Rectangle::from(size);
        let bg = Sprite::from_rect(&rect, self.config.colors.bg);
        let score_label = self.str_sprite(
            self.config.score.label_text,
            self.config.colors.score_label,
            &self.config.score.label,
        );
        let level_label = self.str_sprite(
            self.config.level.label_text,
            self.config.colors.level_label,
            &self.config.level.label,
        );
        let borders = self
            .config
            .border
            .iter()
            .map(|r| Sprite::from_rect(r, self.config.colors.border));
        once(bg)
            .chain(score_label)
            .chain(level_label)
            .chain(borders)
            .collect()
    }

    #[allow(clippy::cast_possible_wrap)]
    #[allow(clippy::cast_possible_truncation)]
    fn render_board(
        &self,
        points: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) -> Vec<Sprite> {
        let cube_size = Vec2U::from(self.config.cube_size);
        points
            .iter()
            .enumerate()
            .flat_map(|(y, e)| {
                e.iter().enumerate().map(move |(x, c)| {
                    let coords = Vec2I::new(x as i32, y as i32);
                    let position = self.board_cube_position(coords);
                    let rect = Rectangle::new(position, cube_size);
                    let color_id = c.map_or(self.config.colors.bg, block_color);
                    Sprite::from_rect(&rect, color_id)
                })
            })
            .collect()
    }

    fn render_falling_block(&self, block: UiBlock<BLOCK_SIZE>) -> Sprite {
        self.block_sprite(&block)
            .positioned(self.config.board.position)
    }

    fn render_ghost_block(&self, block: UiBlock<BLOCK_SIZE>) -> Sprite {
        self.block_sprite(&block)
            .positioned(self.config.board.position)
            .border()
    }

    fn render_blocks_queue(
        &self,
        points: [UiBlock<BLOCK_SIZE>; BLOCK_QUEUE_SIZE],
    ) -> [Sprite; BLOCK_QUEUE_SIZE] {
        let display = Rectangle::from(self.config.block_display_size);
        points
            .map(|b| self.block_sprite(&b).centered(&display))
            .wrapped(&self.config.blocks_queue)
    }

    fn render_score(&self, score: u32) -> Vec<Sprite> {
        self.str_sprite(
            format_value(score, self.config.score.value_length),
            self.config.colors.score_value,
            &self.config.score.value,
        )
    }

    fn render_level(&self, level: u32) -> Vec<Sprite> {
        self.str_sprite(
            format_value(level, self.config.level.value_length),
            self.config.colors.level_value,
            &self.config.level.value,
        )
    }

    fn render_modal(&self, text: &str) -> Sprite {
        Sprite::default()
    }

    fn render_hold_block(&self, block: UiBlock<BLOCK_SIZE>) -> Sprite {
        let display = Rectangle::new(
            self.config.hold_block_position,
            self.config.block_display_size,
        );
        self.block_sprite(&block).centered(&display)
    }

    #[allow(clippy::cast_possible_wrap)]
    fn board_cube_position(&self, position: Vec2I) -> Vec2I {
        self.board_cube_position(position)
    }

    fn covering_sprite(&self, sprite: Sprite) -> Sprite {
        sprite.colored(self.config.colors.bg)
    }
}
