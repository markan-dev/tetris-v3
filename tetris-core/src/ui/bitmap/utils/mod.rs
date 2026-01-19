use crate::math::{Rect, Size, Vec2};
use crate::range_for;
use crate::ui::ColorId;
use crate::ui::bitmap::Bitmap;
use crate::ui::font::FontStyle;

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
    range_for!(y in 0..3 => {
        range_for!(x in 0..3 => {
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
    const CHAR_X: usize,
    const CHAR_Y: usize,
    const CHAR_C: usize,
    const TEXT_L: usize,
>(
    chars: &[char; TEXT_L],
    style: &FontStyle<CHAR_X, CHAR_Y, CHAR_C>,
) -> [usize; TEXT_L] {
    let mut widths = [0; _];
    range_for!(i in 0..TEXT_L => {
        let c = chars[i];
        widths[i] = match style.char_bitmaps.get(c) {
            Some(bitmap) => {
                if i < TEXT_L - 1 {
                    bitmap.content.size.x + style.letter_spacing
                } else {
                    bitmap.content.size.x
                }
            }
            None => match c {
                ' ' => CHAR_X.saturating_sub(style.letter_spacing),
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

    range_for!(y in 0..Y => {
        range_for!(x in 0..X => {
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

    range_for!(i in 0..points.len() => {
        offset = offset.min(points[i]);
    });

    offset
}
