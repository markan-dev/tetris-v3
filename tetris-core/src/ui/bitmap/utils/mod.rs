use crate::const_for;
use crate::math::{Rect, Size, Vec2};
use crate::ui::ColorId;
use crate::ui::bitmap::Bitmap;
use crate::ui::font::Font;

#[must_use]
pub const fn surrounded<const X: usize, const Y: usize>(
    pixel_pos: Vec2,
    bitmap: &Bitmap<X, Y>,
) -> bool {
    if pixel_pos.x == 0
        || pixel_pos.x == (X - 1) as i32
        || pixel_pos.y == 0
        || pixel_pos.y == (Y - 1) as i32
    {
        return false;
    }
    let position = pixel_pos - Vec2::ONE;
    const_for!(y in 0..3 => {
        const_for!(x in 0..3 => {
            let offset = Vec2::new(x, y);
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
pub const fn char_widths<
    T,
    const CHAR_X: usize,
    const CHAR_Y: usize,
    const TEXT_L: usize,
>(
    chars: &[char; TEXT_L],
    font: &T,
) -> [usize; TEXT_L]
where
    T: const Font<CHAR_X, CHAR_Y>,
{
    let mut widths = [0; _];
    const_for!(i in 0..TEXT_L => {
        let c = chars[i];
        widths[i] = match font.get(c) {
            Some(bitmap) => {
                if i < TEXT_L - 1 {
                    bitmap.content.size.x + font.letter_spacing()
                } else {
                    bitmap.content.size.x
                }
            }
            None => match c {
                ' ' => CHAR_X.saturating_sub(font.letter_spacing()),
                _ => 0,
            },
        }
    });

    widths
}

#[must_use]
pub const fn buf_content<const X: usize, const Y: usize>(
    buf: &[[Option<ColorId>; X]; Y],
) -> Rect {
    if X == 0 || Y == 0 {
        return Rect::EMPTY;
    }
    let mut min = Vec2::MAX;
    let mut max = Vec2::MIN;

    const_for!(y in 0..Y => {
        const_for!(x in 0..X => {
            if buf[y][x].is_some() {
                let position = Vec2::new(x as i32, y as i32);
                min = min.min(position);
                max = max.max(position);
            }
        });
    });
    if min == Vec2::MAX {
        return Rect::EMPTY;
    }
    let size =
        Size::new((max.x + 1 - min.x) as usize, (max.y + 1 - min.y) as usize);
    Rect::new(min, size)
}

#[must_use]
pub const fn block_offset(points: &[Vec2]) -> Vec2 {
    if points.is_empty() {
        return Vec2::ZERO;
    }
    let mut offset = Vec2::MAX;

    const_for!(i in 0..points.len() => {
        offset = offset.min(points[i]);
    });

    offset
}
