use crate::const_for;
use crate::math::{Point, Rect, Size};
use crate::ui::Transparent;

#[must_use]
pub const fn buf_content<T, const X: usize, const Y: usize>(
    buf: &[[T; X]; Y],
) -> Rect
where
    T: const Transparent,
{
    if X == 0 || Y == 0 {
        return Rect::EMPTY;
    }
    let mut min = Point::MAX;
    let mut max = Point::MIN;

    const_for!(y in 0..Y => {
        const_for!(x in 0..X => {
            let position = Point::new(x as i32, y as i32);
            if !buf[position].is_transparent() {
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
