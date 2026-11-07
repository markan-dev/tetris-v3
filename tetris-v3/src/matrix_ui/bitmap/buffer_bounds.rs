use const_for::const_for;

use crate::core::math::{Point, Rect, Size};

#[must_use]
pub const fn buffer_bounds<T, const X: usize, const Y: usize>(
    buf: &[[Option<T>; X]; Y],
) -> Rect {
    if X == 0 || Y == 0 {
        return Rect::EMPTY;
    }

    let mut min = Point::new(i32::MAX, i32::MAX);
    let mut max = Point::new(i32::MIN, i32::MIN);

    const_for!(y in 0..Y => {
        const_for!(x in 0..X => {
            let position = Point::new(x as i32, y as i32);
            if buf[position].is_some() {
                min = min.min(position);
                max = max.max(position);
            }
        });
    });

    if min == Point::new(i32::MAX, i32::MAX) {
        return Rect::EMPTY;
    }

    let x = (max.x + 1 - min.x) as usize;
    let y = (max.y + 1 - min.y) as usize;
    let size = Size::new(x, y);

    Rect::new(min, size)
}
