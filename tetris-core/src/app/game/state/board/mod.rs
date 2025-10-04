use arrayvec::ArrayVec;

use crate::app::game::block::BlockId;
use crate::math::{Vec2I, Vec2U};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board<const X: usize, const Y: usize> {
    buf: [[Option<BlockId>; X]; Y],
}

impl<const X: usize, const Y: usize> Board<X, Y> {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            buf: [[None; _]; _],
        }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.buf.iter().all(|r| r.iter().all(Option::is_none))
    }

    #[must_use]
    pub const fn buf(&self) -> &[[Option<BlockId>; X]; Y] {
        &self.buf
    }

    #[must_use]
    pub fn points_valid(&self, points: &[Vec2I]) -> bool {
        points.iter().all(|p| {
            if Vec2U::new(X, Y).valid_pos(*p) {
                let Vec2U { x, y } = p.as_vec2u();
                return self.buf[y][x].is_none();
            }
            false
        })
    }

    pub fn insert<const BLOCK_CUBE_C: usize>(
        &mut self,
        points: [Vec2I; BLOCK_CUBE_C],
        id: BlockId,
    ) -> ArrayVec<usize, BLOCK_CUBE_C> {
        for point in points {
            let Vec2U { x, y } = point.as_vec2u();
            self.buf[y][x] = Some(id);
        }
        let line_indices = self
            .buf
            .iter()
            .enumerate()
            .filter_map(|(i, line)| {
                line.iter().all(Option::is_some).then_some(i)
            })
            .collect::<ArrayVec<_, _>>();
        if !(line_indices.is_empty() || X == 0 || Y == 0) {
            let mut indices = line_indices.iter().rev().peekable();
            let mut destination_i = *indices.next().unwrap();

            for src_i in (0..destination_i).rev() {
                if let Some(i) = indices.peek()
                    && src_i == **i
                {
                    indices.next();
                    continue;
                }
                self.buf[destination_i] = self.buf[src_i];
                self.buf[src_i].fill(None);
                destination_i -= 1;
            }
            self.buf[0].fill(None);
        }
        line_indices
    }
}

impl<const X: usize, const Y: usize> Default for Board<X, Y> {
    fn default() -> Self {
        Self::new()
    }
}
