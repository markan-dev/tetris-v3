use std::io::stdout;

use crossterm::ExecutableCommand;
use crossterm::style::{Color, StyledContent, Stylize};
use crossterm::terminal::{Clear, ClearType};

use crate::core::Vector2I;
use crate::core::game::block::BlockId;
use crate::core::game::score_computer::Points;
use crate::ui::Ui;

pub struct ConsoleUiImpl<
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_SIZE: usize,
> {
    fields_buffer: [[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    next_blocks_buffer: [Option<BlockId>; BLOCK_QUEUE_SIZE],
    level_buffer: usize,
    score_buffer: usize,
}

impl<
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_SIZE: usize,
> ConsoleUiImpl<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_QUEUE_SIZE>
{
    const EMPTY_PIXEL: &'static str = " ⚬";
    const FILLED_PIXEL: &'static str = " ●";
    const SQUARE_SIZE: usize = 3;

    #[must_use]
    pub fn new() -> Self {
        println!("Press enter to start...\r");
        Self {
            fields_buffer: [[None; BOARD_WIDTH]; BOARD_HEIGHT],
            next_blocks_buffer: [None; BLOCK_QUEUE_SIZE],
            level_buffer: 0,
            score_buffer: 0,
        }
    }

    fn render_blocks<const N: usize>(
        block_ids: &[Option<BlockId>; N],
    ) -> String {
        (block_ids
            .iter()
            .map(|&point| {
                Self::render_pixel(point)
                    .to_string()
                    .repeat(Self::SQUARE_SIZE)
            })
            .collect::<String>()
            + "\r\n")
            .repeat(Self::SQUARE_SIZE)
    }

    fn render_pixel(point: Option<BlockId>) -> StyledContent<&'static str> {
        point.map_or(Self::EMPTY_PIXEL.with(Color::Black), |id| {
            Self::FILLED_PIXEL.with(Self::pixel_color(id))
        })
    }

    const fn pixel_color(BlockId(id): BlockId) -> Color {
        match id {
            0 => Color::Cyan,
            1 => Color::Yellow,
            2 => Color::Red,
            3 => Color::Green,
            4 => Color::Magenta,
            5 => Color::DarkBlue,
            6 => Color::DarkYellow,
            _ => Color::Black,
        }
    }

    #[allow(clippy::cast_sign_loss)]
    fn at_mut(&mut self, position: Vector2I) -> Option<&mut Option<BlockId>> {
        self.fields_buffer
            .get_mut(position.y as usize)?
            .get_mut(position.x as usize)
    }

    fn clear_screen() -> std::io::Result<()> {
        stdout()
            .execute(Clear(ClearType::Purge))?
            .execute(Clear(ClearType::All))?;
        Ok(())
    }
}

impl<
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_SIZE: usize,
> Default for ConsoleUiImpl<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_QUEUE_SIZE>
{
    fn default() -> Self {
        Self::new()
    }
}

impl<
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_SIZE: usize,
> Ui<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_QUEUE_SIZE>
    for ConsoleUiImpl<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_QUEUE_SIZE>
{
    fn draw_board(
        &mut self,
        fields: &[[Option<BlockId>; BOARD_WIDTH]; BOARD_HEIGHT],
    ) {
        self.fields_buffer = *fields;
    }

    fn draw_falling_block(
        &mut self,
        points: &[Vector2I],
        id: BlockId,
        ghost_y_offset: Option<usize>,
    ) {
        if let Some(offset) = ghost_y_offset {
            assert!(offset > 0);
        }
        points
            .iter()
            .for_each(|p| *self.at_mut(*p).unwrap() = Some(id));
    }

    fn draw_level(&mut self, level: usize) {
        self.level_buffer = level;
    }

    fn draw_score(&mut self, score: usize, _points: &[Points]) {
        self.score_buffer = score;
    }

    fn draw_next_blocks(&mut self, blocks: &[BlockId; BLOCK_QUEUE_SIZE]) {
        self.next_blocks_buffer = blocks.map(Some);
    }

    fn render(&self) {
        Self::clear_screen().unwrap();
        self.fields_buffer
            .iter()
            .map(Self::render_blocks)
            .for_each(|s| print!("{s}"));
        println!(
            "Level: {}\r\nScore: {}\r",
            self.level_buffer, self.score_buffer
        );
    }
}
