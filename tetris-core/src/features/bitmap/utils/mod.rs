use crate::app::ui::ColorId;
use crate::features::bitmap::font::Font;
use crate::math::{RectU, Vec2I, Vec2U};
use crate::range_for;

pub const fn surrounded<T, const X: usize, const Y: usize>(
    pixel_position: Vec2U,
    buf: &[[Option<T>; X]; Y],
) -> bool {
    if pixel_position.x == 0
        || pixel_position.x == X - 1
        || pixel_position.y == 0
        || pixel_position.y == Y - 1
    {
        return false;
    }
    let position = pixel_position.sub(Vec2U::ONE);
    range_for!(y in 0..3 => {
        range_for!(x in 0..3 => {
            let offset = Vec2U::new(x, y);
            let neighbour_position = position.translated(offset);
            if !neighbour_position.eq(pixel_position)
                && buf[neighbour_position.y][neighbour_position.x].is_none()
            {
                return false;
            }
        });
    });
    true
}

#[must_use]
pub const fn text_bitmap_size<
    const CHAR_X: usize,
    const CHAR_Y: usize,
    const N: usize,
>(
    chars: &[u8],
    font: &Font<CHAR_X, CHAR_Y, N>,
) -> Vec2U {
    if chars.is_empty() {
        return Vec2U::ZERO;
    }

    let mut width = 0;
    let mut x_offset = 0;

    let font_metrics = font.metrics();

    range_for!(i in 0..chars.len() => {
        width += x_offset;
        x_offset = font_metrics.letter_spacing as usize;
        let c = chars[i] as char;
        if let Some(letter) = font.get(c) {
            width += letter.size().x;
        } else {
            width += font_metrics.space_width as usize;
        }
    });

    Vec2U::new(width, CHAR_Y)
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
