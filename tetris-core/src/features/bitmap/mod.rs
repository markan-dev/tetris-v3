#[cfg(any(feature = "block", test))]
pub mod block_bitmaps;

mod area;
mod buffer;
mod digits;
mod font;
mod positioned;

pub use area::*;
pub use buffer::*;
pub use digits::*;
pub use font::*;
pub use positioned::*;

pub mod style;
pub mod utils;

use core::fmt::{self, Debug};

use crate::const_for::const_for;
use crate::features::bitmap::style::{BorderStyle, FontStyle};
use crate::features::bitmap::utils::{
    block_area_size,
    block_offset,
    border_areas,
    buf_area,
    surrounded,
    text_area,
};
use crate::ui::ColorId;
use crate::{Vec2I, Vec2U};

#[derive(Clone, PartialEq, Eq)]
pub struct Bitmap<const X: usize, const Y: usize = X> {
    pub buf: [[Option<ColorId>; X]; Y],
    pub area: Area,
}

impl<const X: usize, const Y: usize> Debug for Bitmap<X, Y> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if X == 0 || Y == 0 {
            writeln!(f, "empty")?;
            return Ok(());
        }
        for y in 0..Y {
            write!(f, "[")?;
            let row = self.buf[y];
            self.debug_pixel(f, row[0], Vec2U::new(0, y))?;
            row.iter().enumerate().skip(1).try_for_each(|(x, c)| {
                write!(f, " ")?;
                self.debug_pixel(f, *c, Vec2U::new(x, y))?;
                Ok(())
            })?;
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
    const AREA: Area = Area::full(Self::SIZE);
    pub const EMPTY: Self = Self::new([[None; X]; Y], Area::EMPTY);
    const SIZE: Vec2U = Vec2U::new(X, Y);

    #[must_use]
    pub const fn new(buf: [[Option<ColorId>; X]; Y], area: Area) -> Self {
        Self { buf, area }
    }

    #[must_use]
    pub const fn filled(color_id: ColorId) -> Self {
        Self::new([[Some(color_id); X]; Y], Self::AREA)
    }

    #[must_use]
    pub const fn from_buf(buf: [[Option<ColorId>; X]; Y]) -> Self {
        Self::new(buf, buf_area(&buf))
    }

    #[must_use]
    pub const fn copy(&self) -> Self {
        Self::new(self.buf, self.area)
    }

    #[must_use]
    pub const fn buf_at(&self, position: Vec2U) -> &Option<ColorId> {
        &self.buf[position.y][position.x]
    }

    #[must_use]
    pub const fn buf_at_mut(
        &mut self,
        position: Vec2U,
    ) -> &mut Option<ColorId> {
        &mut self.buf[position.y][position.x]
    }

    #[must_use]
    pub const fn block(points: &[Vec2I], color_id: ColorId) -> (Self, Vec2I) {
        let mut bitmap = Self::EMPTY;
        let offset = block_offset(points);

        const_for!(i in 0..points.len() => {
            let position = points[i].sub(offset);
            if Self::SIZE.valid_position(position) {
                *bitmap.buf_at_mut(position.as_vec2u()) = Some(color_id);
            }
        });

        bitmap.area = Area::full(block_area_size(points));
        (bitmap, offset)
    }

    #[must_use]
    pub const fn fill_area(mut self, area: Area, color_id: ColorId) -> Self {
        let visible_area = area.visible(Vec2I::ZERO, Self::SIZE);
        const_for!(y in 0..visible_area.size.y => {
            const_for!(x in 0..visible_area.size.x => {
                let offset = Vec2U::new(x, y);
                let position = visible_area.position.translated(offset);
                *self.buf_at_mut(position) = Some(color_id);
            });
        });
        self.area = self.area.merged(visible_area);
        self
    }

    #[must_use]
    pub const fn scaled<const NEW_X: usize, const NEW_Y: usize>(
        &self,
        scale: usize,
    ) -> Bitmap<NEW_X, NEW_Y> {
        let mut scaled_bitmap = Bitmap::EMPTY;
        const_for!(y in 0..self.area.size.y => {
            const_for!(x in 0..self.area.size.x => {
                let offset = Vec2U::new(x, y);
                let position = self.area.position.translated(offset);
                if let Some(color_id) = self.buf_at(position) {
                    let scaled_position = position.scaled(scale);
                    let area = Area::new(scaled_position, Vec2U::square(scale));
                    scaled_bitmap = scaled_bitmap.fill_area(area, *color_id);
                }
            });
        });
        scaled_bitmap
    }

    #[must_use]
    pub const fn insert_borders(mut self, style: &BorderStyle) -> Self {
        let border_areas = border_areas(style, Self::SIZE);
        const_for!(i in 0..border_areas.len() => {
            self = self.fill_area(border_areas[i], style.color_id);
        });
        self
    }

    #[must_use]
    pub const fn insert<const OTHER_X: usize, const OTHER_Y: usize>(
        mut self,
        position: Vec2I,
        other: &Bitmap<OTHER_X, OTHER_Y>,
    ) -> Self {
        let visible_area = other.area.visible(position, Self::SIZE);

        const_for!(y in 0..visible_area.size.y => {
            const_for!(x in 0..visible_area.size.x => {
                let offset = Vec2U::new(x, y);
                let buf_posision = position.translated(visible_area.position.as_vec2i()).translated(offset.as_vec2i()).as_vec2u();
                let lookup = visible_area.position.translated(offset);
                if let Some(color_id) = other.buf_at(lookup) {
                    *self.buf_at_mut(buf_posision) = Some(*color_id);
                }
            });
        });
        let other_area = Area::new(
            visible_area
                .position
                .as_vec2i()
                .translated(position)
                .as_vec2u(),
            visible_area.size,
        );
        self.area = self.area.merged(other_area);
        self
    }

    #[must_use]
    pub const fn insert_text<
        const CHAR_X: usize,
        const CHAR_Y: usize,
        const N: usize,
    >(
        mut self,
        position: Vec2I,
        text: &str,
        font: &Font<CHAR_X, CHAR_Y, N>,
        style: &FontStyle,
    ) -> Self {
        let chars = text.as_bytes();
        let mut offset = Vec2U::ZERO;
        const_for!(i in 0..text.len() => {
            let c = chars[i] as char;
            if c != ' ' && let Some(letter) = font.get(c) {
                let bitmap = &letter.copy().colorize(style.color_id);
                let buf_position = position.translated(offset.as_vec2i());
                self = self.insert(buf_position, bitmap);
                offset.x += letter.area.size.x;
            } else {
                offset.x += style.space_width;
            }
            offset.x += style.gap;
        });
        self
    }

    #[must_use]
    pub const fn insert_centered<const OTHER_X: usize, const OTHER_Y: usize>(
        self,
        other: &Bitmap<OTHER_X, OTHER_Y>,
    ) -> Self {
        let centered_position = other.area.centered_position(Self::SIZE);
        self.insert(centered_position, other)
    }

    #[must_use]
    pub const fn insert_centered_text<
        const CHAR_X: usize,
        const CHAR_Y: usize,
        const N: usize,
    >(
        self,
        text: &str,
        font: &Font<CHAR_X, CHAR_Y, N>,
        style: &FontStyle,
    ) -> Self {
        let area = text_area(text, font, style);
        let centered_position = area.centered_position(Self::SIZE);
        self.insert_text(centered_position, text, font, style)
    }

    #[must_use]
    pub const fn colorize(mut self, color_id: ColorId) -> Self {
        const_for!(y in 0..self.area.size.y => {
            const_for!(x in 0..self.area.size.x => {
                let offset = Vec2U::new(x, y);
                let position = self.area.position.translated(offset);
                if self.buf_at(position).is_some() {
                    *self.buf_at_mut(position) = Some(color_id);
                }
            });
        });
        self
    }

    #[must_use]
    pub const fn outline(&self) -> Self {
        let mut outline_bitmap = self.copy();
        const_for!(y in 0..self.area.size.y => {
            const_for!(x in 0..self.area.size.x => {
                let offset = Vec2U::new(x, y);
                let position = self.area.position.translated(offset);
                if self.buf_at(position).is_some()
                    && surrounded(position, &self.buf)
                {
                    *outline_bitmap.buf_at_mut(position) = None;
                }
            });
        });
        outline_bitmap
    }

    fn debug_pixel(
        &self,
        f: &mut fmt::Formatter<'_>,
        pixel: Option<ColorId>,
        position: Vec2U,
    ) -> Result<(), fmt::Error> {
        let area_position = position.as_vec2i() - self.area.position.as_vec2i();
        let visible = self.area.size.valid_position(area_position);
        match (pixel, visible) {
            (Some(color_id), true) => write!(f, "{}", color_id.0)?,
            (Some(_), false) => write!(f, "x")?,
            (_, true) => write!(f, ".")?,
            (_, false) => write!(f, " ")?,
        }
        Ok(())
    }
}
