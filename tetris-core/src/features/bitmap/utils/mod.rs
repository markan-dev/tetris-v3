use const_for::const_for;

use crate::constants::BORDER_COUNT;
use crate::features::bitmap::style::{BorderStyle, FontStyle};
use crate::features::bitmap::{Area, Font};
use crate::ui::ColorId;
use crate::{Vec2I, Vec2U};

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
    const_for!(y in 0..3 => {
        const_for!(x in 0..3 => {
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
pub const fn border_areas(
    style: &BorderStyle,
    bitmap_size: Vec2U,
) -> [Area; BORDER_COUNT] {
    if style.width >= bitmap_size.x / 2 || style.width >= bitmap_size.y / 2 {
        return [
            Area::full(bitmap_size),
            Area::EMPTY,
            Area::EMPTY,
            Area::EMPTY,
        ];
    }
    let h_border =
        Area::new(Vec2U::ZERO, Vec2U::new(bitmap_size.x, style.width));
    let v_border = Area::new(
        Vec2U::new(0, style.width),
        Vec2U::new(style.width, bitmap_size.y - 2 * style.width),
    );
    [
        h_border,
        h_border.translated(Vec2U::new(0, bitmap_size.y - style.width)),
        v_border,
        v_border.translated(Vec2U::new(bitmap_size.x - style.width, 0)),
    ]
}

#[must_use]
pub const fn buf_area<const X: usize, const Y: usize>(
    buf: &[[Option<ColorId>; X]; Y],
) -> Area {
    if X == 0 || Y == 0 {
        return Area::EMPTY;
    }
    let mut min = Vec2U::MAX;
    let mut max = Vec2U::MIN;

    const_for!(y in 0..Y => {
        const_for!(x in 0..X => {
            if buf[y][x].is_some() {
                let position = Vec2U::new(x, y);
                min = min.min(position);
                max = max.max(position);
            }
        });
    });
    if min.eq(Vec2U::MAX) {
        return Area::EMPTY;
    }
    Area::new(min, Vec2U::new(max.x + 1 - min.x, max.y + 1 - min.y))
}

#[must_use]
pub const fn block_area_size(points: &[Vec2I]) -> Vec2U {
    if points.is_empty() {
        return Vec2U::ZERO;
    }

    let mut min = Vec2I::MAX;
    let mut max = Vec2I::MIN;

    const_for!(i in 0..points.len() => {
        let point = points[i];
        min = min.min(point);
        max = max.max(point);
    });

    Vec2I::new(max.x + 1 - min.x, max.y + 1 - min.y).as_vec2u()
}

#[must_use]
pub const fn block_offset(points: &[Vec2I]) -> Vec2I {
    if points.is_empty() {
        return Vec2I::ZERO;
    }
    let mut offset = Vec2I::MAX;

    const_for!(i in 0..points.len() => {
        offset = offset.min(points[i]);
    });

    offset
}

#[must_use]
pub const fn text_area<
    const CHAR_X: usize,
    const CHAR_Y: usize,
    const N: usize,
>(
    text: &str,
    font: &Font<CHAR_X, CHAR_Y, N>,
    style: &FontStyle,
) -> Area {
    let chars = text.as_bytes();
    if chars.is_empty() {
        return Area::EMPTY;
    }

    let mut width = 0;

    const_for!(i in 0..chars.len() => {
        let c = chars[i] as char;
        if c != ' ' && let Some(letter) = font.get(c) {
            width += letter.area.size.x;
        } else {
            width += style.space_width;
        }
        width += style.gap;
    });

    width -= style.gap;

    Area::full(Vec2U::new(width, CHAR_Y))
}
