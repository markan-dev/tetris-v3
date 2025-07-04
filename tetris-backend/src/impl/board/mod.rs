use core::ops::{Index, IndexMut};

use tetris_core::arrayvec::ArrayVec;
use tetris_core::block::BlockId;
use tetris_core::{Board, BoardError, Vec2I, Vec2U};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardImpl<const X: usize, const Y: usize> {
    buf: [[Option<BlockId>; X]; Y],
}

impl<const X: usize, const Y: usize> Default for BoardImpl<X, Y> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const X: usize, const Y: usize> BoardImpl<X, Y> {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            buf: [[None; X]; Y],
        }
    }

    fn collapse(&mut self, line_indices: &[usize]) {
        if line_indices.is_empty() || X == 0 || Y == 0 {
            return;
        }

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
}

impl<const X: usize, const Y: usize> Board<X, Y> for BoardImpl<X, Y> {
    fn points(&self) -> &[[Option<BlockId>; X]; Y] {
        &self.buf
    }

    fn is_empty(&self) -> bool {
        self.points().iter().all(|r| r.iter().all(Option::is_none))
    }

    fn points_valid(&self, points: &[Vec2I]) -> bool {
        points.iter().all(|p| {
            Vec2U::new(X, Y).valid_position(*p) && self[p.as_vec2u()].is_none()
        })
    }

    fn insert_block(&mut self, points: &[Vec2I], block_id: BlockId) {
        for p in points {
            self[p.as_vec2u()] = Some(block_id);
        }
    }

    fn collapse_lines(&mut self) -> ArrayVec<usize, Y> {
        let line_indices = self
            .buf
            .iter()
            .enumerate()
            .filter_map(|(i, line)| {
                line.iter().all(Option::is_some).then_some(i)
            })
            .collect::<ArrayVec<_, Y>>();
        line_indices.iter().for_each(|p| self.buf[*p].fill(None));
        self.collapse(&line_indices);
        line_indices
    }
}

impl<const X: usize, const Y: usize> Index<Vec2U> for BoardImpl<X, Y> {
    type Output = Option<BlockId>;

    fn index(&self, position: Vec2U) -> &Self::Output {
        self.buf
            .get(position.y)
            .and_then(|r| r.get(position.x))
            .ok_or(BoardError::IndexOutOfRange(position))
            .unwrap()
    }
}

impl<const X: usize, const Y: usize> IndexMut<Vec2U> for BoardImpl<X, Y> {
    fn index_mut(&mut self, position: Vec2U) -> &mut Self::Output {
        self.buf
            .get_mut(position.y)
            .and_then(|r| r.get_mut(position.x))
            .ok_or(BoardError::IndexOutOfRange(position))
            .unwrap()
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use test_case::test_case;
    use tetris_core::points;

    use super::*;

    macro_rules! board {
        ( $( [$( $id:tt )+] )* ) => {
            $crate::r#impl::BoardImpl {
                buf: [$(
                    [$(
                        board!($id)
                    ),+]
                ),*]
            }
        };
        ($id:expr) => {
            Some(BlockId($id))
        };
        (.) => {
            None
        };
    }

    #[test]
    fn test_new() {
        let board = board!(
            [. .]
            [. .]
            [. .]
            [. .]
        );
        let expected_points = [[None, None]; 4];

        assert_eq!(board.points(), &expected_points);
    }

    #[test]
    fn test_is_empty() {
        let mut board = BoardImpl::<2, 4>::new();
        assert_eq!(board.is_empty(), true);
        board.insert_block(&points![(0, 0)], BlockId(0));
        assert_eq!(board.is_empty(), false);
    }

    #[test_case(
        points![(10, 4), (0, 1)],
        false;
        "out of bounds"
    )]
    #[test_case(
        points![(0, 0), (1, 0)],
        false;
        "invalid"
    )]
    #[test_case(
        points![(1, 2), (0, 2)],
        true;
        "valid"
    )]
    fn test_points_valid<const N: usize>(points: [Vec2I; N], expected: bool) {
        let board = board!(
            [0 . 0]
            [. 0 .]
            [. . 0]
        );

        assert_eq!(board.points_valid(&points), expected);
    }

    #[test_case(
        board!(
            [. . 3]
            [. . .]
            [2 . 4]
            [. 4 6]
            [1 . 5]
        ),
        points![(1, 2), (1, 3), (1, 4)],
        BlockId(0),
        &board!(
            [. . 3]
            [. . .]
            [2 0 4]
            [. 0 6]
            [1 0 5]
        );
        "in bounds"
    )]
    fn test_insert_block<const X: usize, const Y: usize, const N: usize>(
        mut board: BoardImpl<X, Y>,
        block_points: [Vec2I; N],
        block_id: BlockId,
        expected: &BoardImpl<X, Y>,
    ) {
        board.insert_block(&block_points, block_id);

        assert_eq!(&board, expected);
    }

    #[test_case(
        board!(
            [. . 1]
            [1 0 .]
            [4 . 5]
            [. 5 3]
            [6 4 .]
        ),
        &board!(
            [. . 1]
            [1 0 .]
            [4 . 5]
            [. 5 3]
            [6 4 .]
        ),
        &[];
        "without lines"
    )]
    #[test_case(
        board!(
            [. . 1]
            [1 0 0]
            [4 . 2]
            [5 2 3]
            [6 4 0]
        ),
        &board!(
            [. . .]
            [. . .]
            [. . .]
            [. . 1]
            [4 . 2]
        ),
        &[1, 3, 4];
        "with lines"
    )]
    fn test_collapse_lines<const X: usize, const Y: usize>(
        mut board: BoardImpl<X, Y>,
        expected: &BoardImpl<X, Y>,
        expected_line_indices: &[usize],
    ) {
        let line_indices = board.collapse_lines();

        assert_eq!(&line_indices, expected_line_indices);
        assert_eq!(&board, expected);
    }
}
