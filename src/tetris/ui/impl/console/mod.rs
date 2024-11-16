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

    const EMPTY_CHAR: &str = "  ";
    const FILLED_CHAR: &str = " o";

    fn render_row(row: String) {
        print!("*{row} *\r\n");
    }

    fn render_vertical_border() {
        Self::render_row(" *".repeat(X));
    }

    fn get_row_content(row: &[Option<BlockName>; X]) -> String {
        row.iter()
            .map(|&point| Self::get_point_chars(point))
            .collect()
    }

    fn get_point_chars(point: Option<BlockName>) -> &'static str {
        point.map_or(Self::EMPTY_CHAR, |_| Self::FILLED_CHAR)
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
        for point in points {
            *self.at_mut(point).unwrap() = name
        }
    }

    fn render(&self) {
        clear().unwrap();
        Self::render_vertical_border();
        for row in self.buffer {
            Self::render_row(Self::get_row_content(&row))
        }
        Self::render_vertical_border();
    }
}
