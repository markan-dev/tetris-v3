use crate::tetris::{Controller, GameConfig, Ui};
use rand::RngCore;

use super::{
    block, get_translated_points, Bag, BlockGenerator, BlockName, BlockYRange,
    Board, FallingBlock, HoldBlock, Vector2I,
};

pub struct Game<
    const BLOCK_SIZE: usize,
    const BLOCKS_COUNT: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BOARD_OFFSET: usize,
> {
    config: &'static GameConfig<BLOCK_SIZE, BLOCKS_COUNT>,
    board: Board<BOARD_WIDTH, BOARD_HEIGHT>,
    block_generator: BlockGenerator<BLOCK_QUEUE_SIZE>,
    falling_block: FallingBlock<BLOCK_SIZE>,
    hold_block: HoldBlock,
    ui: Box<dyn Ui>,
}

impl<
        const BLOCK_SIZE: usize,
        const BLOCKS_COUNT: usize,
        const BLOCK_QUEUE_SIZE: usize,
        const BOARD_WIDTH: usize,
        const BOARD_HEIGHT: usize,
        const BOARD_OFFSET: usize,
    >
    Game<
        BLOCK_SIZE,
        BLOCKS_COUNT,
        BLOCK_QUEUE_SIZE,
        BOARD_WIDTH,
        BOARD_HEIGHT,
        BOARD_OFFSET,
    >
{
    pub fn new(
        config: &'static GameConfig<BLOCK_SIZE, BLOCKS_COUNT>,
        rng: Box<dyn RngCore>,
        ui: Box<dyn Ui>,
    ) -> Self {
        let mut game = Game {
            config,
            board: Board::new(),
            block_generator: BlockGenerator::new(&config.block_names, rng),
            falling_block: FallingBlock::default(),
            hold_block: HoldBlock::new(),
            ui,
        };
        game.generate_falling_block();
        game
    }

    fn generate_falling_block(&mut self) {
        let name = self.block_generator.next();
        self.falling_block = self.create_falling_block(name);
    }

    fn create_falling_block(
        &self,
        name: BlockName,
    ) -> FallingBlock<BLOCK_SIZE> {
        let points = self.get_block_points(name, 0);
        let y_range = self.get_block_y_range(name);
        let position =
            self.compute_falling_block_position(name, points, y_range);
        FallingBlock::new(name, points, position)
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

    fn get_block_y_range(&self, name: BlockName) -> BlockYRange {
        self.config.block_points.get_y_range(name as usize).unwrap()
    }

    fn compute_falling_block_position(
        &self,
        name: BlockName,
        points: [Vector2I; BLOCK_SIZE],
        y_range: BlockYRange,
    ) -> Vector2I {
        let mut position = self.config.initial_block_position;
        while (self.should_be_moved_up(points, y_range, position)) {
            position.y -= 1;
        }
        position
    }

    fn should_be_moved_up(
        &self,
        points: [Vector2I; BLOCK_SIZE],
        y_range: BlockYRange,
        position: Vector2I,
    ) -> bool {
        let y_range = y_range.get_translated(position.y);
        !self
            .board
            .points_are_valid(&get_translated_points(points, position))
            && y_range.min > 0
            && y_range.max > BOARD_OFFSET as i32 + 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::tetris::{
        create_points, BlockPoints, BlockShape, ControllerMock, UiMock,
        Vector2I,
    };

    use pretty_assertions::assert_eq;
    use rand::rngs::mock::StepRng;

    #[test]
    fn test_new() {
        const CONFIG: GameConfig<1, 2> = GameConfig {
            block_names: [BlockName::I, BlockName::O],
            block_points: BlockPoints::new([
                BlockShape::new(create_points([(0, 1)]), None),
                BlockShape::new(create_points([(1, 0)]), None),
            ]),
            initial_block_position: Vector2I::ZERO,
        };

        let rng: Box<dyn RngCore> = Box::new(StepRng::new(0, 0));
        let ui: Box<dyn Ui> = Box::new(UiMock::new());

        let game = Game::<1, 2, 3, 3, 3, 0>::new(&CONFIG, rng, ui);

        let expected_points =
            &[[None, None, None], [None, None, None], [None, None, None]];
        let expected_falling_block = FallingBlock {
            name: BlockName::O,
            points: create_points([(1, 0)]),
            position: Vector2I::ZERO,
            rotation: 0,
        };
        let expected_queue = [BlockName::I, BlockName::I, BlockName::O];

        assert_eq!(game.board.get_points(), expected_points);
        assert_eq!(game.falling_block, expected_falling_block);
        assert_eq!(game.block_generator.get_queue(), expected_queue);
        assert_eq!(game.hold_block.get(), None);
        assert_eq!(game.hold_block.can_store(), true);
    }
}
