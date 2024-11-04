use super::{BlockName, Board};

pub struct BoardMock {}

impl BoardMock {
    pub fn new() -> Self {
        BoardMock {}
    }
}

impl<const X: usize, const Y: usize> Board<X, Y> for BoardMock {
    fn get_points(&self) -> &[[Option<BlockName>; X]; Y] {
        unimplemented!()
    }

    fn points_are_valid(&self, points: &[super::Vector2I]) -> bool {
        unimplemented!()
    }

    fn insert_block(
        &mut self,
        points: &[super::Vector2I],
        block_name: &BlockName,
    ) -> Result<(), super::BoardError> {
        unimplemented!()
    }

    fn collapse_lines(&mut self) -> Vec<usize> {
        unimplemented!()
    }
}
