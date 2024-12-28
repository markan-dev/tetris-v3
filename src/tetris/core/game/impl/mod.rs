use rand::RngCore;

use crate::tetris::{
    config::GameConfig,
    core::{
        get_translated_points, BlockGenerator, BlockName, BlockYRange, Board,
        FallingBlock, HoldBlock,
    },
    ui::Ui,
    Timer, MAX_BLOCK_ROTATION,
};

use super::{
    Game, GameBlocks, GameOptions, GameState, GameStateName, Vector2I,
};

pub struct GameImpl<
    const BLOCK_SIZE: usize,
    const BLOCK_COUNT: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
> {
    config: &'static GameConfig<BLOCK_SIZE, BLOCK_COUNT>,
    state: GameState,
    board: Board<BOARD_WIDTH, BOARD_HEIGHT>,
    blocks: GameBlocks<BLOCK_QUEUE_SIZE, BLOCK_SIZE>,
    timer: Box<dyn Timer>,
    ui: Box<dyn Ui<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_QUEUE_SIZE>>,
}

impl<
        const BLOCK_SIZE: usize,
        const BLOCK_COUNT: usize,
        const BLOCK_QUEUE_SIZE: usize,
        const BOARD_WIDTH: usize,
        const BOARD_HEIGHT: usize,
    >
    GameImpl<
        BLOCK_SIZE,
        BLOCK_COUNT,
        BLOCK_QUEUE_SIZE,
        BOARD_WIDTH,
        BOARD_HEIGHT,
    >
{
    pub fn new(
        config: &'static GameConfig<BLOCK_SIZE, BLOCK_COUNT>,
        options: GameOptions,
        timer: Box<dyn Timer>,
        rng: Box<dyn RngCore>,
        ui: Box<dyn Ui<BOARD_WIDTH, BOARD_HEIGHT, BLOCK_QUEUE_SIZE>>,
    ) -> Self {
        let mut game = GameImpl {
            config,
            state: GameState::new(options.level),
            board: Board::new(),
            blocks: GameBlocks::new(&config.block_names, rng),
            timer,
            ui,
        };
        game.generate_new_block();
        game.draw_all();
        game
    }

    fn get_falling_block_points(&self) -> [Vector2I; BLOCK_SIZE] {
        self.get_points(self.blocks.falling.name, self.blocks.falling.rotation)
    }

    fn get_translated_falling_block_points(&self) -> [Vector2I; BLOCK_SIZE] {
        get_translated_points(
            self.get_falling_block_points(),
            self.blocks.falling.position,
        )
    }

    fn generate_block(&mut self, name: BlockName) {
        self.blocks.falling = self.create_falling_block(name);
        self.draw_falling_block(true);
        self.draw_next_blocks();
        self.ui.render();
        self.check_game_over();
    }

    fn check_game_over(&mut self) {
        if !self
            .board
            .points_are_valid(&self.get_translated_falling_block_points())
        {
            self.game_over();
        }
    }

    fn generate_new_block(&mut self) {
        let name = self.blocks.generator.next();
        self.generate_block(name);
    }

    fn game_over(&mut self) {
        self.state.name = GameStateName::Ended;
    }

    fn create_falling_block(
        &self,
        name: BlockName,
    ) -> FallingBlock<BLOCK_SIZE> {
        let points = self.get_points(name, 0);
        let y_range = self.get_y_range(name);
        let position = self.compute_initial_position(points, y_range);
        FallingBlock::new(name, points, position)
    }

    fn get_points(
        &self,
        name: BlockName,
        rotation: usize,
    ) -> [Vector2I; BLOCK_SIZE] {
        *self
            .config
            .block_points
            .get_points(name as usize, rotation)
            .unwrap()
    }

    fn get_y_range(&self, name: BlockName) -> BlockYRange {
        *self.config.block_points.get_y_range(name as usize).unwrap()
    }

    fn compute_initial_position(
        &self,
        points: [Vector2I; BLOCK_SIZE],
        y_range: BlockYRange,
    ) -> Vector2I {
        let mut position = self.config.initial_block_position;
        while self.should_be_moved_up(points, y_range, position) {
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
            && y_range.max > self.config.board_offset as i32
    }

    fn tick(&mut self) {
        self.move_vertical(Vector2I::DOWN);
    }

    fn insert_block(&mut self) {
        self.board
            .insert_block(
                &self.get_translated_falling_block_points(),
                self.blocks.falling.name,
            )
            .unwrap();
    }

    fn place_block(&mut self) {
        self.insert_block();
        self.board.collapse_lines();
        self.blocks.hold.reset();
        self.draw_board();
        self.generate_new_block();
    }

    fn can_move_by(&self, by: Vector2I) -> bool {
        self.board.points_are_valid(&get_translated_points(
            self.get_translated_falling_block_points(),
            by,
        ))
    }

    fn can_rotate(&self, new_rotation: usize) -> bool {
        self.board.points_are_valid(&get_translated_points(
            self.get_points(self.blocks.falling.name, new_rotation),
            self.blocks.falling.position,
        ))
    }

    fn move_horizontal(&mut self, by: Vector2I) {
        if self.can_move_by(by) {
            self.move_and_draw(by);
        }
    }

    fn move_vertical(&mut self, by: Vector2I) {
        if self.can_move_by(by) {
            self.move_and_draw(by);
        } else {
            self.place_block();
        }
        self.timer.reset();
    }

    fn compute_next_rotation(initial_rotation: usize, left: bool) -> usize {
        if left {
            (initial_rotation + MAX_BLOCK_ROTATION - 1) % MAX_BLOCK_ROTATION
        } else {
            (initial_rotation + 1) % MAX_BLOCK_ROTATION
        }
    }

    fn retrive_hold_block(&mut self) {
        self.draw_falling_block(false);
        if let Some(held_block_name) =
            self.blocks.hold.store(self.blocks.falling.name).unwrap()
        {
            self.generate_block(held_block_name);
        } else {
            self.generate_new_block();
        }
    }

    fn compute_lowest_position(&self) -> Vector2I {
        let points = self.get_falling_block_points();
        let mut position = self.blocks.falling.position;
        while self.board.points_are_valid(&get_translated_points(
            points,
            position + Vector2I::DOWN,
        )) {
            position.y += 1;
        }
        position
    }

    fn draw_falling_block(&mut self, use_colors: bool) {
        self.ui.draw_falling_block(
            &self.get_translated_falling_block_points(),
            use_colors.then_some(self.blocks.falling.name),
        );
    }

    fn draw_board(&mut self) {
        self.ui.draw_board(self.board.get_points());
    }

    fn draw_next_blocks(&mut self) {
        self.ui.draw_next_blocks(self.blocks.generator.get_queue());
    }

    fn draw_all(&mut self) {
        self.draw_board();
        self.draw_falling_block(true);
    }

    fn move_and_draw(&mut self, by: Vector2I) {
        self.draw_falling_block(false);
        self.blocks.falling.position += by;
        self.draw_falling_block(true);
        self.ui.render();
    }

    fn rotate_and_draw(&mut self, new_rotation: usize) {
        self.draw_falling_block(false);
        self.blocks.falling.rotation = new_rotation;
        self.draw_falling_block(true);
        self.ui.render();
    }

    fn hard_drop_to(&mut self, new_position: Vector2I, lock: bool) {
        self.blocks.falling.position = new_position;
        if lock {
            self.place_block();
        } else {
            self.draw_falling_block(true);
            self.ui.render();
        }
    }
}

impl<
        const BLOCK_SIZE: usize,
        const BLOCK_COUNT: usize,
        const BLOCK_QUEUE_SIZE: usize,
        const BOARD_WIDTH: usize,
        const BOARD_HEIGHT: usize,
    > Game
    for GameImpl<
        BLOCK_SIZE,
        BLOCK_COUNT,
        BLOCK_QUEUE_SIZE,
        BOARD_WIDTH,
        BOARD_HEIGHT,
    >
{
    fn get_state_name(&self) -> &GameStateName {
        &self.state.name
    }

    fn get_stats(&self) -> &super::GameStats {
        &self.state.stats
    }

    fn update(&mut self) {
        if self.timer.update() {
            self.tick();
        }
    }

    fn move_by(&mut self, by: Vector2I) {
        if by.y > 0 {
            self.move_vertical(by);
        } else {
            self.move_horizontal(by);
        }
    }

    fn rotate(&mut self, left: bool) {
        let new_rotation =
            Self::compute_next_rotation(self.blocks.falling.rotation, left);
        if self.can_rotate(new_rotation) {
            self.rotate_and_draw(new_rotation);
        }
    }

    fn hard_drop(&mut self, lock: bool) {
        let new_position = self.compute_lowest_position();
        if new_position == self.blocks.falling.position {
            self.place_block();
        } else {
            self.hard_drop_to(new_position, lock);
        }
        self.timer.reset();
    }

    fn hold(&mut self) {
        if self.blocks.hold.can_store() {
            self.retrive_hold_block();
            self.ui.render();
        }
    }

    fn play(&mut self) {
        self.state.name = GameStateName::Active;
        self.timer.reset();
    }

    fn pause(&mut self) {
        self.state.name = GameStateName::Paused;
    }

    fn resume(&mut self) {
        self.state.name = GameStateName::Active;
        self.timer.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::tetris::{
        core::{create_points, BlockPoints, BlockShape},
        test::{TimerMock, UiMock},
        GameStats,
    };

    use pretty_assertions::assert_eq;
    use rand::rngs::mock::StepRng;
    use test_case::test_case;

    const BLOCK_I_POINTS: [Vector2I; 3] =
        create_points([(-1, 0), (0, 0), (1, 0)]);
    const BLOCK_O_POINTS: [Vector2I; 3] =
        create_points([(0, -1), (0, 0), (0, 1)]);
    const BLOCK_Z_POINTS: [Vector2I; 3] =
        create_points([(0, -1), (0, 0), (1, 0)]);

    const CONFIG: GameConfig<3, 3> = GameConfig {
        block_names: [BlockName::I, BlockName::O, BlockName::Z],
        block_points: BlockPoints::new([
            BlockShape::new(BLOCK_I_POINTS, None),
            BlockShape::new(BLOCK_O_POINTS, None),
            BlockShape::new(BLOCK_Z_POINTS, None),
        ]),
        initial_block_position: Vector2I::new(1, 3),
        board_offset: 2,
    };

    fn create_game(tick_every: Option<usize>) -> GameImpl<3, 3, 3, 3, 9> {
        GameImpl::new(
            &CONFIG,
            GameOptions { level: 1 },
            Box::new(TimerMock::new(tick_every.unwrap_or(0))),
            Box::new(StepRng::new(0, 0)),
            Box::new(UiMock::new()),
        )
    }

    #[test]
    fn test_new() {
        let game = create_game(None);

        let expected_falling_block = FallingBlock::new(
            BlockName::O,
            BLOCK_O_POINTS,
            Vector2I::new(1, 3),
        );
        let expected_queue = &[BlockName::Z, BlockName::I, BlockName::Z];

        assert_eq!(game.get_state_name(), &GameStateName::Initialized);
        assert_eq!(game.get_stats(), &GameStats { level: 1, score: 0 });
        assert_eq!(game.board.get_points(), &[[None; 3]; 9]);
        assert_eq!(game.blocks.falling, expected_falling_block);
        assert_eq!(game.blocks.generator.get_queue(), expected_queue);
        assert_eq!(game.blocks.hold.can_store(), true);
    }

    #[test]
    fn test_update() {
        let tick_every = 5;
        let mut position = Vector2I::new(1, 3);
        let mut game = create_game(Some(tick_every));

        assert_eq!(game.blocks.falling.position, position);

        game.play();

        for _ in 0..2 {
            (0..tick_every).for_each(|_| game.update());
            position.y += 1;
            assert_eq!(game.blocks.falling.position, position);
        }
    }

    #[test_case(
        Vector2I::LEFT,
        &create_points([
            (0, 3),
            (0, 3),
        ]);
        "left"
    )]
    #[test_case(
        Vector2I::RIGHT,
        &create_points([
            (2, 3),
            (2, 3),
        ]);
        "right"
    )]
    #[test_case(
        Vector2I::DOWN,
        &create_points([
            (1, 4),
            (1, 5),
        ]);
        "down"
    )]
    fn test_move_by(by: Vector2I, expected_positions: &[Vector2I]) {
        let mut game = create_game(None);

        for expected_position in expected_positions {
            game.move_by(by);
            assert_eq!(game.blocks.falling.position, *expected_position);
        }
    }

    #[test]
    fn test_place() {
        let mut game = create_game(None);

        assert_eq!(game.blocks.falling.position, Vector2I::new(1, 3));
        assert_eq!(game.blocks.falling.points, BLOCK_O_POINTS);

        game.hard_drop(true);

        assert_eq!(game.blocks.falling.position, Vector2I::new(1, 3));
        assert_eq!(game.blocks.falling.points, BLOCK_Z_POINTS);

        game.hard_drop(true);

        assert_eq!(game.blocks.falling.position, Vector2I::new(1, 3));
        assert_eq!(game.blocks.falling.points, BLOCK_I_POINTS);

        game.hard_drop(true);

        assert_eq!(game.blocks.falling.position, Vector2I::new(1, 3));
        assert_eq!(game.blocks.falling.points, BLOCK_Z_POINTS);

        game.hard_drop(true);

        assert_eq!(game.blocks.falling.position, Vector2I::new(1, 2));
        assert_eq!(game.blocks.falling.points, BLOCK_I_POINTS);

        game.hard_drop(true);

        assert_eq!(game.blocks.falling.position, Vector2I::new(1, 1));
        assert_eq!(game.blocks.falling.points, BLOCK_O_POINTS);
    }

    #[test_case(false, &[1, 2, 3, 0]; "right")]
    #[test_case(true, &[3, 2, 1, 0]; "left")]
    fn test_rotate(left: bool, expected_rotations: &[usize]) {
        let mut game = create_game(None);

        for expected_rotation in expected_rotations {
            game.rotate(left);
            assert_eq!(game.blocks.falling.rotation, *expected_rotation);
        }
    }

    #[test]
    fn test_hard_drop() {
        let mut game = create_game(None);

        let expected_positions =
            create_points([(1, 7), (1, 3), (1, 5), (1, 3)]);

        for expected_position in expected_positions {
            game.hard_drop(false);
            assert_eq!(game.blocks.falling.position, expected_position)
        }
    }

    #[test]
    fn test_locking_hard_drop() {
        let mut game = create_game(None);

        let expected_positions =
            create_points([(1, 7), (1, 3), (1, 5), (1, 3)]);

        for expected_position in expected_positions {
            game.hard_drop(false);
            assert_eq!(game.blocks.falling.position, expected_position)
        }
    }

    #[test]
    fn test_hold() {
        let mut game = create_game(None);

        game.hold();
        assert_eq!(game.blocks.falling.points, BLOCK_Z_POINTS);

        game.hold();
        assert_eq!(game.blocks.falling.points, BLOCK_Z_POINTS);

        game.hard_drop(true);
        game.hold();
        assert_eq!(game.blocks.falling.points, BLOCK_O_POINTS);
    }

    #[test]
    fn test_play() {
        let mut game = create_game(None);
        game.play();

        assert_eq!(game.get_state_name(), &GameStateName::Active);
    }

    #[test]
    fn test_pause() {
        let mut game = create_game(None);
        game.play();
        game.pause();

        assert_eq!(game.get_state_name(), &GameStateName::Paused);
    }

    #[test]
    fn test_resume() {
        let mut game = create_game(None);
        game.play();
        game.pause();
        game.resume();

        assert_eq!(game.get_state_name(), &GameStateName::Active);
    }
}
