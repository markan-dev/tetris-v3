#[cfg(any(feature = "block", test))]
pub mod block;

mod buffer;
mod digits;
mod positioned;

pub use buffer::*;
pub use digits::*;
pub use positioned::*;

pub mod font;
pub mod options;
pub mod utils;

use core::fmt::{self, Debug};

use crate::features::bitmap::font::Font;
use crate::features::bitmap::options::Location::{self, At};
use crate::features::bitmap::options::{BorderWidth, FillType};
use crate::features::bitmap::utils::{
    buf_content,
    surrounded,
    text_bitmap_size,
};
use crate::ui::ColorId;
use crate::{RectI, RectU, Vec2I, Vec2U, range_for};

#[derive(Clone, PartialEq, Eq)]
pub struct Bitmap<const X: usize, const Y: usize = X> {
    buf: [[Option<ColorId>; X]; Y],
    content: RectU,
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
                let visible = self.content.valid_position(position.as_vec2i());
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
        buf: [[None; X]; Y],
        content: RectU::EMPTY,
    };
    const MAX_CONTENT: RectU = RectU::full(Self::SIZE);
    const SIZE: Vec2U = Vec2U::new(X, Y);

    #[must_use]
    pub const fn content_position(&self) -> Vec2U {
        self.content.position
    }

    #[must_use]
    pub const fn size(&self) -> Vec2U {
        self.content.size
    }

    #[must_use]
    pub const fn at(&self, position: Vec2U) -> Option<&ColorId> {
        self.buf_at(self.content.position.translated(position))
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
            buf: [[Some(color_id); X]; Y],
            content: Self::MAX_CONTENT,
        }
    }

    #[must_use]
    pub const fn copied(&self) -> Self {
        Self {
            buf: self.buf,
            content: self.content,
        }
    }

    #[must_use]
    const fn buf_at(&self, position: Vec2U) -> Option<&ColorId> {
        self.buf[position.y][position.x].as_ref()
    }

    #[must_use]
    const fn buf_at_mut(&mut self, position: Vec2U) -> &mut Option<ColorId> {
        &mut self.buf[position.y][position.x]
    }

    pub const fn fill(&mut self, fill_type: FillType) {
        match fill_type {
            FillType::Cover(color_id) => {
                range_for!(y in 0..Y => {
                    range_for!(x in 0..X => {
                        let position = Vec2U::new(x, y);
                        *self.buf_at_mut(position) = Some(color_id);
                    });
                });
            }
            FillType::Keep(color_id) => {
                range_for!(y in 0..Y => {
                    range_for!(x in 0..X => {
                        let position = Vec2U::new(x, y);
                        if self.buf_at(position).is_none() {
                            *self.buf_at_mut(position) = Some(color_id);
                        }
                    });
                });
            }
        }
        self.content = Self::MAX_CONTENT;
    }

    #[must_use]
    pub const fn filled(mut self, fill_type: FillType) -> Self {
        self.fill(fill_type);
        self
    }

    pub const fn draw_text<
        const CHAR_X: usize,
        const CHAR_Y: usize,
        const N: usize,
    >(
        &mut self,
        location: Location,
        text: &str,
        font: &Font<CHAR_X, CHAR_Y, N>,
        color_id: ColorId,
    ) {
        let chars = text.as_bytes();
        let text_size = text_bitmap_size(chars, font);

        let mut char_position = location.position(Self::SIZE, text_size);
        let mut x_offset = 0;

        let font_metrics = font.metrics();

        range_for!(i in 0..text.len() => {
            char_position.x += x_offset as i16;
            x_offset = font_metrics.letter_spacing;
            let c = chars[i] as char;
            if let Some(char_bitmap) = font.get(c) {
                let mut char_bitmap = char_bitmap.copied();
                char_bitmap.colorize(color_id);
                self.draw(At(char_position), &char_bitmap);
                char_position.x += char_bitmap.size().x as i16;
            } else {
                char_position.x += font_metrics.space_width as i16;
            }
        });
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
        font: &Font<CHAR_X, CHAR_Y, N>,
        color_id: ColorId,
    ) -> Self {
        self.draw_text(location, text, font, color_id);
        self
    }

    pub const fn draw_rect(
        &mut self,
        location: Location,
        size: Vec2U,
        color_id: ColorId,
    ) {
        let rect = RectI::new(location.position(Self::SIZE, size), size);
        let visible = rect.clamp(Self::MAX_CONTENT.as_rect_i()).as_rect_u();
        range_for!(y in 0..visible.size.y => {
            range_for!(x in 0..visible.size.x => {
                let offset = Vec2U::new(x, y);
                let position = visible.position.translated(offset);
                *self.buf_at_mut(position) = Some(color_id);
            });
        });
        self.content = self.content.merge(visible);
    }

    #[must_use]
    pub const fn with_rect(
        mut self,
        location: Location,
        size: Vec2U,
        color_id: ColorId,
    ) -> Self {
        self.draw_rect(location, size, color_id);
        self
    }

    pub const fn draw_border(&mut self, style: BorderWidth, color_id: ColorId) {
        let borders = style.rectangles(self.content.size);
        let offset = self.content.position.as_vec2i();
        range_for!(i in 0..borders.len() => {
            if let Some(border) = borders[i] {
                let location = At(border.position.translated(offset));
                self.draw_rect(location, border.size, color_id);
            } else {
                break;
            }
        });
    }

    #[must_use]
    pub const fn with_border(
        mut self,
        style: BorderWidth,
        color_id: ColorId,
    ) -> Self {
        self.draw_border(style, color_id);
        self
    }

    pub const fn draw<const OTHER_X: usize, const OTHER_Y: usize>(
        &mut self,
        location: Location,
        other: &Bitmap<OTHER_X, OTHER_Y>,
    ) {
        let position = location.position(Self::SIZE, other.size());
        let visible = other
            .content
            .as_rect_i()
            .clamp(Self::MAX_CONTENT.as_rect_i().translated(position.neg()))
            .as_rect_u();
        let draw_position = position.max(Vec2I::ZERO).as_vec2u();
        range_for!(y in 0..visible.size.y => {
            range_for!(x in 0..visible.size.x => {
                let offset = Vec2U::new(x, y);
                let draw_pos = draw_position.translated(offset);
                let src = visible.position.translated(offset);
                if let Some(color_id) = other.buf_at(src) {
                    *self.buf_at_mut(draw_pos) = Some(*color_id);
                }
            });
        });
        let drawn_content = RectU::new(draw_position, visible.size);
        self.content = self.content.merge(drawn_content);
    }

    #[must_use]
    pub const fn with<const OTHER_X: usize, const OTHER_Y: usize>(
        mut self,
        location: Location,
        other: &Bitmap<OTHER_X, OTHER_Y>,
    ) -> Self {
        self.draw(location, other);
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
                let offset = Vec2U::new(x, y);
                let position = self.content.position.translated(offset);
                if let Some(color_id) = self.buf_at(position) {
                    let scaled_position = position.scaled(scale).as_vec2i();
                    let scaled_size = Vec2U::from_scalar(scale);
                    let location = At(scaled_position);
                    scaled.draw_rect(location, scaled_size, *color_id);
                }
            });
        });
        scaled
    }

    pub const fn colorize(&mut self, color_id: ColorId) {
        range_for!(y in 0..self.content.size.y => {
            range_for!(x in 0..self.content.size.x => {
                let offset = Vec2U::new(x, y);
                let position = self.content.position.translated(offset);
                if self.buf_at(position).is_some() {
                    *self.buf_at_mut(position) = Some(color_id);
                }
            });
        });
    }

    #[must_use]
    pub const fn colored(mut self, color_id: ColorId) -> Self {
        self.colorize(color_id);
        self
    }

    #[must_use]
    pub const fn outline(&self) -> Self {
        let mut outline = self.copied();
        range_for!(y in 0..self.content.size.y => {
            range_for!(x in 0..self.content.size.x => {
                let offset = Vec2U::new(x, y);
                let position = self.content.position.translated(offset);
                if self.buf_at(position).is_some()
                    && surrounded(position, &self.buf)
                {
                    *outline.buf_at_mut(position) = None;
                }
            });
        });
        outline
    }
}
