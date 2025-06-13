use std::collections::HashMap;
use std::iter;

use thiserror::Error;

use super::SpriteRenderer;
use crate::core::block::{BlockId, BlockRange};
use crate::core::game::components::score_computer::Points;
use crate::core::utils::{Scale, Translate};
use crate::core::{Vec2I, Vec2U};
use crate::ui::UiBlock;
use crate::ui::color::ColorId;
use crate::ui::components::renderer::config::{
    SpriteRendererConfig, SrTextConfig, SrValueFormatConfig,
};
use crate::ui::components::renderer::utils::rectangle_pixels;
use crate::ui::components::renderer::{
    ConcatShape, ConcatShapeH, ConcatShapeV, Shape, Sprite,
};

pub struct SpriteRendererImpl<
    'a,
    'b,
    const BOARD_WIDTH: usize,
    const BLOCK_SIZE: usize,
    const BORDERS: usize,
> {
    config: &'a SpriteRendererConfig<BORDERS>,
    font: &'b HashMap<char, Shape>,
}

#[derive(Error, Debug, PartialEq, Eq)]
enum SpriteRendererError {
    #[error("The '{0}' character shape not found")]
    CharShapeNotFound(char),
}

impl<
    'a,
    'b,
    const BOARD_WIDTH: usize,
    const BLOCK_SIZE: usize,
    const BORDERS: usize,
> SpriteRendererImpl<'a, 'b, BOARD_WIDTH, BLOCK_SIZE, BORDERS>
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
        let shape = Shape::new(self.block_size(&block.range), pixels);
        Sprite::new(shape, block_color(block.id))
    }

    #[allow(clippy::cast_possible_wrap)]
    pub fn str_sprite(
        &self,
        text: impl AsRef<str>,
        color_id: ColorId,
        config: &SrTextConfig,
    ) -> Sprite {
        let shape = text
            .as_ref()
            .lines()
            .map(|l| {
                l.chars()
                    .map(|c| self.char_shape(c))
                    .concat_shape_h(config.gap.x)
            })
            .concat_shape_v(config.gap.y)
            .translated(config.position);
        Sprite::new(shape, color_id)
    }

    fn char_shape(&self, c: char) -> Shape {
        self.font
            .get(&c)
            .cloned()
            .ok_or(SpriteRendererError::CharShapeNotFound(c))
            .unwrap()
    }
}

#[allow(clippy::cast_possible_truncation)]
const fn block_color(BlockId(id): BlockId) -> ColorId {
    ColorId(id + 1)
}

fn format_value(value: u64, config: &SrValueFormatConfig) -> String {
    let text = value.to_string();
    let fixed_width_text = if text.len() > config.max_length {
        str::repeat("9", config.max_length)
    } else {
        format!("{text: >0$}", config.max_length)
    };
    fixed_width_text
        .chars()
        .collect::<Vec<_>>()
        .chunks(config.wrap_at)
        .map(|c| c.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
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
    > for SpriteRendererImpl<'_, '_, BOARD_WIDTH, BLOCK_SIZE, BORDERS>
{
    fn render_bg(&self) -> Vec<Sprite> {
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
        let borders = self.config.border.into_iter().map(|r| {
            Sprite::new(Shape::from(r.size), self.config.colors.border)
                .translated(r.position)
        });
        [score_label, level_label]
            .into_iter()
            .chain(borders)
            .collect()
    }

    #[allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)]
    fn render_board(
        &self,
        points: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) -> Vec<Sprite> {
        let cube_shape = &Shape::from(Vec2U::from(self.config.cube_size));
        points
            .iter()
            .enumerate()
            .flat_map(|(y, e)| {
                e.iter().enumerate().map(move |(x, c)| {
                    let coords = Vec2I::new(x as i16, y as i16);
                    let position = self.board_cube_position(coords);
                    let shape = cube_shape.clone().translated(position);
                    let color_id = c.map_or(self.config.colors.bg, block_color);
                    Sprite::new(shape, color_id)
                })
            })
            .collect()
    }

    fn render_falling_block(&self, block: UiBlock<BLOCK_SIZE>) -> Sprite {
        self.block_sprite(&block)
            .translated(self.config.board.position)
    }

    fn render_ghost_block(&self, block: UiBlock<BLOCK_SIZE>) -> Sprite {
        self.block_sprite(&block)
            .translated(self.config.board.position)
            .outline()
    }

    #[allow(clippy::cast_possible_wrap)]
    fn render_blocks_queue(
        &self,
        points: [UiBlock<BLOCK_SIZE>; BLOCK_QUEUE_SIZE],
    ) -> Vec<Sprite> {
        let mut position = self.config.blocks_queue_position;
        points
            .map(|b| {
                let sprite = self
                    .block_sprite(&b)
                    .centered(self.config.block_centered_display)
                    .translated(position);
                position.y += i16::from(self.config.block_centered_display.y);
                sprite
            })
            .to_vec()
    }

    fn render_score(&self, score: u64) -> Sprite {
        self.str_sprite(
            format_value(score, &self.config.score.value_format),
            self.config.colors.score_value,
            &self.config.score.value,
        )
    }

    fn render_level(&self, level: u64) -> Sprite {
        self.str_sprite(
            format_value(level, &self.config.level.value_format),
            self.config.colors.level_value,
            &self.config.level.value,
        )
    }

    fn render_modal(&self, text: &str) -> Vec<Sprite> {
        let message_sprite = self.str_sprite(
            text,
            self.config.colors.modal_text,
            &self.config.modal.message,
        );
        let bg = Shape::from(message_sprite.size);
        let padding = Shape::border(bg.size, self.config.modal.padding);
        let border = Shape::border(padding.size, self.config.modal.border);
        [
            Sprite::new(bg, self.config.colors.modal_bg),
            Sprite::new(padding, self.config.colors.modal_bg),
            Sprite::new(border, self.config.colors.modal_border),
            message_sprite,
        ]
        .into_iter()
        .map(|s| {
            s.centered(self.config.modal.display.size)
                .translated(self.config.modal.display.position)
        })
        .collect()
    }

    fn render_hold_block(&self, block: UiBlock<BLOCK_SIZE>) -> Sprite {
        self.block_sprite(&block)
            .centered(self.config.block_centered_display)
            .translated(self.config.hold_block_position)
    }

    #[allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)]
    fn render_lines_animation_frames(&self, indices: &[usize]) -> Vec<Sprite> {
        let cube_shape = Shape::from(Vec2U::new(1, self.config.cube_size));
        let lines_mask = indices
            .iter()
            .map(|i| {
                let pos = self.board_cube_position(Vec2I::new(0, *i as i16));
                cube_shape.clone().translated(pos)
            })
            .concat_shape();
        (0..BOARD_WIDTH as i16 * i16::from(self.config.cube_size))
            .map(|x| {
                let shape = lines_mask.clone().translated(Vec2I::new(x, 0));
                Sprite::new(shape, self.config.colors.bg)
            })
            .chain(iter::once(Sprite::default()))
            .rev()
            .collect()
    }

    #[allow(clippy::cast_possible_truncation)]
    fn render_lines(&self, lines: u64) -> Sprite {
        let max_progress = u64::from(
            self.config.lines_bar.length / self.config.lines_bar.segment_size.y,
        );
        let progress = (lines % max_progress) as u8;
        let height = if lines > 0 && progress == 0 {
            self.config.lines_bar.length
        } else {
            (progress * self.config.lines_bar.segment_size.y)
                .min(self.config.lines_bar.length)
        };
        let size = Vec2U::new(self.config.lines_bar.segment_size.x, height);
        let pos = self.config.lines_bar.position
            - Vec2I::new(0, i16::from(size.y) - 1);
        let shape = Shape::from(size).translated(pos);
        Sprite::new(shape, self.config.colors.lines_bar)
    }

    fn render_points_animation_frames(&self, points: &[Points]) -> Vec<Sprite> {
        Vec::new()
    }
}
