pub(crate) use blocks::*;

mod blocks;

use crate::tetris::{Controller, GameConfig, Ui};
use rand::RngCore;

use super::{
    block, get_translated_points, Bag, BlockName, Board, FallingBlock,
    Vector2I, YRange,
};

pub struct Game<
    const BLOCK_SIZE: usize,
    const BLOCKS_COUNT: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BOARD_OFFSET: usize,
    const NEXT_BLOCKS_COUNT: usize,
> {
    config: &'static GameConfig<BLOCK_SIZE, BLOCKS_COUNT>,
    bag: Bag<BlockName>,
    blocks: GameBlocks<BLOCK_SIZE, NEXT_BLOCKS_COUNT>,
    board: Board<BOARD_WIDTH, BOARD_HEIGHT>,
    ui: Box<dyn Ui>,
}

impl<
        const BLOCK_SIZE: usize,
        const BLOCKS_COUNT: usize,
        const BOARD_WIDTH: usize,
        const BOARD_HEIGHT: usize,
        const BOARD_OFFSET: usize,
        const NEXT_BLOCKS_COUNT: usize,
    >
    Game<
        BLOCK_SIZE,
        BLOCKS_COUNT,
        BOARD_WIDTH,
        BOARD_HEIGHT,
        BOARD_OFFSET,
        NEXT_BLOCKS_COUNT,
    >
{
    pub fn new(
        config: &'static GameConfig<BLOCK_SIZE, BLOCKS_COUNT>,
        rng: Box<dyn RngCore>,
        ui: Box<dyn Ui>,
    ) -> Self {
        let mut game = Game {
            config,
            bag: Bag::<BlockName>::new(&config.block_names, rng),
            blocks: GameBlocks::default(),
            board: Board::new(),
            ui,
        };
        game.init();
        game
    }

    fn init(&mut self) {
        let block_name = self.bag.next();
        self.blocks.falling_block = self.create_falling_block(block_name);
        self.init_next_block_names();
    }

    fn init_next_block_names(&mut self) {
        for name in &mut self.blocks.next_block_names {
            *name = self.bag.next();
        }
    }

    fn get_block_points(
        &self,
        name: BlockName,
        rotation: usize,
    ) -> [Vector2I; BLOCK_SIZE] {
        self.config
            .block_points
            .get_points(name as usize, rotation)
            .unwrap()
    }

    fn get_block_y_range(&self, name: BlockName) -> YRange {
        self.config.block_points.get_y_range(name as usize).unwrap()
    }

    fn should_be_moved_up(
        &self,
        points: [Vector2I; BLOCK_SIZE],
        y_range: YRange,
        position: Vector2I,
    ) -> bool {
        !self
            .board
            .points_are_valid(&get_translated_points(points, position))
            && y_range.min + position.y > 0
            && y_range.max + position.y > BOARD_OFFSET as i32
    }

    fn create_falling_block(
        &self,
        name: BlockName,
    ) -> FallingBlock<BLOCK_SIZE> {
        let points = self.get_block_points(name, 0);
        let y_range = self.get_block_y_range(name);

        let mut position = self.config.initial_block_position;
        while (self.should_be_moved_up(points, y_range, position)) {
            position.y -= 1;
        }

        FallingBlock {
            name,
            points,
            position,
            rotation: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::tetris::{
        BlockPoints, BlockShape, ControllerMock, GameBlocks, UiMock, Vector2I,
    };

    use pretty_assertions::assert_eq;
    use rand::rngs::mock::StepRng;

    #[test]
    fn test_create_game() {
        const CONFIG: GameConfig<1, 2> = GameConfig {
            block_names: [BlockName::I, BlockName::O],
            block_points: BlockPoints::new([
                BlockShape::new([Vector2I::new(0, 1)], None),
                BlockShape::new([Vector2I::new(1, 0)], None),
            ]),
            initial_block_position: Vector2I::ZERO,
        };

        let rng: Box<dyn RngCore> = Box::new(StepRng::new(0, 0));
        let ui: Box<dyn Ui> = Box::new(UiMock::new());

        let game = Game::<1, 2, 3, 3, 0, 3>::new(&CONFIG, rng, ui);

        let expected_points =
            &[[None, None, None], [None, None, None], [None, None, None]];
        let expected_blocks = GameBlocks {
            falling_block: FallingBlock {
                name: BlockName::O,
                points: [Vector2I::new(1, 0)],
                position: Vector2I::ZERO,
                rotation: 0,
            },
            next_block_names: [BlockName::I, BlockName::I, BlockName::O],
            hold_block_name: None,
        };

        assert_eq!(game.board.get_points(), expected_points);
        assert_eq!(game.blocks, expected_blocks);
    }
}
