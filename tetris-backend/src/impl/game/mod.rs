use core::mem;
use core::time::Duration;

use tetris_core::arrayvec::ArrayVec;
use tetris_core::block::{BlockId, FallingBlock};
use tetris_core::constants::MAX_BLOCK_ROTATION;
use tetris_core::game::{Game, GameStats, GameStatus};
use tetris_core::utils::Translate;
use tetris_core::{ScoredAction, Vec2I};

use crate::game::state::{GameBlocks, GameState};
use crate::game::{GameCache, GameComponents, GameConfig, GameOptions};

pub struct GameImpl<
    'a,
    'b,
    const BLOCK_CUBE_COUNT: usize,
    const BLOCK_COUNT: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_LENGTH: usize,
> {
    config: &'a GameConfig<BLOCK_CUBE_COUNT, BLOCK_COUNT>,
    cp: GameComponents<'b, BOARD_WIDTH, BOARD_HEIGHT, BLOCK_QUEUE_LENGTH>,
    blocks: GameBlocks<BLOCK_QUEUE_LENGTH>,
    state: GameState,
    cache: GameCache<BLOCK_CUBE_COUNT>,
}

#[must_use]
const fn next_rotation(initial_rotation: usize, by: i16) -> usize {
    ((initial_rotation + MAX_BLOCK_ROTATION) as i16 + by) as usize
        % MAX_BLOCK_ROTATION
}

impl<
    'a,
    'b,
    const BLOCK_CUBE_COUNT: usize,
    const BLOCK_COUNT: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_LENGTH: usize,
>
    GameImpl<
        'a,
        'b,
        BLOCK_CUBE_COUNT,
        BLOCK_COUNT,
        BOARD_WIDTH,
        BOARD_HEIGHT,
        BLOCK_QUEUE_LENGTH,
    >
{
    #[must_use]
    pub fn new(
        config: &'a GameConfig<BLOCK_CUBE_COUNT, BLOCK_COUNT>,
        options: &GameOptions,
        cp: GameComponents<'b, BOARD_WIDTH, BOARD_HEIGHT, BLOCK_QUEUE_LENGTH>,
    ) -> Self {
        let mut game = Self {
            config,
            cp,
            blocks: GameBlocks::new(),
            state: GameState::new(options),
            cache: GameCache::default(),
        };
        game.initialize();
        game
    }

    fn initialize(&mut self) {
        let id = self.cp.blocks_bag.next();
        self.generate_block(id, false);
        self.blocks.queue.fill_with(|| self.cp.blocks_bag.next());
        self.update_tick_duration();
        self.cp.ui.status_changed(self.state.status);
        self.cp.ui.level_changed(self.state.level);
        self.cp.ui.score_changed(self.state.score, &[]);
        self.cp.ui.lines_changed(self.state.lines, ArrayVec::new());
    }

    fn update_tick_duration(&mut self) {
        let tick_duration = (self.cp.tick_duration_coputer)(self.state.level);
        self.state.tick_timer.duration = tick_duration;
    }

    fn generate_block(&mut self, id: BlockId, update_ui: bool) {
        self.cache.falling_block = *self.config.block_points.points(id, 0);
        let (position, is_valid) = self.initial_position();
        self.blocks.falling = FallingBlock::new(id, position, 0, None);
        self.generate_ghost();
        if update_ui {
            self.falling_block_changed();
        }
        if !is_valid {
            self.state.status = GameStatus::Ended;
            self.cp.ui.status_changed(self.state.status);
        }
    }

    fn generate_new_block(&mut self) {
        let new_id = self.cp.blocks_bag.next();
        let id = if BLOCK_QUEUE_LENGTH == 0 {
            new_id
        } else {
            let next = mem::replace(&mut self.blocks.queue[0], new_id);
            self.blocks.queue.rotate_left(1);
            self.cp.ui.blocks_queue_changed(&self.blocks.queue);
            next
        };
        self.generate_block(id, true);
    }

    fn initial_position(&self) -> (Vec2I, bool) {
        let mut position = self.config.initial_block_position;
        let min_y = self
            .cache
            .falling_block
            .iter()
            .map(|p| p.y)
            .min()
            .unwrap_or(0);
        let valid = loop {
            let points = self.cache.falling_block.translated(position);
            let valid = self.cp.board.points_valid(&points);
            if !valid && min_y + position.y > 0 {
                position.y -= 1;
            } else {
                break valid;
            }
        };
        (position, valid)
    }

    fn insert_block(&mut self) {
        let position = self.blocks.falling.position;
        let block = self.cache.falling_block.translated(position);
        self.cp.board.insert_block(&block, self.blocks.falling.id);
        self.cp.ui.board_changed(self.cp.board.points());
    }

    fn collapse_lines(&mut self) {
        let line_indices = self.cp.board.collapse_lines();
        let line_count = line_indices.len() as u8;
        self.add_points_for_line_clear(line_count);
        self.state.lines += u64::from(line_count);
        let level = (self.cp.level_computer)(
            self.state.initial_level,
            self.state.lines,
        );
        if level != self.state.level {
            self.state.level = level;
            self.update_tick_duration();
            self.cp.ui.level_changed(self.state.level);
        }
        if line_count > 0 {
            self.cp.ui.lines_changed(self.state.lines, line_indices);
        }
        self.cp.ui.board_changed(self.cp.board.points());
    }

    fn add_points_for_line_clear(&mut self, lines: u8) {
        let mut actions = ArrayVec::<_, 2>::new();
        if let Some(action) = self.line_clear_scored_action(lines) {
            actions.push(action);
        }
        if self.cp.board.is_empty() {
            actions.push(ScoredAction::PerfectClear);
        }
        self.add_points(&actions, Some(lines));
    }

    const fn line_clear_scored_action(
        &self,
        lines: u8,
    ) -> Option<ScoredAction> {
        if self.is_t_spin() {
            Some(ScoredAction::TSpin)
        } else if self.is_mini_t_spin() {
            Some(ScoredAction::MiniTSpin)
        } else if lines > 0 {
            Some(ScoredAction::LineClear)
        } else {
            None
        }
    }

    #[allow(clippy::unused_self)]
    const fn is_t_spin(&self) -> bool {
        false
    }

    #[allow(clippy::unused_self)]
    const fn is_mini_t_spin(&self) -> bool {
        false
    }

    fn can_move_by(&self, by: Vec2I) -> bool {
        let position = self.blocks.falling.position + by;
        let translated = self.cache.falling_block.translated(position);
        self.cp.board.points_valid(&translated)
    }

    fn can_rotate(
        &self,
        new_rotation: usize,
    ) -> Option<[Vec2I; BLOCK_CUBE_COUNT]> {
        let id = self.blocks.falling.id;
        let rotated = *self.config.block_points.points(id, new_rotation);
        let translated = rotated.translated(self.blocks.falling.position);
        self.cp.board.points_valid(&translated).then_some(rotated)
    }

    fn hard_drop_distance(&self) -> u8 {
        let mut distance = 0;
        let position = self.blocks.falling.position + Vec2I::DOWN;
        let mut points = self.cache.falling_block.translated(position);
        while self.cp.board.points_valid(&points) {
            distance += 1;
            points = points.translated(Vec2I::DOWN);
        }
        distance as u8
    }

    fn add_points(&mut self, actions: &[ScoredAction], lines: Option<u8>) {
        let level = self.state.level;
        let points = self.cp.score_computer.compute(actions, level, lines);
        self.state.score += points.iter().map(|p| p.value).sum::<u64>();
        self.cp.ui.score_changed(self.state.score, &points);
    }

    fn place_falling_block(&mut self) {
        self.insert_block();
        self.collapse_lines();
        self.blocks.hold.reset();
        self.generate_new_block();
    }

    fn perform_soft_drop(&mut self) {
        if self.can_move_by(Vec2I::DOWN) {
            self.blocks.falling.position.y += 1;
            self.move_ghost_up(1);
            self.falling_block_changed();
        } else {
            self.place_falling_block();
        }
    }

    fn generate_ghost(&mut self) {
        let distance = self.hard_drop_distance();
        let offset = self.state.ghost_enabled.then_some(distance);
        self.blocks.falling.ghost_y_offset = offset;
    }

    const fn move_ghost_up(&mut self, distance: u8) {
        if let Some(offset) = &mut self.blocks.falling.ghost_y_offset {
            *offset -= distance;
        }
    }

    fn falling_block_changed(&mut self) {
        let block = self.blocks.falling.clone();
        self.cp.ui.falling_block_changed(block);
    }
}

impl<
    const BLOCK_CUBE_COUNT: usize,
    const BLOCK_COUNT: usize,
    const BOARD_WIDTH: usize,
    const BOARD_HEIGHT: usize,
    const BLOCK_QUEUE_LENGTH: usize,
> Game
    for GameImpl<
        '_,
        '_,
        BLOCK_CUBE_COUNT,
        BLOCK_COUNT,
        BOARD_WIDTH,
        BOARD_HEIGHT,
        BLOCK_QUEUE_LENGTH,
    >
{
    fn status(&self) -> GameStatus {
        self.state.status
    }

    fn stats(&self) -> GameStats {
        GameStats::new(self.state.level, self.state.score)
    }

    fn move_by(&mut self, by: i16) {
        let shift_vec = Vec2I::new(by, 0);
        if self.can_move_by(shift_vec) {
            self.blocks.falling.position += shift_vec;
            self.generate_ghost();
            self.falling_block_changed();
        }
    }

    fn rotate(&mut self, by: i16) {
        let new_rotation = next_rotation(self.blocks.falling.rotation, by);
        if let Some(rotated_points) = self.can_rotate(new_rotation) {
            self.blocks.falling.rotation = new_rotation;
            self.cache.falling_block = rotated_points;
            self.generate_ghost();
            self.falling_block_changed();
        }
    }

    fn hard_drop(&mut self, lock: bool) {
        let distance = self.hard_drop_distance();
        if distance == 0 {
            self.place_falling_block();
        } else {
            self.blocks.falling.position.y += i16::from(distance);
            self.move_ghost_up(distance);
            self.falling_block_changed();
            self.add_points(&[ScoredAction::HardDrop(distance)], None);
            if lock {
                self.place_falling_block();
            }
        }
        self.state.tick_timer.reset();
    }

    fn soft_drop(&mut self) {
        self.add_points(&[ScoredAction::SoftDrop], None);
        self.perform_soft_drop();
        self.state.tick_timer.reset();
    }

    fn hold(&mut self) {
        if self.blocks.hold.can_store() {
            let id = self.blocks.falling.id;
            self.cp.ui.hold_block_changed(id);
            if let Some(held_block_id) = self.blocks.hold.store(id).unwrap() {
                self.generate_block(held_block_id, true);
            } else {
                self.generate_new_block();
            }
            self.state.tick_timer.reset();
        }
    }

    fn play(&mut self) {
        self.state.status = GameStatus::Active;
        self.cp.ui.status_changed(self.state.status);
        self.cp.ui.board_changed(self.cp.board.points());
        self.cp.ui.blocks_queue_changed(&self.blocks.queue);
        self.falling_block_changed();
    }

    fn pause(&mut self) {
        self.state.status = GameStatus::Paused;
        self.cp.ui.status_changed(self.state.status);
    }

    fn resume(&mut self) {
        self.state.status = GameStatus::Active;
        self.cp.ui.status_changed(self.state.status);
    }

    fn process(&mut self, delta: Duration) {
        if self.state.status == GameStatus::Active {
            for _ in 0..self.state.tick_timer.tick_count(delta) {
                self.perform_soft_drop();
            }
        }
        if self.state.status != GameStatus::Paused {
            let lines_animation = self.cp.ui.lines_animation();
            self.cp.ui.animation_frame(delta);
            if lines_animation && !self.cp.ui.lines_animation() {
                self.cp.ui.board_changed(self.cp.board.points());
            }
        }
        self.cp.ui.process(delta);
    }

    fn lines_animation(&self) -> bool {
        self.cp.ui.lines_animation()
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use test_case::test_case;
    use tetris_core::block::{BlockPoints, BlockShape};
    use tetris_core::points;

    use super::*;
    use crate::game::{GameConfig, GameOptions};
    use crate::r#impl::BoardImpl;
    use crate::test::mocks::{BlocksBagMock, ScoreComputerMock, UiMock};

    const BLOCK_CUBE_COUNT: usize = 2;
    const BLOCK_COUNT: usize = 7;
    type TestGame<'a, 'b> =
        GameImpl<'a, 'b, BLOCK_CUBE_COUNT, BLOCK_COUNT, 10, 21, 3>;

    const POINTS: [Vec2I; BLOCK_CUBE_COUNT] = points![(0, 0), (1, 0)];
    const SHAPE: BlockShape<BLOCK_CUBE_COUNT> =
        BlockShape::new(POINTS, Vec2I::ZERO);
    const CONFIG: GameConfig<BLOCK_CUBE_COUNT, BLOCK_COUNT> = GameConfig {
        block_points: BlockPoints::new(&[SHAPE; BLOCK_COUNT]),

        initial_block_position: Vec2I::new(1, 1),
    };

    fn with_game(action: impl FnOnce(&mut TestGame)) {
        let options = GameOptions {
            initial_level: 1,
            ghost_enabled: false,
        };

        let mut board = BoardImpl::new();
        let mut bag = BlocksBagMock::new(BLOCK_COUNT);
        let mut level_computer = |_, _| 0;
        let mut score_computer = ScoreComputerMock::new();
        let mut tick_duration_computer = |l| Duration::from_millis(l);
        let mut ui = UiMock::new();

        let components = GameComponents {
            board: &mut board,
            blocks_bag: &mut bag,
            level_computer: &mut level_computer,
            score_computer: &mut score_computer,
            tick_duration_coputer: &mut tick_duration_computer,
            ui: &mut ui,
        };

        let mut game = GameImpl::new(&CONFIG, &options, components);

        action(&mut game);
    }

    #[test]
    fn test_new() {
        let expected_falling_block = FallingBlock::new(
            BlockId(0),
            CONFIG.initial_block_position,
            0,
            None,
        );

        with_game(|game| {
            assert_eq!(game.blocks.falling, expected_falling_block);
            assert_eq!(game.blocks.hold.can_store(), true);
            assert_eq!(game.cp.board.is_empty(), true);
            assert_eq!(game.status(), GameStatus::Initialized);
            assert_eq!(game.stats(), GameStats::new(1, 0));
        });
    }

    #[test_case(|_| {}, GameStatus::Initialized; "initial")]
    #[test_case(|game| game.play(), GameStatus::Active; "play")]
    #[test_case(|game| game.pause(), GameStatus::Paused; "pause")]
    #[test_case(|game| game.resume(), GameStatus::Active; "resume")]
    fn test_status(action: impl Fn(&mut TestGame), expected: GameStatus) {
        with_game(|game| {
            action(game);

            assert_eq!(game.state.status, expected);
        });
    }

    #[test_case(Vec2I::ZERO, 0, Vec2I::ZERO; "zero")]
    #[test_case(Vec2I::new(5, 0), -2, Vec2I::new(3, 0); "left_valid")]
    #[test_case(Vec2I::new(0, 0), -2, Vec2I::new(0, 0); "left_invalid")]
    #[test_case(Vec2I::new(5, 0), 2, Vec2I::new(7, 0); "right_valid")]
    #[test_case(Vec2I::new(8, 0), 2, Vec2I::new(8, 0); "right_invalid")]
    fn test_move_by(position: Vec2I, by: i16, expected_position: Vec2I) {
        with_game(|game| {
            game.blocks.falling.position = position;
            game.move_by(by);

            assert_eq!(game.blocks.falling.position, expected_position);
        });
    }

    #[test_case(Vec2I::ZERO, 0, 0, 0; "zero")]
    #[test_case(Vec2I::new(5, 10), 0, 1, 1; "right_1_valid")]
    #[test_case(Vec2I::new(5, 10), 0, 2, 2; "right_2_valid")]
    #[test_case(Vec2I::new(5, 10), 0, 3, 3; "right_3_valid")]
    #[test_case(Vec2I::ZERO, 1, 1, 1; "right_1_invalid")]
    #[test_case(Vec2I::ZERO, 0, 2, 0; "right_2_invalid")]
    #[test_case(Vec2I::new(9, 0), 1, 3, 1; "right_3_invalid")]
    #[test_case(Vec2I::ZERO, 0, 4, 0; "right_overflow")]
    #[test_case(Vec2I::new(5, 10), 0, -1, 3; "left_1_valid")]
    #[test_case(Vec2I::new(5, 10), 0, -2, 2; "left_2_valid")]
    #[test_case(Vec2I::new(5, 10), 0, -3, 1; "left_3_valid")]
    #[test_case(Vec2I::ZERO, 0, -1, 0; "left_1_invalid")]
    #[test_case(Vec2I::ZERO, 0, -2, 0; "left_2_invalid")]
    #[test_case(Vec2I::new(0, 20), 0, -3, 0; "left_3_invalid")]
    #[test_case(Vec2I::ZERO, 0, -4, 0; "left_overflow")]
    fn test_rotate(
        position: Vec2I,
        rotation: usize,
        by: i16,
        expected_rotation: usize,
    ) {
        with_game(|game| {
            game.blocks.falling.position = position;
            game.blocks.falling.rotation = rotation;
            game.rotate(by);

            assert_eq!(game.blocks.falling.rotation, expected_rotation);
        });
    }

    #[test_case(
        &[],
        true,
        BlockId(1),
        Vec2I::new(1, 1),
        GameStatus::Initialized;
        "locked_empty"
    )]
    #[test_case(
        &[Vec2I::new(1, 11)],
        true,
        BlockId(1),
        Vec2I::new(1, 1),
        GameStatus::Initialized;
        "locked_center"
    )]
    #[test_case(
        &[Vec2I::new(1, 2)],
        true,
        BlockId(1),
        Vec2I::new(1, 0),
        GameStatus::Initialized;
        "locked_top"
    )]
    #[test_case(
        &[Vec2I::new(1, 0), Vec2I::new(1, 2)],
        true,
        BlockId(1),
        Vec2I::new(1, 0),
        GameStatus::Ended;
        "locked_game_end"
    )]
    #[test_case(
        &[],
        false,
        BlockId(0),
        Vec2I::new(1, 20),
        GameStatus::Initialized;
        "empty"
    )]
    #[test_case(
        &[Vec2I::new(1, 11)],
        false,
        BlockId(0),
        Vec2I::new(1, 10),
        GameStatus::Initialized;
        "center"
    )]
    #[test_case(
        &[Vec2I::new(1, 2)],
        false,
        BlockId(1),
        Vec2I::new(1, 0),
        GameStatus::Initialized;
        "new_block"
    )]
    #[test_case(
        &[Vec2I::new(1, 0), Vec2I::new(1, 2)],
        false,
        BlockId(1),
        Vec2I::new(1, 0),
        GameStatus::Ended;
        "game_end"
    )]
    fn test_hard_drop(
        insert_block: &[Vec2I],
        lock: bool,
        expected_id: BlockId,
        expected_position: Vec2I,
        expected_status: GameStatus,
    ) {
        with_game(|game| {
            game.cp.board.insert_block(insert_block, BlockId::default());
            game.hard_drop(lock);

            assert_eq!(game.blocks.falling.id, expected_id);
            assert_eq!(game.blocks.falling.position, expected_position);
            assert_eq!(game.state.status, expected_status);
        });
    }

    #[test_case(
        &[],
        Vec2I::new(1, 2),
        GameStatus::Initialized;
        "empty"
    )]
    #[test_case(
        &[Vec2I::new(1, 2)],
        Vec2I::new(1, 0),
        GameStatus::Initialized;
        "new_block"
    )]
    #[test_case(
        &[Vec2I::new(1, 0), Vec2I::new(1, 2)],
        Vec2I::new(1, 0),
        GameStatus::Ended;
        "game_end"
    )]
    fn test_soft_drop(
        insert_block: &[Vec2I],
        expected_position: Vec2I,
        expected_status: GameStatus,
    ) {
        with_game(|game| {
            game.cp.board.insert_block(insert_block, BlockId::default());
            game.soft_drop();

            assert_eq!(game.blocks.falling.position, expected_position);
            assert_eq!(game.state.status, expected_status);
        });
    }

    #[test_case(None, BlockId(1), BlockId(0); "can_store")]
    #[test_case(Some(BlockId(2)), BlockId(0), BlockId(2); "store_blocked")]
    fn test_hold(
        stored_id: Option<BlockId>,
        expected_id: BlockId,
        expected_stored_id: BlockId,
    ) {
        with_game(|game| {
            if let Some(id) = stored_id {
                _ = game.blocks.hold.store(id);
            }
            game.hold();

            assert_eq!(game.blocks.falling.id, expected_id);
            game.blocks.hold.reset();
            assert_eq!(
                game.blocks.hold.store(BlockId::default()).unwrap(),
                Some(expected_stored_id)
            );
        });
    }

    #[test_case(
        Duration::from_millis(5),
        BlockId(0),
        Vec2I::new(1, 6),
        GameStatus::Active;
        "delta_5ms"
    )]
    #[test_case(
        Duration::from_millis(50),
        BlockId(2),
        Vec2I::new(1, 12),
        GameStatus::Active;
        "delta_50ms"
    )]
    #[test_case(
        Duration::from_millis(500),
        BlockId(2),
        Vec2I::new(1, 0),
        GameStatus::Ended;
        "delta_500ms"
    )]
    fn test_process(
        delta: Duration,
        expected_id: BlockId,
        expected_position: Vec2I,
        expected_status: GameStatus,
    ) {
        with_game(|game| {
            game.play();
            game.process(delta);

            assert_eq!(game.blocks.falling.id, expected_id);
            assert_eq!(game.blocks.falling.position, expected_position);
            assert_eq!(game.state.status, expected_status);
        });
    }
}
