mod getter_mock;
mod matching_field;

use std::cell::RefCell;
use std::collections::HashMap;

pub use getter_mock::*;
pub use matching_field::*;

use crate::core::Vector2I;
use crate::core::game::block::BlockName;
use crate::core::game::board::{Board, BoardError};

type MatchingFields<'a, T> = RefCell<HashMap<T, MatchingField<'a>>>;

pub struct BoardMock<'a, const BLOCK_SIZE: usize> {
    is_empty: GetterMock<bool>,
    points_are_valid: MatchingFields<'a, [Vector2I; BLOCK_SIZE]>,
    collapse_lines: GetterMock<Vec<usize>>,
}

impl<'a, const BLOCK_SIZE: usize> BoardMock<'a, BLOCK_SIZE> {
    #[must_use]
    pub fn new<const X: usize, const Y: usize, const Z: usize>(
        is_empty: [bool; X],
        points_are_valid: [([Vector2I; BLOCK_SIZE], &'a [usize]); Y],
        collapse_lines: [Vec<usize>; Z],
    ) -> Self {
        Self {
            is_empty: create_getter_mock(is_empty),
            points_are_valid: RefCell::new(
                points_are_valid
                    .into_iter()
                    .map(|(p, i)| (p, MatchingField::new(i)))
                    .collect::<HashMap<_, _>>(),
            ),
            collapse_lines: create_getter_mock(collapse_lines),
        }
    }
}

impl<const X: usize, const Y: usize, const BLOCK_SIZE: usize> Board<X, Y>
    for BoardMock<'_, BLOCK_SIZE>
{
    fn get_fields(&self) -> &[[Option<BlockName>; X]; Y] {
        &[[None; X]; Y]
    }

    fn is_empty(&self) -> bool {
        get_value(&self.is_empty)
    }

    fn points_are_valid(&self, points: &[Vector2I]) -> bool {
        if let Some(field) = self.points_are_valid.borrow_mut().get_mut(points)
        {
            return field.matches();
        }
        false
    }

    fn insert_block(
        &mut self,
        _points: &[Vector2I],
        _block_name: BlockName,
    ) -> Result<(), BoardError> {
        Ok(())
    }

    fn collapse_lines(&mut self) -> Vec<usize> {
        get_value(&self.collapse_lines)
    }
}
