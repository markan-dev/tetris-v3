use crate::features::bitmap::FontStyle;
use crate::math::{RectU, Vec2I, Vec2U};
use crate::range_for;
use crate::ui::ColorId;

#[must_use]
pub const fn surrounded<T, const X: usize, const Y: usize>(
    pixel_pos: Vec2U,
    buf: &[[Option<T>; X]; Y],
) -> bool {
    if pixel_pos.x == 0
        || pixel_pos.x == X - 1
        || pixel_pos.y == 0
        || pixel_pos.y == Y - 1
    {
        return false;
    }
    let position = pixel_pos.sub(Vec2U::ONE);
    range_for!(y in 0..3 => {
        range_for!(x in 0..3 => {
            let offset = Vec2U::new(x, y);
            let neighbour_pos = position.translated(offset);
            if !neighbour_pos.eq(pixel_pos)
                && buf[neighbour_pos.y][neighbour_pos.x].is_none()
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
        if let Some(letter) = style.font.get(c) {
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
) -> RectU {
    if X == 0 || Y == 0 {
        return RectU::EMPTY;
    }
    let mut min = Vec2U::MAX;
    let mut max = Vec2U::MIN;

    range_for!(y in 0..Y => {
        range_for!(x in 0..X => {
            if buf[y][x].is_some() {
                let position = Vec2U::new(x, y);
                min = min.min(position);
                max = max.max(position);
            }
        });
    });
    if min.eq(Vec2U::MAX) {
        return RectU::EMPTY;
    }
    RectU::new(min, Vec2U::new(max.x + 1 - min.x, max.y + 1 - min.y))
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
