pub mod options;
mod positioned;
pub mod utils;
use core::fmt;
use core::fmt::Debug;

pub use positioned::*;

use crate::math::{RectI, Vec2I, Vec2U};
use crate::range_for;
use crate::ui::ColorId;
use crate::ui::bitmap::options::Location::{self, At};
use crate::ui::bitmap::options::{BorderWidth, FillType};
use crate::ui::bitmap::utils::{buf_content, chars_width, surrounded};
use crate::ui::font::FontStyle;
use crate::utils::Translate;

#[derive(Clone, PartialEq, Eq)]
pub struct Bitmap<const X: usize, const Y: usize = X> {
    buf: [[Option<ColorId>; X]; Y],
    content: RectI,
}

impl<const X: usize, const Y: usize> Debug for Bitmap<X, Y> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if X == 0 || Y == 0 {
            writeln!(f, "empty")?;
            return Ok(());
        }
        writeln!(f)?;
        for y in 0..Y {
            write!(f, "[")?;
            let row = self.buf[y];
            let mut separator = "";
            for (x, pixel) in row.iter().enumerate() {
                write!(f, "{separator}")?;
                separator = " ";
                let position = Vec2U::new(x, y);
                let visible = self.content.valid_pos(position.as_vec2i());
                match (pixel, visible) {
                    (Some(color_id), true) => write!(f, "{}", color_id.0)?,
                    (Some(_), false) => write!(f, "x")?,
                    (_, true) => write!(f, ".")?,
                    (_, false) => write!(f, " ")?,
                }
            }
            writeln!(f, "]")?;
        }
        Ok(())
    }
}

impl<const X: usize, const Y: usize> Default for Bitmap<X, Y> {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl<const X: usize, const Y: usize> Bitmap<X, Y> {
    pub const EMPTY: Self = Self {
        buf: [[None; _]; _],
        content: RectI::EMPTY,
    };
    const MAX_CONTENT: RectI = RectI::new(Vec2I::ZERO, Self::SIZE);
    const SIZE: Vec2U = Vec2U::new(X, Y);

    #[must_use]
    pub const fn content_pos(&self) -> Vec2I {
        self.content.position
    }

    #[must_use]
    pub const fn size(&self) -> Vec2U {
        self.content.size
    }

    #[must_use]
    pub const fn at(&self, position: Vec2I) -> Option<&ColorId> {
        self.buf_at(self.content.position + position)
    }

    #[must_use]
    pub const fn new() -> Self {
        Self::EMPTY
    }

    #[must_use]
    pub const fn from_buf(buf: [[Option<ColorId>; X]; Y]) -> Self {
        Self {
            buf,
            content: buf_content(&buf),
        }
    }

    #[must_use]
    pub const fn filled_with(color_id: ColorId) -> Self {
        Self {
            buf: [[Some(color_id); _]; _],
            content: Self::MAX_CONTENT,
        }
    }

    #[must_use]
    pub const fn cloned(&self) -> Self {
        Self {
            buf: self.buf,
            content: self.content,
        }
    }

    #[must_use]
    const fn buf_at(&self, position: Vec2I) -> Option<&ColorId> {
        let x = position.x as usize;
        let y = position.y as usize;
        self.buf[y][x].as_ref()
    }

    #[must_use]
    const fn buf_at_mut(&mut self, position: Vec2I) -> &mut Option<ColorId> {
        let x = position.x as usize;
        let y = position.y as usize;
        &mut self.buf[y][x]
    }

    #[must_use]
    pub const fn filled(mut self, fill_type: FillType) -> Self {
        match fill_type {
            FillType::Cover(color_id) => {
                range_for!(y in 0..Y => {
                    range_for!(x in 0..X => {
                        let position = Vec2I::new(x as i32, y as i32);
                        *self.buf_at_mut(position) = Some(color_id);
                    });
                });
            }
            FillType::Fill(color_id) => {
                range_for!(y in 0..Y => {
                    range_for!(x in 0..X => {
                        let position = Vec2I::new(x as i32, y as i32);
                        if self.buf_at(position).is_none() {
                            *self.buf_at_mut(position) = Some(color_id);
                        }
                    });
                });
            }
        }
        self.content = Self::MAX_CONTENT;
        self
    }

    #[must_use]
    pub const fn with_text<
        const CHAR_X: usize,
        const CHAR_Y: usize,
        const N: usize,
    >(
        mut self,
        location: Location,
        text: &str,
        style: &FontStyle<CHAR_X, CHAR_Y, N>,
    ) -> Self {
        let chars = text.as_bytes();
        let spacing_count = text.len().saturating_sub(1);
        let spacing_width = spacing_count * style.letter_spacing;
        let text_width = chars_width(chars, style) + spacing_width;
        let text_size = Vec2U::new(text_width, CHAR_Y);

        let mut char_pos = location.position(Self::SIZE, text_size);

        range_for!(i in 0..text.len() => {
            let c = chars[i] as char;
            if let Some(bitmap) = style.chars.get(c) {
                let colored = bitmap.cloned().colored(style.color);
                self = self.with(At(char_pos), &colored);
                char_pos.x += (bitmap.size().x + style.letter_spacing) as i32;
            } else if c == ' ' {
                char_pos.x += (CHAR_X - style.letter_spacing) as i32;
            }
        });
        self
    }

    #[must_use]
    pub const fn with_rect(
        mut self,
        location: Location,
        size: Vec2U,
        color_id: ColorId,
    ) -> Self {
        let rect = RectI::new(location.position(Self::SIZE, size), size);
        let visible = rect.clamp(Self::MAX_CONTENT);
        range_for!(y in 0..visible.size.y => {
            range_for!(x in 0..visible.size.x => {
                let offset = Vec2I::new(x as i32, y as i32);
                let position = visible.position + offset;
                *self.buf_at_mut(position) = Some(color_id);
            });
        });
        self.content = self.content.merge(visible);
        self
    }

    #[must_use]
    pub const fn with_border(
        mut self,
        style: BorderWidth,
        color_id: ColorId,
    ) -> Self {
        let borders = style.rectangles(self.content.size);
        let offset = self.content.position;
        range_for!(i in 0..borders.len() => {
            if let Some(border) = borders[i] {
                let location = At(border.position + offset);
                self = self.with_rect(location, border.size, color_id);
            } else {
                break;
            }
        });
        self
    }

    #[must_use]
    pub const fn with<const OTHER_X: usize, const OTHER_Y: usize>(
        mut self,
        location: Location,
        other: &Bitmap<OTHER_X, OTHER_Y>,
    ) -> Self {
        let position = location.position(Self::SIZE, other.size());
        let visible =
            other.content.clamp(Self::MAX_CONTENT.translated(-position));
        let start_pos = position.positive_part();
        range_for!(y in 0..visible.size.y => {
            range_for!(x in 0..visible.size.x => {
                let offset = Vec2I::new(x as i32, y as i32);
                let position = start_pos + offset;
                let src = visible.position + offset;
                if let Some(color_id) = other.buf_at(src) {
                    *self.buf_at_mut(position) = Some(*color_id);
                }
            });
        });
        let drawn_content = RectI::new(start_pos, visible.size);
        self.content = self.content.merge(drawn_content);
        self
    }

    #[must_use]
    pub const fn scaled<const NEW_X: usize, const NEW_Y: usize>(
        &self,
        scale: usize,
    ) -> Bitmap<NEW_X, NEW_Y> {
        let mut scaled = Bitmap::new();
        range_for!(y in 0..self.content.size.y => {
            range_for!(x in 0..self.content.size.x => {
                let offset = Vec2I::new(x as i32, y as i32);
                let position = self.content.position + offset;
                if let Some(color_id) = self.buf_at(position) {
                    let scaled_pos = position.scaled(scale);
                    let scaled_size = Vec2U::from_scalar(scale);
                    let location = At(scaled_pos);
                    scaled = scaled.with_rect(location, scaled_size, *color_id);
                }
            });
        });
        scaled
    }

    #[must_use]
    pub const fn colored(mut self, color_id: ColorId) -> Self {
        range_for!(y in 0..self.content.size.y => {
            range_for!(x in 0..self.content.size.x => {
                let offset = Vec2I::new(x as i32, y as i32);
                let position = self.content.position + offset;
                if self.buf_at(position).is_some() {
                    *self.buf_at_mut(position) = Some(color_id);
                }
            });
        });
        self
    }

    #[must_use]
    pub const fn outline(&self) -> Self {
        let mut outline = self.cloned();
        range_for!(y in 0..self.content.size.y => {
            range_for!(x in 0..self.content.size.x => {
                let offset = Vec2I::new(x as i32, y as i32);
                let position = self.content.position + offset;
                if self.buf_at(position).is_some()
                    && surrounded(position, self)
                {
                    *outline.buf_at_mut(position) = None;
                }
            });
        });
        outline
    }
}
