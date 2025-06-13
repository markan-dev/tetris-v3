use std::ops::{Index, IndexMut};

use arrayvec::ArrayVec;
use thiserror::Error;

use super::Board;
use crate::core::block::BlockId;
use crate::core::{Vec2I, Vec2U};

#[derive(Debug, PartialEq, Eq)]
pub struct BoardImpl<const X: usize, const Y: usize> {
    points: [[Option<BlockId>; X]; Y],
}

#[derive(Error, Debug)]
enum BoardImplError {
    #[error("Index out of range: {0:?}")]
    IndexOutOfRange(Vec2I),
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
            points: [[None; X]; Y],
        }
    }

    fn collapse(&mut self, line_indices: &[usize]) {
        if line_indices.is_empty() || Y == 0 {
            return;
        }

        let mut indices = line_indices.iter().rev().peekable();
        let mut destination_i = *indices.next().unwrap();

        for src_i in (0..destination_i).rev() {
            if let Some(i) = indices.peek() {
                if src_i == **i {
                    indices.next();
                    continue;
                }
            }
            self.points[destination_i] = self.points[src_i];
            self.points[src_i].fill(None);
            destination_i -= 1;
        }
        self.points[0].fill(None);
    }
}

impl<const X: usize, const Y: usize> Board<X, Y> for BoardImpl<X, Y> {
    fn points(&self) -> &[[Option<BlockId>; X]; Y] {
        &self.points
    }

    fn is_empty(&self) -> bool {
        self.points().iter().all(|r| r.iter().all(Option::is_none))
    }

    #[allow(clippy::cast_possible_truncation)]
    fn points_valid(&self, points: &[Vec2I]) -> bool {
        points.iter().all(|&p| {
            Vec2U::new(X as u8, Y as u8).position_is_valid(p)
                && self[p].is_none()
        })
    }

    fn insert_block(&mut self, points: &[Vec2I], block_id: BlockId) {
        points.iter().for_each(|p| self[*p] = Some(block_id));
    }

    fn collapse_lines(&mut self) -> ArrayVec<usize, Y> {
        let line_indices = self
            .points
            .iter()
            .enumerate()
            .filter_map(|(i, line)| {
                line.iter().all(Option::is_some).then_some(i)
            })
            .collect::<ArrayVec<_, Y>>();
        line_indices.iter().for_each(|p| self.points[*p].fill(None));
        self.collapse(&line_indices);
        line_indices
    }
}

impl<const X: usize, const Y: usize> Index<Vec2I> for BoardImpl<X, Y> {
    type Output = Option<BlockId>;

    #[allow(clippy::cast_sign_loss)]
    fn index(&self, pos: Vec2I) -> &Self::Output {
        self.points
            .get(pos.y as usize)
            .and_then(|r| r.get(pos.x as usize))
            .ok_or(BoardImplError::IndexOutOfRange(pos))
            .unwrap()
    }
}

impl<const X: usize, const Y: usize> IndexMut<Vec2I> for BoardImpl<X, Y> {
    #[allow(clippy::cast_sign_loss)]
    fn index_mut(&mut self, pos: Vec2I) -> &mut Self::Output {
        self.points
            .get_mut(pos.y as usize)
            .and_then(|r| r.get_mut(pos.x as usize))
            .ok_or(BoardImplError::IndexOutOfRange(pos))
            .unwrap()
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use test_case::test_case;

    use super::*;
    use crate::core::block::BlockId;
    use crate::points;

    macro_rules! px {
        ($id:expr) => {
            Some(BlockId($id))
        };
        (_) => {
            None
        };
    }

    macro_rules! board_points {
        ( $( [$( $id:tt )+] )* ) => {
            [$( [$( px!($id) ),+] ),*]
        };
    }

    #[test]
    fn test_new() {
        let board = BoardImpl::<2, 4>::new();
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
        let board = BoardImpl {
            points: board_points![
                [0 _ 0]
                [_ 0 _]
                [_ _ 0]
            ],
        };

        assert_eq!(board.points_valid(&points), expected);
    }

    #[test_case(
        board_points![
            [_ _ 3]
            [_ _ _]
            [2 _ 4]
            [_ 4 6]
            [1 _ 5]
        ],
        points![(1, 2), (1, 3), (1, 4)],
        BlockId(0),
        board_points![
            [_ _ 3]
            [_ _ _]
            [2 0 4]
            [_ 0 6]
            [1 0 5]
        ];
        "in bounds"
    )]
    fn test_insert_block<const X: usize, const Y: usize, const N: usize>(
        points: [[Option<BlockId>; X]; Y],
        block_points: [Vec2I; N],
        block_id: BlockId,
        expected_points: [[Option<BlockId>; X]; Y],
    ) {
        let mut board = BoardImpl { points };
        board.insert_block(&block_points, block_id);

        assert_eq!(board.points, expected_points);
    }

    #[test_case(
        board_points![
            [_ _ 1]
            [1 0 _]
            [4 _ 5]
            [_ 5 3]
            [6 4 _]
        ],
        board_points![
            [_ _ 1]
            [1 0 _]
            [4 _ 5]
            [_ 5 3]
            [6 4 _]
        ],
        &[];
        "without lines"
    )]
    #[test_case(
        board_points![
            [_ _ 1]
            [1 0 0]
            [4 _ 2]
            [5 2 3]
            [6 4 0]
        ],
        board_points![
            [_ _ _]
            [_ _ _]
            [_ _ _]
            [_ _ 1]
            [4 _ 2]
        ],
        &[1, 3, 4];
        "with lines"
    )]
    fn test_collapse_lines<const X: usize, const Y: usize>(
        points: [[Option<BlockId>; X]; Y],
        expected_points: [[Option<BlockId>; X]; Y],
        expected_line_indices: &[usize],
    ) {
        let mut board = BoardImpl { points };
        let line_indices = board.collapse_lines();

        assert_eq!(&line_indices, expected_line_indices);
        assert_eq!(board.points, expected_points);
    }
}
