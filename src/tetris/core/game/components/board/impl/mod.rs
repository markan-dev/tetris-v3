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

    fn create_board_points<const X: usize, const Y: usize>(
        input: &str,
    ) -> [[Option<BlockId>; X]; Y] {
        let mut points = [[None; X]; Y];
        let input_points = input.trim().lines().map(|r| {
            r.split_whitespace()
                .map(|e| e.parse().map_or(None, |id| Some(BlockId(id))))
        });
        for (y, row) in input_points.enumerate() {
            for (x, id) in row.enumerate() {
                points[y][x] = id;
            }
        }
        points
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
        let board_points = create_board_points::<3, 3>(
            "
            0 _ 0
            _ 0 _
            _ _ 0
            ",
        );
        let board = BoardImpl {
            points: board_points,
        };

        assert_eq!(board.points_are_valid(&points), expected);
    }

    #[test_case(
        create_board_points::<1, 1>("_"),
        create_points([(1, 0)]),
        BlockId(1),
        &Err(BoardError::OutOfBounds((1, 0).into())),
        create_board_points("_");
        "out of bounds"
    )]
    #[test_case(
        create_board_points::<3, 5>("
            _ _ 3
            _ _ _
            2 _ 4
            _ 4 6
            1 _ 5
        "),
        create_points([(1, 2), (1, 3), (1, 4)]),
        BlockId(0),
        &Ok(()),
        create_board_points::<3, 5>("
            _ _ 3
            _ _ _
            2 0 4
            _ 0 6
            1 0 5
        ");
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
        create_board_points::<3, 5>("
            _ _ 1
            1 0 _
            4 _ 5
            _ 5 3
            6 4 _
        "),
        create_board_points("
            _ _ 1
            1 0 _
            4 _ 5
            _ 5 3
            6 4 _
        "),
        &[];
        "without lines"
    )]
    #[test_case(
        create_board_points::<3, 5>("
            _ _ 1
            1 0 0
            4 _ 2
            5 2 3
            6 4 0
        "),
        create_board_points("
            _ _ _
            _ _ _
            _ _ _
            _ _ 1
            4 _ 2
        "),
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

        assert_eq!(line_indices, expected_line_indices);
        assert_eq!(board.points, expected_points);
    }
}
