use crate::tetris::{BlockName, Vector2I};

use super::Board;

#[derive(Debug, PartialEq, Eq)]
pub enum BoardError {
    OutOfBounds(Vector2I),
}

#[derive(Debug, PartialEq, Eq)]
pub struct BoardImpl<const X: usize, const Y: usize> {
    points: [[Option<BlockName>; X]; Y],
}

impl<const X: usize, const Y: usize> BoardImpl<X, Y> {
    pub fn new() -> Self {
        Self {
            points: [[None; X]; Y],
        }
    }

    fn insert(
        &mut self,
        position: &Vector2I,
        block_name: &BlockName,
    ) -> Result<(), BoardError> {
        if let Some(cell) = self.at_mut(position) {
            *cell = Some(*block_name);
            Ok(())
        } else {
            Err(BoardError::OutOfBounds(*position))
        }
    }

    fn at(&self, position: &Vector2I) -> Option<&Option<BlockName>> {
        self.points
            .get(position.y as usize)?
            .get(position.x as usize)
    }

    fn at_mut(
        &mut self,
        position: &Vector2I,
    ) -> Option<&mut Option<BlockName>> {
        self.points
            .get_mut(position.y as usize)?
            .get_mut(position.x as usize)
    }

    fn get_line_positions(&self) -> Vec<usize> {
        self.points
            .iter()
            .enumerate()
            .filter_map(|(i, line)| {
                line.iter().all(|pos| pos.is_some()).then_some(i)
            })
            .collect()
    }

    fn remove_lines(&mut self, line_positions: &[usize]) {
        line_positions.iter().for_each(|pos| self.remove_line(*pos));
    }

    fn remove_line(&mut self, position: usize) {
        self.points[position]
            .iter_mut()
            .for_each(|cell| *cell = None)
    }

    fn collapse(&mut self, line_positions: &[usize]) {
        if line_positions.is_empty() {
            return;
        }
        let mut line_positions_iter = line_positions.iter().rev();
        let mut destination_i = *line_positions_iter.next().unwrap();
        let mut line_i = line_positions_iter.next();

        for src_i in (0..destination_i).rev() {
            if let Some(&i) = line_i {
                if src_i == i {
                    line_i = line_positions_iter.next();
                    continue;
                }
            }
            self.points[destination_i] = self.points[src_i];
            destination_i -= 1;
        }
        self.remove_line(0);
    }
}

impl<const X: usize, const Y: usize> Board<X, Y> for BoardImpl<X, Y> {
    fn get_points(&self) -> &[[Option<BlockName>; X]; Y] {
        &self.points
    }

    fn points_are_valid(&self, points: &[Vector2I]) -> bool {
        points
            .iter()
            .all(|pos| self.at(pos).map_or(false, |pos| pos.is_none()))
    }

    fn insert_block(
        &mut self,
        points: &[Vector2I],
        block_name: &BlockName,
    ) -> Result<(), BoardError> {
        points
            .iter()
            .try_for_each(|pos| self.insert(pos, block_name))?;
        Ok(())
    }

    fn collapse_lines(&mut self) -> Vec<usize> {
        let line_positions = self.get_line_positions();
        self.remove_lines(&line_positions);
        self.collapse(&line_positions);
        line_positions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;
    use test_case::test_case;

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
    fn test_create_board() {
        let board = BoardImpl::<2, 4>::new();
        let expected = BoardImpl {
            points: [[None; 2]; 4],
        };

        assert_eq!(board, expected);
    }

    #[test]
    fn test_get_points() {
        let board = BoardImpl::<2, 4>::new();

        assert_eq!(board.get_points(), &board.points);
    }

    #[test_case(
        &Vector2I::create_points([(10, 4), (0, 1)]),
        false;
        "out of bounds"
    )]
    #[test_case(
        &Vector2I::create_points([(0, 0), (1, 0)]),
        false;
        "invalid"
    )]
    #[test_case(
        &Vector2I::create_points([(1, 2), (0, 2)]),
        true;
        "valid"
    )]
    fn test_points_are_valid(points: &[Vector2I], expected: bool) {
        let board = BoardImpl {
            points: [
                [px!(I), px!(_), px!(J)],
                [px!(_), px!(O), px!(_)],
                [px!(_), px!(_), px!(L)],
            ],
        };

        assert_eq!(board.points_are_valid(&points), expected);
    }

    #[test_case(
        [
            [px!(_)],
        ],
        &Vector2I::create_points([(1, 0)]),
        &BlockName::T,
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
        &Vector2I::create_points([(1, 2), (1, 3), (1, 4)]),
        &BlockName::I,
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
    fn test_insert_block<const X: usize, const Y: usize>(
        points: [[Option<BlockName>; X]; Y],
        block_points: &[Vector2I],
        block_name: &BlockName,
        expected_result: Result<(), BoardError>,
        expected_points: [[Option<BlockName>; X]; Y],
    ) {
        let mut board = BoardImpl { points };
        let result = board.insert_block(block_points, block_name);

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
        expected_line_positions: Vec<usize>,
        expected_points: [[Option<BlockName>; X]; Y],
    ) {
        let mut board = BoardImpl { points };
        let line_positions = board.collapse_lines();

        assert_eq!(line_positions, expected_line_positions);
        assert_eq!(board.points, expected_points);
    }
}
