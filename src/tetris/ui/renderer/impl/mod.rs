use std::collections::HashMap;

use super::SpriteRenderer;
use crate::core::block::{BlockId, BlockRange};
use crate::core::utils::{Scale, Translate};
use crate::core::{Vec2I, Vec2U};
use crate::ui::UiBlock;
use crate::ui::color::ColorId;
use crate::ui::renderer::config::SpriteRendererConfig;
use crate::ui::renderer::utils::{
    Position, Wrap, WrappedArgs, rectangle_pixels,
};
use crate::ui::renderer::{Rectangle, Shape, Sprite};

pub struct SpriteRendererImpl<
    'a,
    'b,
    const BLOCK_SIZE: usize,
    const BORDERS: usize,
> {
    config: &'a SpriteRendererConfig<BORDERS>,
    font: &'b HashMap<char, Shape>,
}

impl<'a, 'b, const BLOCK_SIZE: usize, const BORDERS: usize>
    SpriteRendererImpl<'a, 'b, BLOCK_SIZE, BORDERS>
{
    #[must_use]
    pub const fn new(
        config: &'a SpriteRendererConfig<BORDERS>,
        font: &'b HashMap<char, Shape>,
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
    fn char_shape(&self, char: char) -> Shape {
        self.font.get(&char).cloned().unwrap_or_default()
    }

    fn str_sprite(
        &self,
        text: impl AsRef<str>,
        color_id: ColorId,
        wrapped_args: &WrappedArgs,
    ) -> Sprite {
        let (shapes, size) = text
            .as_ref()
            .chars()
            .map(|c| self.char_shape(c))
            .wrapped(wrapped_args);
        let pixels = shapes.into_iter().flat_map(|s| s.pixels).collect();
        Sprite::new(size, pixels, color_id)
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
        [bg, score_label, level_label]
            .into_iter()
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
            .outline()
    }

    fn render_blocks_queue(
        &self,
        points: [UiBlock<BLOCK_SIZE>; BLOCK_QUEUE_SIZE],
    ) -> Vec<Sprite> {
        points
            .map(|b| {
                self.block_sprite(&b)
                    .centered(self.config.block_centered_display)
            })
            .into_iter()
            .wrapped(&self.config.blocks_queue)
            .0
    }

    fn render_score(&self, score: u32) -> Sprite {
        self.str_sprite(
            format_value(score, self.config.score.value_length),
            self.config.colors.score_value,
            &self.config.score.value,
        )
    }

    fn render_level(&self, level: u32) -> Sprite {
        self.str_sprite(
            format_value(level, self.config.level.value_length),
            self.config.colors.level_value,
            &self.config.level.value,
        )
    }

    fn render_modal(&self, text: &str) -> Vec<Sprite> {
        let text_sprite = self.str_sprite(
            text,
            self.config.colors.modal_text,
            &self.config.modal.text,
        );
        let bg_size = text_sprite.size
            + self.config.modal.padding
            + self.config.modal.padding;
        let bg = Sprite::from_rect(
            &Rectangle::from(bg_size),
            self.config.colors.modal_bg,
        );
        let border = Sprite::from_rect(
            &Rectangle::from(
                bg_size
                    + self.config.modal.border_width
                    + self.config.modal.border_width,
            ),
            self.config.colors.modal_border,
        );
        [border, bg, text_sprite]
            .into_iter()
            .map(|s| {
                s.centered(self.config.modal.display.size)
                    .positioned(self.config.modal.display.position)
            })
            .collect()
    }

    fn render_hold_block(&self, block: UiBlock<BLOCK_SIZE>) -> Sprite {
        self.block_sprite(&block)
            .centered(self.config.block_centered_display)
            .positioned(self.config.hold_block_position)
    }

    #[allow(clippy::cast_possible_wrap)]
    fn board_cube_position(&self, position: Vec2I) -> Vec2I {
        self.board_cube_position(position)
    }

    fn covering_sprite(&self, sprite: Sprite) -> Sprite {
        sprite.colored(self.config.colors.bg)
    }
}
