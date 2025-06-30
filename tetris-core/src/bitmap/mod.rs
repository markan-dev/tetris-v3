mod config;

use core::fmt::{self, Debug};

pub use config::*;

use crate::const_for::const_for;
use crate::rectangle::Rectangle;
use crate::ui::ColorId;
use crate::utils::{max_usize, min_i16, min_usize};
use crate::{ConstMap, Vec2I, Vec2U};

#[derive(Clone, PartialEq, Eq)]
pub struct Bitmap<const X: usize, const Y: usize = X> {
    pub buf: [[Option<ColorId>; X]; Y],
    pub content: Rectangle,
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
            if self.content_position(Vec2U::new(0, y).as_vec2i()) {
                debug_option_color_id(f, row[0])?;
            } else {
                write!(f, " ")?;
            }
            row.iter().enumerate().skip(1).try_for_each(|(x, c)| {
                write!(f, " ")?;
                if self.content_position(Vec2U::new(x, y).as_vec2i()) {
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
    pub const EMPTY: Self = Self::from_buf([[None; X]; Y]);

    #[must_use]
    pub const fn new(
        buf: [[Option<ColorId>; X]; Y],
        content: Rectangle,
    ) -> Self {
        Self { buf, content }
    }

    #[must_use]
    pub const fn from_buf(buf: [[Option<ColorId>; X]; Y]) -> Self {
        let content = Self::content_area(&buf);
        Self::new(buf, content)
    }

    #[must_use]
    pub const fn filled(color_id: ColorId) -> Self {
        Self::new([[Some(color_id); X]; Y], Rectangle::full(Vec2U::new(X, Y)))
    }

    #[must_use]
    pub const fn block(
        points: &[Vec2I],
        color_id: ColorId,
        cube_size: usize,
    ) -> (Self, Vec2I) {
        let mut buffer = [[None; X]; Y];
        let mut offset = Vec2I::ZERO;

        const_for!(i in 0..points.len() => {
            offset.x = min_i16(offset.x, points[i].x);
            offset.y = min_i16(offset.y, points[i].y);
        });

        const_for!(i in 0..points.len() => {
            let position = points[i].translated(offset.neg());
            if Vec2U::new(X, Y).valid_position(position) {
                let Vec2U{x, y} = position.as_vec2u();
                buffer[y][x] = Some(color_id);
            }
        });

        (Self::from_buf(buffer).scaled(cube_size), offset)
    }

    #[must_use]
    pub const fn fill(mut self, color_id: ColorId) -> Self {
        const_for!(y in 0..Y => {
            const_for!(x in 0..X => {
                if self.buf[y][x].is_none() {
                    self.buf[y][x] = Some(color_id);
                }
            });
        });
        self.content = Rectangle::full(Vec2U::new(X, Y));
        self
    }

    #[must_use]
    pub const fn scaled<const NEW_X: usize, const NEW_Y: usize>(
        &self,
        scale: usize,
    ) -> Bitmap<NEW_X, NEW_Y> {
        let mut scaled_buf = [[None; NEW_X]; NEW_Y];
        const_for!(y in 0..Y => {
            const_for!(x in 0..X => {
                if let Some(color_id) = self.buf[y][x] {
                    insert_pixel(
                        &mut scaled_buf,
                        Vec2U::new(x, y).scaled(scale).as_vec2i(),
                        scale,
                        color_id,
                    );
                }
            });
        });
        Bitmap::new(scaled_buf, self.content.scaled(scale))
    }

    #[must_use]
    pub const fn border(mut self, size: usize, color_id: ColorId) -> Self {
        let size = min_usize(X / 2, min_usize(Y / 2, size));
        let borders = Self::border_rectangles(size);
        const_for!(i in 0..borders.len() => {
            let border = &borders[i];
            let pos = border.position.as_vec2i();
            const_for!(y in 0..border.size.y => {
                const_for!(x in 0..border.size.x => {
                    let Vec2U { x, y } = Vec2U::new(x, y).translated(pos);
                    self.buf[y][x] = Some(color_id);
                });
            });
        });
        self.content = Rectangle::full(Vec2U::new(X, Y));
        self
    }

    #[must_use]
    pub const fn centered(&self) -> Self {
        let content = Self::content_area(&self.buf);
        let centered_pos = Vec2U::new(
            (X - content.size.x) / 2,
            (Y - content.size.y).div_ceil(2),
        )
        .as_vec2i();
        let mut centered_buf = [[None; X]; Y];
        const_for!(y in 0..content.size.y => {
            const_for!(x in 0..content.size.x => {
                let coords = Vec2U::new(x, y);
                let lookup = coords.translated(content.position.as_vec2i());
                let Vec2U { x, y } = coords.translated(centered_pos);
                centered_buf[y][x] = self.buf[lookup.y][lookup.x];
            });
        });
        let new_content = Rectangle::new(centered_pos.as_vec2u(), content.size);
        Self::new(centered_buf, new_content)
    }

    #[must_use]
    pub const fn insert<const OTHER_X: usize, const OTHER_Y: usize>(
        mut self,
        other: &Bitmap<OTHER_X, OTHER_Y>,
        position: Vec2I,
    ) -> Self {
        self.insert_bitmap(other, position);
        self.content = Self::content_area(&self.buf);
        self
    }

    const fn insert_bitmap<const OTHER_X: usize, const OTHER_Y: usize>(
        &mut self,
        other: &Bitmap<OTHER_X, OTHER_Y>,
        position: Vec2I,
    ) {
        const_for!(y in 0..other.content.size.y => {
            const_for!(x in 0..other.content.size.x => {
                let coords = Vec2U::new(x, y);
                let lookup = coords.translated(other.content.position.as_vec2i());
                let pos = coords.as_vec2i().translated(position);
                if Vec2U::new(X, Y).valid_position(pos)
                    && other.buf[lookup.y][lookup.x].is_some()
                {
                    let pos = pos.as_vec2u();
                    self.buf[pos.y][pos.x] = other.buf[lookup.y][lookup.x];
                }
            });
        });
    }

    #[must_use]
    pub const fn insert_text<
        const CHAR_X: usize,
        const CHAR_Y: usize,
        const N: usize,
    >(
        mut self,
        text: &'static str,
        font: &ConstMap<Bitmap<CHAR_X, CHAR_Y>, N>,
        config: &InsertTextConfig,
    ) -> Self {
        let mut offset = Vec2I::ZERO;
        const_for!(i in 0..text.len() => {
            let c = text.as_bytes()[i] as char;
            if c == ' ' {
                offset.x += (config.space_width + config.gap) as i16;
            } else if let Some(letter) = font.get(c) {
                let bitmap = &letter.colored(config.color_id);
                let position = config.position.translated(offset);
                self.insert_bitmap(bitmap, position);
                offset.x += (letter.content.size.x + config.gap) as i16;
            }
        });
        self.content = Self::content_area(&self.buf);
        self
    }

    #[must_use]
    pub const fn colored(&self, color_id: ColorId) -> Self {
        let mut colored_buf = self.buf;
        const_for!(y in 0..Y => {
            const_for!(x in 0..X => {
                if colored_buf[y][x].is_some() {
                    colored_buf[y][x] = Some(color_id);
                }
            });
        });
        Self::new(colored_buf, self.content)
    }

    #[must_use]
    pub const fn outline(&self) -> Self {
        let mut outline_buf = self.buf;
        const_for!(y in 0..Y => {
            const_for!(x in 0..X => {
                if self.buf[y][x].is_some()
                    && Self::pixel_surrounded(y, x, &self.buf)
                {
                    outline_buf[y][x] = None;
                }
            });
        });
        Self::from_buf(outline_buf)
    }

    const fn pixel_surrounded(
        pixel_y: usize,
        pixel_x: usize,
        buf: &[[Option<ColorId>; X]; Y],
    ) -> bool {
        if pixel_x == 0 || pixel_x == X - 1 || pixel_y == 0 || pixel_y == Y - 1
        {
            return false;
        }
        const_for!(y in pixel_y - 1..pixel_y + 2 => {
            const_for!(x in pixel_x - 1..pixel_x + 2 => {
                if !(x == pixel_x && y == pixel_y) && buf[y][x].is_none() {
                    return false;
                }
            });
        });
        true
    }

    const fn border_rectangles(size: usize) -> [Rectangle; 4] {
        let h_border = Rectangle::new(Vec2U::ZERO, Vec2U::new(X, size));
        let v_border =
            Rectangle::new(Vec2U::new(0, size), Vec2U::new(size, Y - 2 * size));
        [
            h_border,
            h_border.translated(Vec2U::new(0, Y - size).as_vec2i()),
            v_border,
            v_border.translated(Vec2U::new(X - size, 0).as_vec2i()),
        ]
    }

    const fn content_area(buf: &[[Option<ColorId>; X]; Y]) -> Rectangle {
        if X == 0 || Y == 0 {
            return Rectangle::EMPTY;
        }
        let mut min_x = X;
        let mut max_x = 0;
        let mut min_y = Y;
        let mut max_y = 0;

        const_for!(y in 0..Y => {
            const_for!(x in 0..X => {
                if buf[y][x].is_some() {
                    min_x = min_usize(min_x, x);
                    max_x = max_usize(max_x, x);
                    min_y = min_usize(min_y, y);
                    max_y = max_usize(max_y, y);
                }
            });
        });
        if min_x == X {
            return Rectangle::EMPTY;
        }
        Rectangle::new(
            Vec2U::new(min_x, min_y),
            Vec2U::new(max_x - min_x + 1, max_y - min_y + 1),
        )
    }

    fn content_position(&self, position: Vec2I) -> bool {
        let content_position = position - self.content.position.as_vec2i();
        self.content.size.valid_position(content_position)
    }
}

const fn insert_pixel<const X: usize, const Y: usize>(
    buf: &mut [[Option<ColorId>; X]; Y],
    pos: Vec2I,
    size: usize,
    color_id: ColorId,
) {
    const_for!(y in 0..size => {
        const_for!(x in 0..size => {
            let pos = Vec2U::new(x, y).translated(pos);
            if Vec2U::new(X, Y).valid_position(pos.as_vec2i()) {
                buf[pos.y][pos.x] = Some(color_id);
            }
        });
    });
}
