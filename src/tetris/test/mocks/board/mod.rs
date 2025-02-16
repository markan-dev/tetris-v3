use std::cell::RefCell;

use crate::core::{
    Vector2I,
    game::{
        block::BlockName,
        board::{Board, BoardError},
    },
};

type Field<T> = RefCell<Vec<T>>;

pub struct BoardMock {
    is_empty: Field<bool>,
    points_are_valid: Field<bool>,
    collapse_lines: Field<Vec<usize>>,
}

impl BoardMock {
    #[must_use]
    pub fn new(
        is_empty: &[bool],
        points_are_valid: &[bool],
        collapse_lines: &[Vec<usize>],
    ) -> Self {
        Self {
            is_empty: create_field(is_empty),
            points_are_valid: create_field(points_are_valid),
            collapse_lines: create_field(collapse_lines),
        }
    }
}

fn create_field<T>(values: &[T]) -> Field<T>
where
    T: Clone,
{
    RefCell::new(values.into())
}

fn get_value<T>(field: &Field<T>) -> T
where
    T: Default + Clone,
{
    if field.borrow().is_empty() {
        Default::default()
    } else {
        let mut field = field.borrow_mut();
        field.rotate_left(1);
        field.last().unwrap().clone()
    }
}

impl<const X: usize, const Y: usize> Board<X, Y> for BoardMock {
    fn get_fields(&self) -> &[[Option<BlockName>; X]; Y] {
        &[[None; X]; Y]
    }

    fn is_empty(&self) -> bool {
        get_value(&self.is_empty)
    }

    fn points_are_valid(&self, _points: &[Vector2I]) -> bool {
        get_value(&self.points_are_valid)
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
