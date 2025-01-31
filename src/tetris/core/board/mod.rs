use thiserror::Error;

use super::block::BlockName;
use super::vector2i::Vector2I;

#[derive(Error, Debug, PartialEq, Eq)]
pub enum BoardError {
    #[error("Trying to insert block which is out of bounds (at: {0:?})")]
    OutOfBounds(Vector2I),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Board<const X: usize, const Y: usize> {
    points: [[Option<BlockName>; X]; Y],
}

impl<const X: usize, const Y: usize> Default for Board<X, Y> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const X: usize, const Y: usize> Board<X, Y> {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            points: [[None; X]; Y],
        }
    }

    #[must_use]
    pub const fn get_points(&self) -> &[[Option<BlockName>; X]; Y] {
        &self.points
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.points.iter().all(|r| r.iter().all(Option::is_none))
    }

    #[must_use]
    pub fn points_are_valid(&self, points: &[Vector2I]) -> bool {
        points
            .iter()
            .all(|pos| self.at(*pos).is_some_and(Option::is_none))
    }

    pub fn insert_block(
        &mut self,
        points: &[Vector2I],
        block_name: BlockName,
    ) -> Result<(), BoardError> {
        points.iter().try_for_each(|p| self.insert(*p, block_name))
    }

    pub fn collapse_lines(&mut self) -> Vec<usize> {
        let line_indices = self.get_line_indices();
        self.remove_lines(&line_indices);
        self.collapse(&line_indices);
        line_indices
    }

    fn insert(
        &mut self,
        position: Vector2I,
        block_name: BlockName,
    ) -> Result<(), BoardError> {
        if let Some(cell) = self.at_mut(position) {
            *cell = Some(block_name);
            return Ok(());
        }
        Err(BoardError::OutOfBounds(position))
    }

    fn at(&self, position: Vector2I) -> Option<&Option<BlockName>> {
        #[allow(clippy::cast_sign_loss)]
        self.points
            .get(position.y as usize)?
            .get(position.x as usize)
    }

    fn at_mut(&mut self, position: Vector2I) -> Option<&mut Option<BlockName>> {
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

        let mut line_indices_iter = line_indices.iter().rev();
        let mut destination_i = *line_indices_iter.next().unwrap();

        for src_i in (0..destination_i).rev() {
            if let Some(i) = line_indices_iter.clone().next() {
                if src_i == *i {
                    line_indices_iter.next();
                    continue;
                }
            }
            self.points[destination_i] = self.points[src_i];
            destination_i -= 1;
        }
        self.remove_line(0);
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use test_case::test_case;

    use super::*;
    use crate::core::utils::create_points;

    macro_rules! px {
        (I) => {
            Some(BlockName::I)
        };
        (O) => {
            Some(BlockName::O)
        };
        (Z) => {
            Some(BlockName::Z)
        };
        (S) => {
            Some(BlockName::S)
        };
        (T) => {
            Some(BlockName::T)
        };
        (J) => {
            Some(BlockName::J)
        };
        (L) => {
            Some(BlockName::L)
        };
        (_) => {
            None
        };
    }

    #[test]
    fn test_new() {
        let board = Board::<2, 4>::new();
        let expected_points = [[None, None]; 4];

        assert_eq!(board.get_points(), &expected_points);
    }

    #[test]
    fn test_is_empty() {
        let mut board = Board::<2, 4>::new();
        assert_eq!(board.is_empty(), true);
        board
            .insert_block(&create_points([(0, 0)]), BlockName::L)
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
            [px!(I), px!(_), px!(J)],
            [px!(_), px!(O), px!(_)],
            [px!(_), px!(_), px!(L)],
        ];
        let board = Board {
            points: board_points,
        };

        assert_eq!(board.points_are_valid(&points), expected);
    }

    #[test_case(
        [
            [px!(_)],
        ],
        create_points([(1, 0)]),
        BlockName::T,
        Err(BoardError::OutOfBounds(Vector2I::new(1, 0))),
        [
            [px!(_)],
        ];
        "out of bounds"
    )]
    #[test_case(
        [
            [px!(_), px!(_), px!(J)],
            [px!(_), px!(_), px!(_)],
            [px!(O), px!(_), px!(Z)],
            [px!(_), px!(Z), px!(S)],
            [px!(T), px!(_), px!(L)],
        ],
        create_points([(1, 2), (1, 3), (1, 4)]),
        BlockName::I,
        Ok(()),
        [
            [px!(_), px!(_), px!(J)],
            [px!(_), px!(_), px!(_)],
            [px!(O), px!(I), px!(Z)],
            [px!(_), px!(I), px!(S)],
            [px!(T), px!(I), px!(L)],
        ];
        "in bounds"
    )]
    fn test_insert_block<const X: usize, const Y: usize, const N: usize>(
        points: [[Option<BlockName>; X]; Y],
        block_points: [Vector2I; N],
        block_name: BlockName,
        expected_result: Result<(), BoardError>,
        expected_points: [[Option<BlockName>; X]; Y],
    ) {
        let mut board = Board { points };
        let result = board.insert_block(&block_points, block_name);

        assert_eq!(result, expected_result);
        assert_eq!(board.points, expected_points);
    }

    #[test_case(
        [
            [px!(_), px!(_), px!(J)],
            [px!(J), px!(L), px!(_)],
            [px!(O), px!(_), px!(Z)],
            [px!(_), px!(Z), px!(S)],
            [px!(T), px!(O), px!(_)],
        ],
        vec![],
        [
            [px!(_), px!(_), px!(J)],
            [px!(J), px!(L), px!(_)],
            [px!(O), px!(_), px!(Z)],
            [px!(_), px!(Z), px!(S)],
            [px!(T), px!(O), px!(_)],
        ];
        "without lines"
    )]
    #[test_case(
        [
            [px!(_), px!(_), px!(J)],
            [px!(J), px!(L), px!(L)],
            [px!(O), px!(_), px!(Z)],
            [px!(I), px!(Z), px!(S)],
            [px!(T), px!(O), px!(L)],
        ],
        vec![1, 3, 4],
        [
            [px!(_), px!(_), px!(_)],
            [px!(_), px!(_), px!(_)],
            [px!(O), px!(_), px!(Z)],
            [px!(_), px!(_), px!(J)],
            [px!(O), px!(_), px!(Z)],
        ];
        "with lines"
    )]
    fn test_collapse_lines<const X: usize, const Y: usize>(
        points: [[Option<BlockName>; X]; Y],
        expected_line_indices: Vec<usize>,
        expected_points: [[Option<BlockName>; X]; Y],
    ) {
        let mut board = Board { points };
        let line_indices = board.collapse_lines();

        assert_eq!(line_indices, expected_line_indices);
        assert_eq!(board.points, expected_points);
    }
}
