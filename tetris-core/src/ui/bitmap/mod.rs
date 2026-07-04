mod alignment;
mod border;
mod buf_content;
mod fill_type;
mod glyph;
mod location;

use core::fmt;
use core::fmt::Debug;
use core::ops::{Index, IndexMut};

pub use alignment::*;
pub use border::*;
pub use buf_content::*;
pub use fill_type::*;
pub use glyph::*;
pub use location::*;

use crate::const_for;
use crate::math::{Point, Rect, Size};
use crate::ui::font::Font;
use crate::ui::{Rgba, Transparent};

#[derive(Clone, PartialEq, Eq)]
pub struct Bitmap<const X: usize, const Y: usize = X> {
    buf: [[Rgba; X]; Y],
    content: Rect,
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
                let position = Point::new(x as i32, y as i32);
                let visible = self.content.contains(position);
                let char = match (!pixel.is_transparent(), visible) {
                    (true, true) => 'O',
                    (true, false) => 'x',
                    (false, true) => '.',
                    (false, false) => ' ',
                };
                write!(f, "{char}")?;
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
        buf: [[Rgba::TRANSPARENT; _]; _],
        content: Rect::EMPTY,
    };
    const MAX_CONTENT: Rect = Rect::new(Point::ZERO, Self::SIZE);
    const SIZE: Size = Size::new(X, Y);

    #[must_use]
    pub const fn content(&self) -> Rect {
        self.content
    }

    #[must_use]
    pub const fn new() -> Self {
        Self::EMPTY
    }

    #[must_use]
    pub const fn to_owned(&self) -> Self {
        Self {
            buf: self.buf,
            content: self.content,
        }
    }

    #[must_use]
    pub const fn from_buf(buf: [[Rgba; X]; Y]) -> Self {
        Self {
            buf,
            content: buf_content(&buf),
        }
    }

    #[must_use]
    pub const fn colored(color: Rgba) -> Self {
        Self {
            buf: [[color; _]; _],
            content: Self::MAX_CONTENT,
        }
    }

    pub const fn clear(&mut self) -> &mut Self {
        *self = Self::new();
        self
    }

    pub const fn fill(
        &mut self,
        fill_type: FillType,
        color: Rgba,
    ) -> &mut Self {
        match fill_type {
            FillType::Foreground => {
                const_for!(y in 0..self.content.size.height => {
                    const_for!(x in 0..self.content.size.width => {
                        let offset = Point::new(x as i32, y as i32);
                        let position = self.content.origin + offset;
                        if !self[position].is_transparent() {
                            self[position] = color;
                        }
                    });
                });
            }
            FillType::Background => {
                const_for!(y in 0..self.content.size.height => {
                    const_for!(x in 0..self.content.size.width => {
                        let offset = Point::new(x as i32, y as i32);
                        let position = self.content.origin + offset;
                        if self[position].is_transparent() {
                            self[position] = color;
                        }
                    });
                });
            }
            FillType::Cover => {
                *self = Self {
                    buf: [[color; X]; Y],
                    content: Self::MAX_CONTENT,
                };
            }
        }
        self
    }

    pub const fn draw_text<
        T,
        const CHAR_X: usize,
        const CHAR_Y: usize,
        const TEXT_L: usize,
    >(
        &mut self,
        location: Location,
        text: [char; TEXT_L],
        font: &T,
        color: Rgba,
    ) -> &mut Self
    where
        T: const Font<CHAR_X, CHAR_Y>,
    {
        let char_widths = font.char_widths(&text);
        let mut text_width = 0;
        const_for!(i in 0..TEXT_L => {
            text_width += char_widths[i];
        });
        let text_size = Size::new(text_width, CHAR_Y);

        let mut char_pos = location.position(Self::SIZE, text_size);
        const_for!(i in 0..text.len() => {
            let c = text[i];
            if let Some(glyph) = font.get(c) {
                self.draw_glyph(Location::At(char_pos), &glyph, color);
            }
            char_pos.x += char_widths[i] as i32;
        });
        self
    }

    pub const fn draw_glyph<const GLYPH_X: usize, const GLYPH_Y: usize>(
        &mut self,
        location: Location,
        glyph: &Glyph<GLYPH_X, GLYPH_Y>,
        color: Rgba,
    ) -> &mut Self {
        let position = location.position(Self::SIZE, glyph.content().size);
        let visible = Rect::new(position, glyph.content().size)
            .intersection(Self::MAX_CONTENT);
        let src_offset = position - visible.origin;
        const_for!(y in 0..visible.size.height => {
            const_for!(x in 0..visible.size.width => {
                let offset = Point::new(x as i32, y as i32);
                let src = glyph.content().origin + src_offset + offset;
                let write_position = visible.origin + offset;
                if glyph[src] {
                    self[write_position] = color;
                }
            });
        });
        self.content = self.content.union(visible);
        self
    }

    pub const fn draw_rect(
        &mut self,
        location: Location,
        size: Size,
        color: Rgba,
    ) -> &mut Self {
        let rect = Rect::new(location.position(Self::SIZE, size), size);
        let visible = rect.intersection(Self::MAX_CONTENT);
        const_for!(y in 0..visible.size.height => {
            const_for!(x in 0..visible.size.width => {
                let offset = Point::new(x as i32, y as i32);
                let position = visible.origin + offset;
                self[position] = color;
            });
        });
        self.content = self.content.union(visible);
        self
    }

    pub const fn draw_border(
        &mut self,
        style: Border,
        color: Rgba,
    ) -> &mut Self {
        let borders = style.rectangles(self.content.size);
        let offset = self.content.origin;
        const_for!(i in 0..borders.len() => {
            if let Some(border) = borders[i] {
                let location = Location::At(border.origin + offset);
                self.draw_rect(location, border.size, color);
            } else {
                break;
            }
        });
        self
    }

    pub const fn draw_bitmap<const OTHER_X: usize, const OTHER_Y: usize>(
        &mut self,
        location: Location,
        other: &Bitmap<OTHER_X, OTHER_Y>,
    ) -> &mut Self {
        let position = location.position(Self::SIZE, other.content.size);
        let visible = Rect::new(position, other.content.size)
            .intersection(Self::MAX_CONTENT);
        let src_offset = position - visible.origin;
        const_for!(y in 0..visible.size.height => {
            const_for!(x in 0..visible.size.width => {
                let offset = Point::new(x as i32, y as i32);
                let src = other.content.origin + src_offset + offset;
                let color = other[src];
                let write_position = visible.origin + offset;
                if !color.is_transparent() {
                    self[write_position] = color;
                }
            });
        });
        self.content = self.content.union(visible);
        self
    }

    #[must_use]
    pub const fn outline(&self) -> Self {
        let mut outline = Self::new();
        outline.content = self.content;
        const_for!(y in 0..self.content.size.height => {
            const_for!(x in 0..self.content.size.width => {
                let offset = Point::new(x as i32, y as i32);
                let position = self.content.origin + offset;
                let color = self[position];
                if !color.is_transparent()
                    && !self.surrounded(position)
                {
                    outline[position] = color;
                }
            });
        });
        outline
    }

    #[must_use]
    pub const fn surrounded(&self, position: Point) -> bool {
        if position.x == 0
            || position.x == (X - 1) as i32
            || position.y == 0
            || position.y == (Y - 1) as i32
        {
            return false;
        }
        const_for!(y in 0..3 => {
            const_for!(x in 0..3 => {
                let offset = Point::new(x, y);
                let neighbour_pos = position + offset - Point::ONE;
                if neighbour_pos != position
                    && self[neighbour_pos].is_transparent()
                {
                    return false;
                }
            });
        });
        true
    }
}

const impl<const X: usize, const Y: usize> IndexMut<Point> for Bitmap<X, Y> {
    fn index_mut(&mut self, index: Point) -> &mut Self::Output {
        &mut self.buf[index]
    }
}

const impl<const X: usize, const Y: usize> Index<Point> for Bitmap<X, Y> {
    type Output = Rgba;

    fn index(&self, index: Point) -> &Self::Output {
        &self.buf[index]
    }
}
