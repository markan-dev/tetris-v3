use const_for::const_for;

use crate::constants::BORDER_COUNT;
use crate::features::bitmap::Area;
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
    let position = pixel_position.sub(Vec2U::square(1));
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
    width: usize,
    bitmap_size: Vec2U,
) -> [Area; BORDER_COUNT] {
    if width >= bitmap_size.x / 2 || width >= bitmap_size.y / 2 {
        return [
            Area::full(bitmap_size),
            Area::EMPTY,
            Area::EMPTY,
            Area::EMPTY,
        ];
    }
    let h_border = Area::new(Vec2U::ZERO, Vec2U::new(bitmap_size.x, width));
    let v_border = Area::new(
        Vec2U::new(0, width),
        Vec2U::new(width, bitmap_size.y - 2 * width),
    );
    [
        h_border,
        h_border.translated(Vec2U::new(0, bitmap_size.y - width)),
        v_border,
        v_border.translated(Vec2U::new(bitmap_size.x - width, 0)),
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
