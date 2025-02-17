use super::{Board, BoardError};
use crate::core::Vector2I;
use crate::core::game::block::BlockId;

#[derive(Debug, PartialEq, Eq)]
pub struct BoardImpl<const X: usize, const Y: usize> {
    points: [[Option<BlockId>; X]; Y],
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

    fn insert(
        &mut self,
        position: Vector2I,
        block_id: BlockId,
    ) -> Result<(), BoardError> {
        if let Some(cell) = self.at_mut(position) {
            *cell = Some(block_id);
            return Ok(());
        }
        Err(BoardError::OutOfBounds(position))
    }

    fn at(&self, position: Vector2I) -> Option<&Option<BlockId>> {
        #[allow(clippy::cast_sign_loss)]
        self.points
            .get(position.y as usize)?
            .get(position.x as usize)
    }

    fn at_mut(&mut self, position: Vector2I) -> Option<&mut Option<BlockId>> {
        #[allow(clippy::cast_sign_loss)]
        self.points
            .get_mut(position.y as usize)?
            .get_mut(position.x as usize)
    }

    fn get_line_indices(&self) -> Vec<usize> {
        self.points
            .iter()
            .enumerate()
            .filter_map(|(i, line)| {
                line.iter().all(Option::is_some).then_some(i)
            })
            .collect()
    }

    fn remove_lines(&mut self, indices: &[usize]) {
        indices.iter().for_each(|p| self.remove_line(*p));
    }

    fn remove_line(&mut self, position: usize) {
        self.points[position].fill(None);
    }

    fn collapse(&mut self, line_indices: &[usize]) {
        if line_indices.is_empty() {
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
            self.remove_line(src_i);
            destination_i -= 1;
        }
        self.remove_line(0);
    }
}

impl<const X: usize, const Y: usize> Board<X, Y> for BoardImpl<X, Y> {
    fn get_fields(&self) -> &[[Option<BlockId>; X]; Y] {
        &self.points
    }

    fn is_empty(&self) -> bool {
        self.points.iter().all(|r| r.iter().all(Option::is_none))
    }

    fn points_are_valid(&self, points: &[Vector2I]) -> bool {
        points
            .iter()
            .all(|pos| self.at(*pos).is_some_and(Option::is_none))
    }

    fn insert_block(
        &mut self,
        points: &[Vector2I],
        block_id: BlockId,
    ) -> Result<(), BoardError> {
        points.iter().try_for_each(|p| self.insert(*p, block_id))
    }

    fn collapse_lines(&mut self) -> Vec<usize> {
        let line_indices = self.get_line_indices();
        self.remove_lines(&line_indices);
        self.collapse(&line_indices);
        line_indices
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use test_case::test_case;

    use super::*;
    use crate::core::utils::create_points;

    macro_rules! px {
        ($id:literal) => {
            Some(BlockId($id))
        };
        (_) => {
            None
        };
    }

    #[test]
    fn test_new() {
        let board = BoardImpl::<2, 4>::new();
        let expected_points = [[None, None]; 4];

        assert_eq!(board.get_fields(), &expected_points);
    }

    #[test]
    fn test_is_empty() {
        let mut board = BoardImpl::<2, 4>::new();
        assert_eq!(board.is_empty(), true);
        board
            .insert_block(&create_points([(0, 0)]), BlockId(0))
            .unwrap();
        assert_eq!(board.is_empty(), false);
    }

    #[test_case(
        create_points([(10, 4), (0, 1)]),
        false;
        "out of bounds"
    )]
    #[test_case(
        create_points([(0, 0), (1, 0)]),
        false;
        "invalid"
    )]
    #[test_case(
        create_points([(1, 2), (0, 2)]),
        true;
        "valid"
    )]
    fn test_points_are_valid<const N: usize>(
        points: [Vector2I; N],
        expected: bool,
    ) {
        let board_points = [
            [px!(0), px!(_), px!(0)],
            [px!(_), px!(0), px!(_)],
            [px!(_), px!(_), px!(0)],
        ];
        let board = BoardImpl {
            points: board_points,
        };

        assert_eq!(board.points_are_valid(&points), expected);
    }

    #[test_case(
        [
            [px!(_)],
        ],
        create_points([(1, 0)]),
        BlockId(1),
        &Err(BoardError::OutOfBounds((1, 0).into())),
        [
            [px!(_)],
        ];
        "out of bounds"
    )]
    #[test_case(
        [
            [px!(_), px!(_), px!(3)],
            [px!(_), px!(_), px!(_)],
            [px!(2), px!(_), px!(4)],
            [px!(_), px!(4), px!(6)],
            [px!(1), px!(_), px!(5)],
        ],
        create_points([(1, 2), (1, 3), (1, 4)]),
        BlockId(0),
        &Ok(()),
        [
            [px!(_), px!(_), px!(3)],
            [px!(_), px!(_), px!(_)],
            [px!(2), px!(0), px!(4)],
            [px!(_), px!(0), px!(6)],
            [px!(1), px!(0), px!(5)],
        ];
        "in bounds"
    )]
    fn test_insert_block<const X: usize, const Y: usize, const N: usize>(
        points: [[Option<BlockId>; X]; Y],
        block_points: [Vector2I; N],
        block_id: BlockId,
        expected_result: &Result<(), BoardError>,
        expected_points: [[Option<BlockId>; X]; Y],
    ) {
        let mut board = BoardImpl { points };
        let result = board.insert_block(&block_points, block_id);

        assert_eq!(result, *expected_result);
        assert_eq!(board.points, expected_points);
    }

    #[test_case(
        [
            [px!(_), px!(_), px!(1)],
            [px!(1), px!(0), px!(_)],
            [px!(4), px!(_), px!(5)],
            [px!(_), px!(5), px!(3)],
            [px!(6), px!(4), px!(_)],
        ],
        &[],
        [
            [px!(_), px!(_), px!(1)],
            [px!(1), px!(0), px!(_)],
            [px!(4), px!(_), px!(5)],
            [px!(_), px!(5), px!(3)],
            [px!(6), px!(4), px!(_)],
        ];
        "without lines"
    )]
    #[test_case(
        [
            [px!(_), px!(_), px!(1)],
            [px!(1), px!(0), px!(0)],
            [px!(4), px!(_), px!(2)],
            [px!(5), px!(2), px!(3)],
            [px!(6), px!(4), px!(0)],
        ],
        &[1, 3, 4],
        [
            [px!(_), px!(_), px!(_)],
            [px!(_), px!(_), px!(_)],
            [px!(_), px!(_), px!(_)],
            [px!(_), px!(_), px!(1)],
            [px!(4), px!(_), px!(2)],
        ];
        "with lines"
    )]
    fn test_collapse_lines<const X: usize, const Y: usize>(
        points: [[Option<BlockId>; X]; Y],
        expected_line_indices: &[usize],
        expected_points: [[Option<BlockId>; X]; Y],
    ) {
        let mut board = BoardImpl { points };
        let line_indices = board.collapse_lines();

        assert_eq!(line_indices, expected_line_indices);
        assert_eq!(board.points, expected_points);
    }
}
