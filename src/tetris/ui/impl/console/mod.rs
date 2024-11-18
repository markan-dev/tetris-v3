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

    const EMPTY_PIXEL: &str = " ⚬";
    const FILLED_PIXEL: &str = " ●";
    const SQUARE_SIZE: usize = 3;

    fn render_blocks(block_names: &[Option<BlockName>]) -> String {
        (block_names
            .iter()
            .map(|&point| Self::create_pixel(point).repeat(Self::SQUARE_SIZE))
            .collect::<String>()
            + "\r\n")
            .repeat(Self::SQUARE_SIZE)
    }

    fn create_pixel(point: Option<BlockName>) -> &'static str {
        point.map_or(Self::EMPTY_PIXEL, |_| Self::FILLED_PIXEL)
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

    fn draw_next_blocks(&mut self, _blocks: &[(BlockName, &[Vector2I])]) {}

    fn render(&self) {
        clear().unwrap();
        for row in self.buffer {
            print!("{}", Self::render_blocks(&row));
        }
    }
}
