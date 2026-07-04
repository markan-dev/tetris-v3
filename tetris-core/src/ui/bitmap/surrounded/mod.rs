use crate::const_for;
use crate::math::Point;
use crate::ui::Transparent;
use crate::ui::bitmap::Bitmap;

#[must_use]
pub const fn surrounded<const X: usize, const Y: usize>(
    position: Point,
    bitmap: &Bitmap<X, Y>,
) -> bool {
    if position.x == 0
        || position.x == (X - 1) as i32
        || position.y == 0
        || position.y == (Y - 1) as i32
    {
        return false;
    }
    const_for!(y in 0..3 => {
        const_for!(x in 0..3 => {
            let offset = Point::new(x, y);
            let neighbour_pos = position + offset - Point::ONE;
            if neighbour_pos != position
                && bitmap[neighbour_pos].is_transparent()
            {
                return false;
            }
        });
    });
    true
}
