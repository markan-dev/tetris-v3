use tetris_core::arrayvec::ArrayVec;
use tetris_core::game::Board;
use tetris_core::game::block::BlockId;
use tetris_core::math::{Vec2I, Vec2U};

#[derive(Clone, Debug)]
pub struct BoardImpl;

impl<const X: usize, const Y: usize, const BLOCK_CUBE_C: usize>
    Board<X, Y, BLOCK_CUBE_C> for BoardImpl
{
    fn is_empty(&self, buf: &[[Option<BlockId>; X]; Y]) -> bool {
        buf.iter().all(|r| r.iter().all(Option::is_none))
    }

    fn points_valid(
        &self,
        buf: &[[Option<BlockId>; X]; Y],
        points: &[Vec2I],
    ) -> bool {
        points.iter().all(|p| {
            if Vec2U::new(X, Y).valid_pos(*p) {
                let Vec2U { x, y } = p.as_vec2u();
                return buf[y][x].is_none();
            }
            false
        })
    }

    fn insert(
        &self,
        buf: &mut [[Option<BlockId>; X]; Y],
        points: [Vec2I; BLOCK_CUBE_C],
        id: BlockId,
    ) -> tetris_core::arrayvec::ArrayVec<usize, BLOCK_CUBE_C> {
        for point in points {
            let Vec2U { x, y } = point.as_vec2u();
            buf[y][x] = Some(id);
        }
        let line_indices = buf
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
                buf[destination_i] = buf[src_i];
                buf[src_i].fill(None);
                destination_i -= 1;
            }
            buf[0].fill(None);
        }
        line_indices
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn test_is_empty() {
        todo!()
    }

    #[test]
    fn test_points_valid() {
        todo!()
    }

    #[test]
    fn test_insert() {
        todo!()
    }
}
