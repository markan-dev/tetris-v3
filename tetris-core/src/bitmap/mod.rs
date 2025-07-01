mod config;
mod utils;

use core::fmt::{self, Debug};

pub use config::*;
pub use utils::*;

use crate::area::Area;
use crate::const_for::const_for;
use crate::ui::ColorId;
use crate::{ConstMap, Vec2I, Vec2U};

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
        writeln!(f)?;
        for y in 0..Y {
            write!(f, "[")?;
            let row = self.buf[y];
            if self.position_in_area(Vec2U::new(0, y)) {
                debug_option_color_id(f, row[0])?;
            } else {
                write!(f, " ")?;
            }
            row.iter().enumerate().skip(1).try_for_each(|(x, c)| {
                write!(f, " ")?;
                if self.position_in_area(Vec2U::new(x, y)) {
                    debug_option_color_id(f, *c)?;
                } else {
                    write!(f, " ")?;
                }
                Ok(())
            })?;
            writeln!(f, "]")?;
        }
        Ok(())
    }
}

fn debug_option_color_id(
    f: &mut fmt::Formatter<'_>,
    color_id: Option<ColorId>,
) -> fmt::Result {
    if let Some(id) = color_id {
        write!(f, "{}", id.0)?;
    } else {
        write!(f, ".")?;
    }
    Ok(())
}

#[macro_export]
macro_rules! bitmap {
    ( $( [$( $id:tt )+] )* ) => {
        Bitmap::from_buf(
            [$(
                [$(
                    bitmap!($id)
                ),+]
            ),*]
        )
    };
    ($id:expr) => {
        Some(ColorId($id))
    };
    (.) => {
        None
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
    pub const fn copy(&self) -> Self {
        Self::new(self.buf, self.area)
    }

    #[must_use]
    pub const fn from_buf(buf: [[Option<ColorId>; X]; Y]) -> Self {
        Self::new(buf, buf_area(&buf))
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
    pub const fn filled(color_id: ColorId) -> Self {
        Self::new([[Some(color_id); X]; Y], Self::AREA)
    }

    #[must_use]
    pub const fn block(
        points: &[Vec2I],
        color_id: ColorId,
        cube_size: usize,
    ) -> (Self, Vec2I) {
        if points.is_empty() {
            return (Self::EMPTY, Vec2I::ZERO);
        }

        let mut block_bitmap = Self::EMPTY;
        let mut offset = Vec2I::MAX;

        const_for!(i in 0..points.len() => {
            offset = offset.min(points[i]);
        });

        const_for!(i in 0..points.len() => {
            let position = points[i].sub(offset).as_vec2u();
            block_bitmap.fill_scaled_pixel(position, cube_size, color_id);
        });

        (block_bitmap, offset.scaled(cube_size as i16))
    }

    #[must_use]
    pub const fn fill(mut self, color_id: ColorId) -> Self {
        const_for!(y in 0..Y => {
            const_for!(x in 0..X => {
                let position = Vec2U::new(x, y);
                if self.buf_at(position).is_none() {
                    *self.buf_at_mut(position) = Some(color_id);
                }
            });
        });
        self.area = Self::AREA;
        self
    }

    pub const fn fill_area(&mut self, area: Area, color_id: ColorId) {
        let visible_area = area.visible(Vec2I::ZERO, Self::SIZE);
        const_for!(y in 0..visible_area.size.y => {
            const_for!(x in 0..visible_area.size.x => {
                let offset = Vec2U::new(x, y);
                let position = visible_area.position.translated(offset);
                *self.buf_at_mut(position) = Some(color_id);
            });
        });
        self.area = self.area.merged(visible_area);
    }

    pub const fn fill_scaled_pixel(
        &mut self,
        position: Vec2U,
        scale: usize,
        color_id: ColorId,
    ) {
        let scaled_position = position.scaled(scale);
        let pixel_area = Area::new(scaled_position, Vec2U::square(scale));
        self.fill_area(pixel_area, color_id);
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
                    scaled_bitmap.fill_scaled_pixel(position, scale, *color_id);
                }
            });
        });
        scaled_bitmap
    }

    #[must_use]
    pub const fn border(mut self, width: usize, color_id: ColorId) -> Self {
        let border_areas = border_areas(width, Self::SIZE);
        const_for!(i in 0..border_areas.len() => {
            self.fill_area(border_areas[i], color_id);
        });
        self
    }

    #[must_use]
    pub const fn centered(&self) -> Self {
        let centered_position = Vec2U::new(
            (X - self.area.size.x) / 2,
            (Y - self.area.size.y).div_ceil(2),
        );
        let mut centered_bitmap = Self::EMPTY;
        const_for!(y in 0..self.area.size.y => {
            const_for!(x in 0..self.area.size.x => {
                let offset = Vec2U::new(x, y);
                let lookup = self.area.position.translated(offset);
                let position = centered_position.translated(offset);
                *centered_bitmap.buf_at_mut(position) = *self.buf_at(lookup);
            });
        });
        centered_bitmap.area = Area::new(centered_position, self.area.size);
        centered_bitmap
    }

    #[must_use]
    pub const fn insert<const OTHER_X: usize, const OTHER_Y: usize>(
        mut self,
        other: &Bitmap<OTHER_X, OTHER_Y>,
        position: Vec2I,
    ) -> Self {
        let visible_area = other.area.visible(position, Self::SIZE);
        let area_position = position.max(Vec2I::ZERO).as_vec2u();

        const_for!(y in 0..visible_area.size.y => {
            const_for!(x in 0..visible_area.size.x => {
                let offset = Vec2U::new(x, y);
                let lookup = visible_area.position.translated(offset);
                let pos = area_position.translated(offset);
                if let Some(color_id) = other.buf_at(lookup) {
                    *self.buf_at_mut(pos) = Some(*color_id);
                }
            });
        });
        let other_area = Area::new(area_position, visible_area.size);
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
        text: &str,
        font: &ConstMap<Bitmap<CHAR_X, CHAR_Y>, N>,
        config: &InsertTextConfig,
    ) -> Self {
        let chars = text.as_bytes();
        let mut offset = Vec2U::ZERO;
        const_for!(i in 0..text.len() => {
            let c = chars[i] as char;
            if c != ' ' && let Some(letter) = font.get(c) {
                let bitmap = &letter.colored(config.color_id);
                let position = config.position.translated(offset.as_vec2i());
                self = self.insert(bitmap, position);
                offset.x += letter.area.size.x;
            } else {
                offset.x += config.space_width;
            }
            offset.x += config.gap;
        });
        self
    }

    #[must_use]
    pub const fn colored(&self, color_id: ColorId) -> Self {
        let mut colored_bitmap = self.copy();
        const_for!(y in 0..Y => {
            const_for!(x in 0..X => {
                let position = Vec2U::new(x, y);
                if colored_bitmap.buf_at(position).is_some() {
                    *colored_bitmap.buf_at_mut(position) = Some(color_id);
                }
            });
        });
        colored_bitmap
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

    const fn position_in_area(&self, position: Vec2U) -> bool {
        let area_position =
            position.as_vec2i().sub(self.area.position.as_vec2i());
        self.area.size.valid_position(area_position)
    }
}
