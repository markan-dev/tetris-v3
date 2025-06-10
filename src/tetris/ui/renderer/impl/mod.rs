use std::collections::HashMap;
use std::mem::take;

use super::SpriteRenderer;
use crate::core::block::{BlockId, BlockRange};
use crate::core::utils::{Scale, Translate};
use crate::core::{Vec2I, Vec2U};
use crate::ui::UiBlock;
use crate::ui::color::ColorId;
use crate::ui::renderer::config::{SpriteRendererConfig, SrTextConfig};
use crate::ui::renderer::utils::rectangle_pixels;
use crate::ui::renderer::{Shape, Sprite};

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
        let shape = Shape::new(self.block_size(&block.range), pixels);
        Sprite::new(shape, block_color(block.id))
    }

    #[allow(clippy::cast_possible_wrap)]
    fn str_sprite(
        &self,
        text: impl AsRef<str>,
        color_id: ColorId,
        config: &SrTextConfig,
    ) -> Sprite {
        let mut line_sprites = self.line_sprites(text, config).into_iter();
        let first = line_sprites.next().unwrap_or_default();
        let shape = line_sprites
            .fold(first, |Shape { size, pixels }, l| {
                let offset = Vec2I::new(0, (size.y + config.gaps.y) as i32);
                let x = if l.size.x > size.x { l.size.x } else { size.x };
                let y = size.y + l.size.y + config.gaps.y;
                let size = Vec2U::new(x, y);
                Shape::new(size, [pixels, l.pixels.translated(offset)].concat())
            })
            .translated(config.position);
        Sprite::new(shape, color_id)
    }

    #[allow(clippy::cast_possible_wrap)]
    fn line_sprites(
        &self,
        text: impl AsRef<str>,
        config: &SrTextConfig,
    ) -> Vec<Shape> {
        let mut lines = Vec::new();
        let mut line = Shape::default();
        for c in text.as_ref().chars() {
            let shape = self.font.get(&c).cloned().unwrap_or_default();
            let should_break_line = c == '\n'
                || line.size.x > 0
                    && line.size.x + config.gaps.x + shape.size.x
                        > config.max_width;
            if should_break_line {
                lines.push(take(&mut line));
            }
            if c != '\n' {
                if line.size.x == 0 {
                    line = shape;
                } else {
                    line.pixels.append(&mut shape.pixels.translated(
                        Vec2I::new((line.size.x + config.gaps.x) as i32, 0),
                    ));
                    line.size.x += shape.size.x + config.gaps.x;
                    if shape.size.y > line.size.y {
                        line.size.y = shape.size.y;
                    }
                }
            }
        }
        if line.size.x > 0 {
            lines.push(line);
        }
        lines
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
        let bg = Sprite::new(Shape::from(size), self.config.colors.bg);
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
        let cube_shape = &Shape::from(Vec2U::from(self.config.cube_size));
        points
            .iter()
            .enumerate()
            .flat_map(|(y, e)| {
                e.iter().enumerate().map(move |(x, c)| {
                    let coords = Vec2I::new(x as i32, y as i32);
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
                position.y += self.config.block_centered_display.y as i32;
                sprite
            })
            .to_vec()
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

    #[allow(clippy::cast_possible_wrap)]
    fn board_cube_position(&self, position: Vec2I) -> Vec2I {
        self.board_cube_position(position)
    }

    fn covering_sprite(&self, sprite: Sprite) -> Sprite {
        sprite.colored(self.config.colors.bg)
    }
}
