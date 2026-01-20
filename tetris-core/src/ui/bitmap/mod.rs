pub mod options;

use core::fmt;
use core::fmt::Debug;
use core::ops::Index;

use crate::math::{Rect, Size, Point};
use crate::ui::ColorId;
use crate::ui::bitmap::options::Location::{self, At};
use crate::ui::bitmap::options::{BorderWidth, FillType};
use crate::ui::font::Font;
use crate::{Translate, const_for};

#[must_use]
pub const fn surrounded<const X: usize, const Y: usize>(
    pixel_pos: Point,
    bitmap: &Bitmap<X, Y>,
) -> bool {
    if pixel_pos.x == 0
        || pixel_pos.x == (X - 1) as i32
        || pixel_pos.y == 0
        || pixel_pos.y == (Y - 1) as i32
    {
        return false;
    }
    let position = pixel_pos - Point::ONE;
    const_for!(y in 0..3 => {
        const_for!(x in 0..3 => {
            let offset = Point::new(x, y);
            let neighbour_pos = position + offset;
            if neighbour_pos != pixel_pos {
                continue;
            }
            if  bitmap.buf[position].is_none()
            {
                return false;
            }
        });
    });
    true
}

#[must_use]
pub const fn buf_content<const X: usize, const Y: usize>(
    buf: &[[Option<ColorId>; X]; Y],
) -> Rect {
    if X == 0 || Y == 0 {
        return Rect::EMPTY;
    }
    let mut min = Point::MAX;
    let mut max = Point::MIN;

    const_for!(y in 0..Y => {
        const_for!(x in 0..X => {
            if buf[y][x].is_some() {
                let position = Point::new(x as i32, y as i32);
                min = min.min(position);
                max = max.max(position);
            }
        });
    });

    if min == Point::MAX {
        return Rect::EMPTY;
    }
    let x = (max.x + 1 - min.x) as usize;
    let y = (max.y + 1 - min.y) as usize;
    let size = Size::new(x, y);

    Rect::new(min, size)
}

#[derive(Clone, PartialEq, Eq)]
pub struct Bitmap<const X: usize, const Y: usize = X> {
    buf: [[Option<ColorId>; X]; Y],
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
                let visible = self.content.valid_pos(position);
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
    pub const fn filled(mut self, fill_type: FillType) -> Self {
        match fill_type {
            FillType::Cover(color_id) => {
                const_for!(y in 0..Y => {
                    const_for!(x in 0..X => {
                        let position = Point::new(x as i32, y as i32);
                        self.buf[position] = Some(color_id);
                    });
                });
            }
            FillType::Fill(color_id) => {
                const_for!(y in 0..Y => {
                    const_for!(x in 0..X => {
                        let position = Point::new(x as i32, y as i32);
                        if self.buf[position].is_none() {
                            self.buf[position] = Some(color_id);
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
        T,
        const CHAR_X: usize,
        const CHAR_Y: usize,
        const TEXT_L: usize,
    >(
        mut self,
        location: Location,
        text: [char; TEXT_L],
        font: &T,
        color: ColorId,
    ) -> Self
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
            if let Some(bitmap) = font.get(c) {
                let colored = bitmap.cloned().colored(color);
                self = self.with(At(char_pos), &colored);
            }
            char_pos.x += char_widths[i] as i32;
        });
        self
    }

    #[must_use]
    pub const fn with_rect(
        mut self,
        location: Location,
        size: Size,
        color_id: ColorId,
    ) -> Self {
        let rect = Rect::new(location.position(Self::SIZE, size), size);
        let visible = rect.clamp(Self::MAX_CONTENT);
        const_for!(y in 0..visible.size.y => {
            const_for!(x in 0..visible.size.x => {
                let offset = Point::new(x as i32, y as i32);
                let position = visible.position + offset;
                self.buf[position] = Some(color_id);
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
        const_for!(i in 0..borders.len() => {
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
        let position = location.position(Self::SIZE, other.content.size);
        let visible =
            other.content.clamp(Self::MAX_CONTENT.translated(-position));
        let start_pos = position.positive_part();
        const_for!(y in 0..visible.size.y => {
            const_for!(x in 0..visible.size.x => {
                let offset = Point::new(x as i32, y as i32);
                let position = start_pos + offset;
                let src = visible.position + offset;
                if let Some(color_id) = other.buf[src] {
                    self.buf[position] = Some(color_id);
                }
            });
        });
        let drawn_content = Rect::new(start_pos, visible.size);
        self.content = self.content.merge(drawn_content);
        self
    }

    #[must_use]
    pub const fn scaled<const NEW_X: usize, const NEW_Y: usize>(
        &self,
        scale: usize,
    ) -> Bitmap<NEW_X, NEW_Y> {
        let mut scaled = Bitmap::new();
        const_for!(y in 0..self.content.size.y => {
            const_for!(x in 0..self.content.size.x => {
                let offset = Point::new(x as i32, y as i32);
                let position = self.content.position + offset;
                if let Some(color_id) = self.buf[position] {
                    let scaled_pos = position.scaled(scale);
                    let scaled_size = Size::square(scale);
                    let location = At(scaled_pos);
                    scaled = scaled.with_rect(location, scaled_size, color_id);
                }
            });
        });
        scaled
    }

    #[must_use]
    pub const fn colored(mut self, color_id: ColorId) -> Self {
        const_for!(y in 0..self.content.size.y => {
            const_for![x in 0..self.content.size.x => {
                let offset = Point::new(x as i32, y as i32);
                let position = self.content.position + offset;
                if self.buf[position].is_some() {
                    self.buf[position] = Some(color_id);
                }
            }];
        });
        self
    }

    #[must_use]
    pub const fn outline(&self) -> Self {
        let mut outline = self.cloned();
        const_for!(y in 0..self.content.size.y => {
            const_for![x in 0..self.content.size.x => {
                let offset = Point::new(x as i32, y as i32);
                let position = self.content.position + offset;
                if self.buf[position].is_some()
                    && surrounded(position, self)
                {
                    outline.buf[position] = None;
                }
            }];
        });
        outline
    }
}

impl<const X: usize, const Y: usize> Index<Point> for Bitmap<X, Y> {
    type Output = Option<ColorId>;

    fn index(&self, index: Point) -> &Self::Output {
        &self.buf[index]
    }
}
