use rand::RngCore;

use super::Game;
use super::blocks::GameBlocks;
use super::computers::GameComputers;
use super::options::GameOptions;
use super::state::{GameState, GameStateName, GameStats};
use crate::config::GameConfig;
use crate::core::LevelComputer;
use crate::core::block::{
    BlockName, BlockYRange, FallingBlock, MAX_BLOCK_ROTATION,
};
use crate::core::board::Board;
use crate::core::score_computer::{ScoreComputer, ScoredAction};
use crate::core::timer::Timer;
use crate::core::utils::get_translated_points;
use crate::core::vector2i::Vector2I;
use crate::ui::Ui;

pub struct GameImpl<
    'a,
    PointsLabel,
    const BLOCK_SIZE: usize,
    const BLOCK_COUNT: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
> {
    config: &'a GameConfig<BLOCK_SIZE, BLOCK_COUNT>,
    state: GameState,
    board: Board<BOARD_WIDTH, BOARD_HEIGHT>,
    blocks: GameBlocks<'a, BLOCK_QUEUE_SIZE, BLOCK_SIZE>,
    computers: GameComputers<PointsLabel>,
    timer: Box<dyn Timer>,
    ui: Box<
        dyn Ui<
                BOARD_WIDTH,
                BOARD_HEIGHT,
                BLOCK_QUEUE_SIZE,
                PointsLabel = PointsLabel,
            >,
    >,
}

impl<
    'a,
    PointsLabel,
    const BLOCK_SIZE: usize,
    const BLOCK_COUNT: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
>
    GameImpl<
        'a,
        PointsLabel,
        BLOCK_SIZE,
        BLOCK_COUNT,
        BLOCK_QUEUE_SIZE,
        BOARD_WIDTH,
        BOARD_HEIGHT,
    >
{
    #[must_use]
    pub fn new(
        config: &'a GameConfig<BLOCK_SIZE, BLOCK_COUNT>,
        options: &GameOptions,
        level_computer: Box<dyn LevelComputer>,
        score_computer: Box<dyn ScoreComputer<PointsLabel = PointsLabel>>,
        timer: Box<dyn Timer>,
        rng: Box<dyn RngCore>,
        ui: Box<
            dyn Ui<
                    BOARD_WIDTH,
                    BOARD_HEIGHT,
                    BLOCK_QUEUE_SIZE,
                    PointsLabel = PointsLabel,
                >,
        >,
    ) -> Self {
        let mut game = GameImpl {
            config,
            state: GameState::new(options.initial_level),
            computers: GameComputers::new(level_computer, score_computer),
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
        let name = self.blocks.generator.next_block();
        self.generate_block(name);
    }

    const fn game_over(&mut self) {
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
            && y_range.max > i32::from(self.config.board_offset)
    }

    fn tick(&mut self) {
        self.soft_drop_and_render(1);
    }

    fn insert_block(&mut self) {
        self.board
            .insert_block(
                &self.get_translated_falling_block_points(),
                self.blocks.falling.name,
            )
            .unwrap();
    }

    fn place_and_render(&mut self) {
        self.insert_block();
        self.collapse_lines();
        self.blocks.hold.reset();
        self.draw_board();
        self.generate_new_block();
        self.ui.render();
    }

    fn collapse_lines(&mut self) {
        let lines = self.board.collapse_lines().len();
        self.add_score_for_placing_block(lines);
        let level_delta = self.computers.level.compute_level_delta(lines);
        if level_delta > 0 {
            self.increase_level(level_delta);
        }
    }

    fn add_score_for_placing_block(&mut self, lines: usize) {
        let mut actions = Vec::new();
        if lines > 0 {
            actions.push(ScoredAction::LineClear(lines));
            if self.board.is_empty() {
                actions.push(ScoredAction::PerfectClear);
            }
        }
        if Self::is_t_spin() {
            actions.push(ScoredAction::TSpin);
        } else if Self::is_mini_t_spin() {
            actions.push(ScoredAction::MiniTSpin);
        }
        self.add_score(&actions);
    }

    const fn is_t_spin() -> bool {
        false
    }

    const fn is_mini_t_spin() -> bool {
        false
    }

    fn increase_level(&mut self, by: usize) {
        self.state.stats.level += by;
        self.timer.set_tick_duration(self.state.stats.level);
        self.draw_level();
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

    fn move_horizontal_and_render(&mut self, by: i32) {
        let shift_vec = Vector2I::new(by, 0);
        if self.can_move_by(shift_vec) {
            self.move_and_render(shift_vec);
        }
    }

    fn soft_drop_and_render(&mut self, by: i32) {
        let shift_vec = Vector2I::new(0, by);
        if self.can_move_by(shift_vec) {
            self.move_and_render(shift_vec);
        } else {
            self.place_and_render();
        }
        self.timer.reset();
    }

    const fn compute_next_rotation(
        initial_rotation: usize,
        left: bool,
    ) -> usize {
        if left {
            (initial_rotation + MAX_BLOCK_ROTATION - 1) % MAX_BLOCK_ROTATION
        } else {
            (initial_rotation + 1) % MAX_BLOCK_ROTATION
        }
    }

    fn retrieve_hold_block(&mut self) {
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

    fn draw_level(&mut self) {
        self.ui.draw_level(self.state.stats.level);
    }

    fn draw_all(&mut self) {
        self.draw_level();
        self.draw_board();
        self.draw_falling_block(true);
    }

    fn modify_block(
        &mut self,
        modify_block: impl FnOnce(&mut FallingBlock<BLOCK_SIZE>),
    ) {
        self.draw_falling_block(false);
        modify_block(&mut self.blocks.falling);
        self.draw_falling_block(true);
    }

    fn move_and_render(&mut self, by: Vector2I) {
        self.modify_block(|b| b.position += by);
        self.ui.render();
    }

    fn rotate_and_render(&mut self, new_rotation: usize) {
        self.modify_block(|b| b.rotation = new_rotation);
        self.ui.render();
    }

    fn hard_drop_and_render(&mut self, distance: i32, lock: bool) {
        #[allow(clippy::cast_sign_loss)]
        self.add_score(&[ScoredAction::HardDrop(distance as usize)]);
        self.modify_block(|b| b.position.y += distance);
        if lock {
            self.place_and_render();
        } else {
            self.ui.render();
        }
    }

    fn add_score(&mut self, actions: &[ScoredAction]) {
        let stats = &mut self.state.stats;
        let points = self.computers.score.compute_score(actions, stats.level);
        stats.score += points.iter().map(|p| p.points).sum::<usize>();
        self.ui.draw_score(stats.score, &points);
    }
}

impl<
    PointsLabel,
    const BLOCK_SIZE: usize,
    const BLOCK_COUNT: usize,
    const BLOCK_QUEUE_SIZE: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
> Game
    for GameImpl<
        '_,
        PointsLabel,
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

    fn get_stats(&self) -> &GameStats {
        &self.state.stats
    }

    fn update(&mut self) {
        if self.timer.update() {
            self.tick();
        }
    }

    fn move_by(&mut self, by: Vector2I) {
        if by.x != 0 {
            self.move_horizontal_and_render(by.x);
        }
        if by.y != 0 {
            self.add_score(&[ScoredAction::SoftDrop]);
            self.soft_drop_and_render(by.y);
        }
    }

    fn rotate(&mut self, left: bool) {
        let new_rotation =
            Self::compute_next_rotation(self.blocks.falling.rotation, left);
        if self.can_rotate(new_rotation) {
            self.rotate_and_render(new_rotation);
        }
    }

    fn hard_drop(&mut self, lock: bool) {
        let new_position = self.compute_lowest_position();
        let distance = new_position.y - self.blocks.falling.position.y;
        if distance == 0 {
            self.place_and_render();
        } else {
            self.hard_drop_and_render(distance, lock);
        }
        self.timer.reset();
    }

    fn hold(&mut self) {
        if self.blocks.hold.can_store() {
            self.retrieve_hold_block();
            self.ui.render();
        }
    }

    fn play(&mut self) {
        self.state.name = GameStateName::Active;
        self.timer.reset();
        self.ui.render();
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
    use std::fmt::Debug;

    use pretty_assertions::assert_eq;
    use rand::rngs::mock::StepRng;
    use test_case::test_case;

    use super::*;
    use crate::core::block::{BlockPoints, BlockShape};
    use crate::core::score_computer::PointsLabel;
    use crate::core::utils::create_points;
    use crate::test::mocks::{
        LevelComputerMock, ScoreComputerMock, TimerMock, UiMock,
    };

    const BLOCK_I_POINTS: [Vector2I; 3] =
        create_points([(0, -1), (0, 0), (1, 0)]);
    const BLOCK_O_POINTS: [Vector2I; 3] =
        create_points([(-1, 0), (0, 0), (1, 0)]);
    const BLOCK_Z_POINTS: [Vector2I; 3] =
        create_points([(0, -1), (0, 0), (0, 1)]);

    const CONFIG: GameConfig<3, 3> = GameConfig {
        block_names: [BlockName::I, BlockName::O, BlockName::Z],
        block_points: BlockPoints::new(&[
            BlockShape::new(BLOCK_I_POINTS, None),
            BlockShape::new(BLOCK_O_POINTS, None),
            BlockShape::new(BLOCK_Z_POINTS, None),
        ]),
        initial_block_position: Vector2I::new(1, 3),
        board_offset: 2,
    };

    type TestGame = GameImpl<'static, PointsLabel, 3, 3, 3, 3, 9>;

    fn create_game(tick_every: Option<usize>) -> TestGame {
        GameImpl::new(
            &CONFIG,
            &GameOptions { initial_level: 1 },
            Box::new(LevelComputerMock::new()),
            Box::new(ScoreComputerMock::new()),
            Box::new(TimerMock::new(tick_every.unwrap_or(0))),
            Box::new(StepRng::new(0, 0)),
            Box::new(UiMock::new()),
        )
    }

    #[test]
    fn test_new() {
        let game = create_game(None);

        let expected_falling_block = FallingBlock::new(
            BlockName::Z,
            BLOCK_Z_POINTS,
            Vector2I::new(1, 3),
        );
        let expected_queue = [BlockName::I, BlockName::O, BlockName::O];

        assert_eq!(game.get_state_name(), &GameStateName::Initialized);
        assert_eq!(game.get_stats(), &GameStats { level: 1, score: 0 });
        assert_eq!(game.board.get_points(), &[[None; 3]; 9]);
        assert_eq!(game.blocks.falling, expected_falling_block);
        assert_eq!(game.blocks.generator.get_queue(), &expected_queue);
        assert_eq!(game.blocks.hold.can_store(), true);
    }

    #[test]
    fn test_update() {
        let tick_every = 5;
        let mut position = Vector2I::new(1, 3);
        let mut game = create_game(Some(tick_every));

        assert_eq!(game.blocks.falling.position, position);

        (0..tick_every).for_each(|_| game.update());
        position.y += 1;
        assert_eq!(game.blocks.falling.position, position);
    }

    #[test]
    fn test_hold() {
        let mut game = create_game(None);
        let expected = [BLOCK_I_POINTS, BLOCK_I_POINTS, BLOCK_Z_POINTS];
        let place_at = [2];
        let mut actual = [[Vector2I::ZERO; 3]; 3];

        for (i, item) in actual.iter_mut().enumerate() {
            if place_at.contains(&i) {
                game.place_and_render();
            }
            game.hold();
            *item = game.blocks.falling.points;
        }

        assert_eq!(actual, expected);
    }

    #[test_case(
        |game| game.move_by(Vector2I::LEFT),
        |game| game.blocks.falling.position,
        create_points([(0, 3), (0, 3)]);
        "move_left"
    )]
    #[test_case(
        |game| game.move_by(Vector2I::RIGHT),
        |game| game.blocks.falling.position,
        create_points([(2, 3), (2, 3)]);
        "move_right"
    )]
    #[test_case(
        |game| game.move_by(Vector2I::DOWN),
        |game| game.blocks.falling.position,
        create_points([(1, 4), (1, 5), (1, 6), (1, 7), (1, 3)]);
        "move_down"
    )]
    #[test_case(
        |game| game.rotate(true),
        |game| game.blocks.falling.rotation,
        [3, 2, 1, 0, 3];
        "rotate_left"
    )]
    #[test_case(
        |game| game.rotate(false),
        |game| game.blocks.falling.rotation,
        [1, 2, 3, 0, 1];
        "rotate_right"
    )]
    #[test_case(
        |game| game.hard_drop(false),
        |game| game.blocks.falling.position,
        create_points([(1, 7), (1, 3), (1, 5), (1, 3)]);
        "hard_drop"
    )]
    #[test_case(
        |game| game.hard_drop(true),
        |game| game.blocks.falling.position,
        create_points([(1, 3), (1, 3), (1, 3), (1, 2)]);
        "locking_hard_drop"
    )]
    fn test_movement<T, F, G, const N: usize>(
        modifier: F,
        property_getter: G,
        expected: [T; N],
    ) where
        T: PartialEq + Default + Copy + Debug,
        F: Fn(&mut TestGame),
        G: Fn(&mut TestGame) -> T,
    {
        let mut game = create_game(None);

        let mut actual = [T::default(); N];
        actual.fill_with(|| {
            modifier(&mut game);
            property_getter(&mut game)
        });

        assert_eq!(actual, expected);
    }

    #[test_case(TestGame::play, GameStateName::Active; "play")]
    #[test_case(TestGame::pause, GameStateName::Paused; "pause")]
    #[test_case(TestGame::resume,GameStateName::Active; "resume")]
    fn test_changing_state(
        modifier: fn(&mut TestGame),
        expected: GameStateName,
    ) {
        let mut game = create_game(None);
        modifier(&mut game);

        assert_eq!(game.get_state_name(), &expected);
    }
}
