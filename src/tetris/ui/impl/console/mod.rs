use crate::tetris::{BlockName, Ui, Vector2I};
use clearscreen::clear;

pub struct ConsoleUiImpl<const X: usize, const Y: usize> {
    buffer: [[Option<BlockName>; X]; Y],
}

impl<const X: usize, const Y: usize> ConsoleUiImpl<X, Y> {
    pub fn new() -> Self {
        Self {
            buffer: [[None; X]; Y],
        }
    }

    pub fn get_buffer(&self) -> &[[Option<BlockName>; X]; Y] {
        &self.buffer
    }

    fn render_row(row: &[Option<BlockName>; X]) {
        print!("| {} |\r\n", Self::get_row_content(row));
    }

    fn render_vertical_border() {
        print!("|{}|\r\n", "-".repeat(X * 2 + 2));
    }

    fn get_row_content(row: &[Option<BlockName>; X]) -> String {
        row.iter()
            .map(|&point| Self::get_point_chars(point))
            .collect()
    }

    fn get_point_chars(point: Option<BlockName>) -> &'static str {
        point.map_or(" .", |_| "[]")
    }

    fn at_mut(
        &mut self,
        position: &Vector2I,
    ) -> Option<&mut Option<BlockName>> {
        self.buffer
            .get_mut(position.y as usize)?
            .get_mut(position.x as usize)
    }
}

impl<const X: usize, const Y: usize> Ui<X, Y> for ConsoleUiImpl<X, Y> {
    fn draw_board(&mut self, board: &[[Option<BlockName>; X]; Y]) {
        self.buffer = *board;
    }

    fn draw_falling_block(
        &mut self,
        points: &[Vector2I],
        name: Option<BlockName>,
    ) {
        points
            .iter()
            .for_each(|point| *self.at_mut(point).unwrap() = name);
    }

    fn render(&self) {
        clear();
        Self::render_vertical_border();
        self.buffer.iter().for_each(|row| Self::render_row(row));
        Self::render_vertical_border();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;
    use test_case::test_case;

    #[test]
    fn test_draw_board() {
        todo!();
    }

    #[test]
    fn test_draw_block() {
        todo!();
    }

    #[test]
    fn test_render() {
        todo!();
    }
}
