pub mod layout;

mod block;
mod border;
mod buffer_bounds;
mod fill_type;
mod glyph;

use core::fmt::{self, Debug};
use core::ops::{Index, IndexMut};

pub use block::*;
pub use border::*;
pub use buffer_bounds::*;
use const_for::const_for;
pub use fill_type::*;
pub use glyph::*;

use crate::math::{Point, Rect, Size};
use crate::matrix_ui::bitmap::layout::Layout;
use crate::matrix_ui::color::Color;
use crate::matrix_ui::font::Font;

#[derive(PartialEq, Eq)]
pub struct Bitmap<const X: usize, const Y: usize = X> {
    buf: [[Option<Color>; X]; Y],
    bounds: Rect,
}

impl<const X: usize, const Y: usize> Bitmap<X, Y> {
    pub const EMPTY: Self = Self {
        buf: [[None; _]; _],
        bounds: Rect::EMPTY,
    };
    const MAX_BOUNDS: Rect = Rect::new(Point::ZERO, Self::SIZE);
    const SIZE: Size = Size::new(X, Y);

    #[must_use]
    pub const fn bounds(&self) -> Rect {
        self.bounds
    }

    #[must_use]
    pub const fn new() -> Self {
        Self::EMPTY
    }

    #[must_use]
    pub const fn to_owned(&self) -> Self {
        self.clone()
    }

    #[must_use]
    pub const fn pixel_surrounded(&self, position: Point) -> bool {
        if position.x <= 0
            || position.x >= (X - 1) as i32
            || position.y <= 0
            || position.y >= (Y - 1) as i32
        {
            return false;
        }
        const_for!(y in -1..2 => {
            const_for!(x in -1..2 => {
                let neighbour_pos = position + Point::new(x, y);

                if neighbour_pos == position {
                    continue;
                }

                if self[neighbour_pos].is_none() {
                    return false;
                }
            });
        });

        true
    }

    #[must_use]
    pub const fn from_buf(buf: [[Option<Color>; X]; Y]) -> Self {
        Self {
            buf,
            bounds: buffer_bounds(&buf),
        }
    }

    pub const fn fill(
        &mut self,
        fill_type: FillType,
        color: Color,
    ) -> &mut Self {
        match fill_type {
            FillType::Foreground => {
                const_for!(y in 0..self.bounds.size.height => {
                    const_for!(x in 0..self.bounds.size.width => {
                        let offset = Point::new(x as i32, y as i32);
                        let position = self.bounds.origin + offset;
                        if self[position].is_some() {
                            self[position] = Some(color);
                        }
                    });
                });
            }
            FillType::Background => {
                const_for!(y in 0..self.bounds.size.height => {
                    const_for!(x in 0..self.bounds.size.width => {
                        let offset = Point::new(x as i32, y as i32);
                        let position = self.bounds.origin + offset;
                        if self[position].is_none() {
                            self[position] = Some(color);
                        }
                    });
                });
            }
            FillType::Cover => {
                *self = Self {
                    buf: [[Some(color); X]; Y],
                    bounds: Self::MAX_BOUNDS,
                };
            }
        }
        self
    }

    pub const fn draw_text<T, const CHAR_X: usize, const CHAR_Y: usize>(
        &mut self,
        layout: Layout,
        text: &[u8],
        font: &T,
        color: Color,
    ) -> &mut Self
    where
        T: const Font<CHAR_X, CHAR_Y>,
    {
        let text_len = text.len();
        let mut text_width = text_len.saturating_sub(1);
        const_for!(i in 0..text_len => {
            let c = text[i] as char;
            text_width += if let Some(glyph) = font.get(c) {
                glyph.bounds().size.width
            } else {
                0
            };
        });
        let text_size = Size::new(text_width, CHAR_Y);

        let mut position = layout.resolve_position(Self::SIZE, text_size);
        const_for!(i in 0..text.len() => {
            let c = text[i] as char;
            if let Some(glyph) = font.get(c) {
                let layout = Layout::at(position);
                self.draw_glyph(layout, &glyph, color);
                position.x += glyph.bounds().size.width as i32 + 1;
            }
        });
        self
    }

    pub const fn draw_glyph<const GLYPH_X: usize, const GLYPH_Y: usize>(
        &mut self,
        layout: Layout,
        glyph: &Glyph<GLYPH_X, GLYPH_Y>,
        color: Color,
    ) -> &mut Self {
        let position = layout.resolve_position(Self::SIZE, glyph.bounds().size);
        let visible = Rect::new(position, glyph.bounds().size)
            .intersection(Self::MAX_BOUNDS);
        let src_offset = visible.origin - position;
        const_for!(y in 0..visible.size.height => {
            const_for!(x in 0..visible.size.width => {
                let offset = Point::new(x as i32, y as i32);
                let src = glyph.bounds().origin + src_offset + offset;
                let write_position = visible.origin + offset;
                if let Some(filled) = glyph[src] && filled {
                    self[write_position] = Some(color);
                }
            });
        });
        self.bounds = self.bounds.union(visible);
        self
    }

    pub const fn draw_rect(
        &mut self,
        layout: Layout,
        size: Size,
        color: Color,
    ) -> &mut Self {
        let rect = Rect::new(layout.resolve_position(Self::SIZE, size), size);
        let visible = rect.intersection(Self::MAX_BOUNDS);
        const_for!(y in 0..visible.size.height => {
            const_for!(x in 0..visible.size.width => {
                let offset = Point::new(x as i32, y as i32);
                let position = visible.origin + offset;
                self[position] = Some(color);
            });
        });
        self.bounds = self.bounds.union(visible);
        self
    }

    pub const fn draw_border(
        &mut self,
        style: Border,
        color: Color,
    ) -> &mut Self {
        let borders = style.rectangles(self.bounds.size);
        let position = self.bounds.origin;
        const_for!(i in 0..borders.len() => {
           let border = borders[i];
           let layout = Layout::at(position + border.origin);
           self.draw_rect(layout, border.size, color);
        });
        self
    }

    pub const fn draw_bitmap<const OTHER_X: usize, const OTHER_Y: usize>(
        &mut self,
        layout: Layout,
        bitmap: &Bitmap<OTHER_X, OTHER_Y>,
    ) -> &mut Self {
        let position = layout.resolve_position(Self::SIZE, bitmap.bounds.size);
        let visible = Rect::new(position, bitmap.bounds.size)
            .intersection(Self::MAX_BOUNDS);
        let src_offset = visible.origin - position;
        const_for!(y in 0..visible.size.height => {
            const_for!(x in 0..visible.size.width => {
                let offset = Point::new(x as i32, y as i32);
                let src = bitmap.bounds.origin + src_offset + offset;
                let color = bitmap[src];
                let write_position = visible.origin + offset;
                if color.is_some() {
                    self[write_position] = color;
                }
            });
        });
        self.bounds = self.bounds.union(visible);
        self
    }

    #[must_use]
    pub const fn outline(&self) -> Self {
        let mut outline = Self::new();
        outline.bounds = self.bounds;
        const_for!(y in 0..self.bounds.size.height => {
            const_for!(x in 0..self.bounds.size.width => {
                let offset = Point::new(x as i32, y as i32);
                let position = self.bounds.origin + offset;
                let color = self[position];
                if color.is_some() && !self.pixel_surrounded(position) {
                    outline[position] = color;
                }
            });
        });
        outline
    }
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
            let mut separator = "";
            for x in 0..X {
                let pixel = self.buf[y][x];
                let position = Point::new(x as i32, y as i32);
                let visible = self.bounds.contains(position);
                let char = match (pixel.is_some(), visible) {
                    (true, true) => 'O',
                    (true, false) => 'x',
                    (false, true) => '.',
                    (false, false) => ' ',
                };
                write!(f, "{separator}{char}")?;
                separator = " ";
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

impl<const X: usize, const Y: usize> const IndexMut<Point> for Bitmap<X, Y> {
    fn index_mut(&mut self, index: Point) -> &mut Self::Output {
        &mut self.buf[index]
    }
}

impl<const X: usize, const Y: usize> const Index<Point> for Bitmap<X, Y> {
    type Output = Option<Color>;

    fn index(&self, index: Point) -> &Self::Output {
        &self.buf[index]
    }
}

impl<const X: usize, const Y: usize> const Clone for Bitmap<X, Y> {
    fn clone(&self) -> Self {
        Self {
            buf: self.buf,
            bounds: self.bounds,
        }
    }
}
