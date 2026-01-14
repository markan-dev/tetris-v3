use crate::math::{RectI, Vec2I, Vec2U};
use crate::range_for;
use crate::ui::ColorId;
use crate::ui::bitmap::Bitmap;
use crate::ui::font::FontStyle;

#[must_use]
pub const fn surrounded<const X: usize, const Y: usize>(
    pixel_pos: Vec2I,
    bmp: &Bitmap<X, Y>,
) -> bool {
    if pixel_pos.x == 0
        || pixel_pos.x == (X - 1) as i32
        || pixel_pos.y == 0
        || pixel_pos.y == (Y - 1) as i32
    {
        return false;
    }
    let position = pixel_pos - Vec2I::ONE;
    range_for!(y in 0..3 => {
        range_for!(x in 0..3 => {
            let offset = Vec2I::new(x, y);
            let neighbour_pos = position + offset;
            if neighbour_pos != pixel_pos {
                continue;
            }
            if  bmp.buf_at(position).is_none()
            {
                return false;
            }
        });
    });
    true
}

#[must_use]
pub const fn chars_width<
    const CHAR_X: usize,
    const CHAR_Y: usize,
    const N: usize,
>(
    chars: &[u8],
    style: &FontStyle<CHAR_X, CHAR_Y, N>,
) -> usize {
    let mut width = 0;

    range_for!(i in 0..chars.len() => {
        let c = chars[i] as char;
        if let Some(letter) = style.chars.get(c) {
            width += letter.size().x;
        } else if c == ' ' {
            width += CHAR_X - 2 * style.letter_spacing;
        }
    });

    width
}

#[must_use]
pub const fn buf_content<const X: usize, const Y: usize>(
    buf: &[[Option<ColorId>; X]; Y],
) -> RectI {
    if X == 0 || Y == 0 {
        return RectI::EMPTY;
    }
    let mut min = Vec2I::MAX;
    let mut max = Vec2I::MIN;

    range_for!(y in 0..Y => {
        range_for!(x in 0..X => {
            if buf[y][x].is_some() {
                let position = Vec2I::new(x as i32, y as i32);
                min = min.min(position);
                max = max.max(position);
            }
        });
    });
    if min == Vec2I::MAX {
        return RectI::EMPTY;
    }
    let size =
        Vec2U::new((max.x + 1 - min.x) as usize, (max.y + 1 - min.y) as usize);
    RectI::new(min, size)
}

#[must_use]
pub const fn block_offset(points: &[Vec2I]) -> Vec2I {
    if points.is_empty() {
        return Vec2I::ZERO;
    }
    let mut offset = Vec2I::MAX;

    range_for!(i in 0..points.len() => {
        offset = offset.min(points[i]);
    });

    offset
}
