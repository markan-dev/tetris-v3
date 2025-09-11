use core::iter;
use core::time::Duration;

use tetris_core::arrayvec::ArrayVec;
use tetris_core::block::BlockId;
use tetris_core::constants::ROTATION_C;
use tetris_core::game::{Game, GameOptions, GameState, GameStatus};
use tetris_core::utils::Translate;
use tetris_core::{ScoredAction, Vec2I, Vec2U, utils};

use crate::game::{GameComponents, GameConfig};

pub struct GameImpl<
    'a,
    'b,
    const BLOCK_CUBE_C: usize,
    const BLOCK_C: usize,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
> {
    config: &'a GameConfig<BLOCK_CUBE_C, BLOCK_C>,
    options: GameOptions,
    cp: GameComponents<'b, BOARD_X, BOARD_Y, MAX_POINTS_C>,
    state: GameState<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, MAX_POINTS_C>,
}

#[must_use]
const fn next_rotation(initial_rotation: usize, by: i16) -> usize {
    ((initial_rotation + ROTATION_C) as i16 + by) as usize % ROTATION_C
}

impl<
    'a,
    'b,
    const BLOCK_CUBE_C: usize,
    const BLOCK_C: usize,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
>
    GameImpl<
        'a,
        'b,
        BLOCK_CUBE_C,
        BLOCK_C,
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
    >
{
    #[must_use]
    pub fn new(
        config: &'a GameConfig<BLOCK_CUBE_C, BLOCK_C>,
        options: GameOptions,
        cp: GameComponents<'b, BOARD_X, BOARD_Y, MAX_POINTS_C>,
    ) -> Self {
        let level = options.initial_level;
        let block_queue = utils::from_fn(|| cp.blocks_bag.next());
        let tick_duration = (cp.tick_duration_coputer)(options.initial_level);
        let mut game = Self {
            config,
            options,
            cp,
            state: GameState::new(level, block_queue, tick_duration),
        };
        game.generate_new_block();
        game
    }

    fn update_tick_duration(&mut self) {
        let level = self.state.level.get();
        let tick_duration = (self.cp.tick_duration_coputer)(level);
        self.state.timer.duration = tick_duration;
    }

    fn generate_block(&mut self, id: BlockId) {
        let (position, is_valid) = self.initial_position();
        self.state.cur_block_id.set(id);
        self.state.cur_block_pos.set(position);
        self.state.cur_block_rotation.set(0);
        self.state.ghost_offset.set(self.hard_drop_distance());
        if !is_valid {
            self.state.status.set(GameStatus::Ended);
        }
    }

    fn generate_new_block(&mut self) {
        let new_id = self.cp.blocks_bag.next();
        let id = if BLOCK_QUEUE_L == 0 {
            new_id
        } else {
            let next = self.state.block_queue[0];
            let mut new_queue = self
                .state
                .block_queue
                .into_iter()
                .skip(1)
                .chain(iter::once(new_id));
            let block_queue = utils::from_fn(|| new_queue.next().unwrap());
            self.state.block_queue.set(block_queue);
            next
        };
        self.generate_block(id);
    }

    const fn cur_block_points(&self) -> &[Vec2I; BLOCK_CUBE_C] {
        let id = self.state.cur_block_id.get();
        let rotation = self.state.cur_block_rotation.get();
        self.config.block_points.get(id, rotation)
    }

    fn initial_position(&self) -> (Vec2I, bool) {
        let mut position = self.config.initial_block_position;
        let min_y = self
            .cur_block_points()
            .iter()
            .map(|p| p.y)
            .min()
            .unwrap_or(0);
        let valid = loop {
            let points = self.cur_block_points().translated(position);
            let valid = self.board_points_valid(&points);
            if !valid && min_y + position.y > 0 {
                position.y -= 1;
            } else {
                break valid;
            }
        };
        (position, valid)
    }

    fn insert_block(&mut self) {
        let position = self.state.cur_block_pos.get();
        let block = self.cur_block_points().translated(position);
        let id = self.state.cur_block_id.get();
        self.insert_into_board(&block, id);
    }

    fn is_board_empty(&self) -> bool {
        self.state
            .board
            .iter()
            .all(|r| r.iter().all(Option::is_none))
    }

    fn board_points_valid(&self, points: &[Vec2I]) -> bool {
        points.iter().all(|p| {
            if Vec2U::new(BOARD_X, BOARD_Y).valid_position(*p) {
                let Vec2U { x, y } = p.as_vec2u();
                return self.state.board[y][x].is_none();
            }
            false
        })
    }

    fn insert_into_board(&mut self, points: &[Vec2I], block_id: BlockId) {
        self.state.board.modify(|board| {
            for point in points {
                let Vec2U { x, y } = point.as_vec2u();
                board[y][x] = Some(block_id);
            }
        });
    }

    fn collapse_board(&mut self) -> ArrayVec<usize, BOARD_Y> {
        let line_indices = self
            .state
            .board
            .iter()
            .enumerate()
            .filter_map(|(i, line)| {
                line.iter().all(Option::is_some).then_some(i)
            })
            .collect::<ArrayVec<_, BOARD_Y>>();
        self.state.board.modify(|board| {
            line_indices.iter().for_each(|p| board[*p].fill(None));
        });
        self.collapse(&line_indices);
        line_indices
    }

    fn collapse(&mut self, line_indices: &[usize]) {
        if line_indices.is_empty() || BOARD_X == 0 || BOARD_Y == 0 {
            return;
        }

        let mut indices = line_indices.iter().rev().peekable();
        let mut destination_i = *indices.next().unwrap();

        for src_i in (0..destination_i).rev() {
            if let Some(i) = indices.peek()
                && src_i == **i
            {
                indices.next();
                continue;
            }
            self.state.board.modify(|board| {
                board[destination_i] = board[src_i];
                board[src_i].fill(None);
            });
            destination_i -= 1;
        }
        self.state.board.modify(|board| {
            board[0].fill(None);
        });
    }

    fn collapse_lines(&mut self) {
        let line_indices = self.collapse_board();
        let line_count = line_indices.len() as u8;
        self.add_points_for_line_clear(line_count);
        let mut new_lines = self.state.lines.get();
        new_lines += u64::from(line_count);
        self.state.lines.set(new_lines);
        let initial = self.options.initial_level;
        let level = (self.cp.level_computer)(initial, new_lines);
        if level != self.state.level.get() {
            self.state.level.set(level);
            self.update_tick_duration();
        }
    }

    fn add_points_for_line_clear(&mut self, lines: u8) {
        let mut actions = ArrayVec::<_, 2>::new();
        if let Some(action) = self.line_clear_scored_action(lines) {
            actions.push(action);
        }
        if self.is_board_empty() {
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
        let position = self.state.cur_block_pos.get();
        let translated = self.cur_block_points().translated(position + by);
        self.board_points_valid(&translated)
    }

    fn can_rotate(&self, new_rotation: usize) -> bool {
        let id = self.state.cur_block_id.get();
        let position = self.state.cur_block_pos.get();
        let rotated = self.config.block_points.get(id, new_rotation);
        let translated = rotated.translated(position);
        self.board_points_valid(&translated)
    }

    fn hard_drop_distance(&self) -> u8 {
        let mut distance = 0;
        let position = self.state.cur_block_pos.get() + Vec2I::DOWN;
        let points = self.cur_block_points();
        let mut points = points.translated(position);
        while self.board_points_valid(&points) {
            distance += 1;
            points = points.translated(Vec2I::DOWN);
        }
        distance as u8
    }

    fn add_points(&mut self, actions: &[ScoredAction], lines: Option<u8>) {
        let level = self.state.level.get();
        let points = self.cp.score_computer.compute(actions, level, lines);
        let score = self.state.score.get();
        let score_delta = points.iter().map(|p| p.value).sum::<u64>();
        self.state.score.set(score + score_delta);
        self.state.points.set(points);
    }

    fn place_cur_block(&mut self) {
        self.insert_block();
        self.collapse_lines();
        self.state.can_hold.set(true);
        self.generate_new_block();
    }

    fn perform_soft_drop(&mut self) {
        if self.can_move_by(Vec2I::DOWN) {
            let new_position = self.state.cur_block_pos.get() + Vec2I::DOWN;
            self.state.cur_block_pos.set(new_position);
        } else {
            self.place_cur_block();
        }
    }
}

impl<
    const BLOCK_CUBE_C: usize,
    const BLOCK_C: usize,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
> Game<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, MAX_POINTS_C>
    for GameImpl<
        '_,
        '_,
        BLOCK_CUBE_C,
        BLOCK_C,
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
    >
{
    fn state(
        &self,
    ) -> &GameState<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, MAX_POINTS_C> {
        &self.state
    }

    fn reset_state_changes(&mut self) {
        self.state.reset();
    }

    fn move_x(&mut self, by: i16) {
        let shift_vec = Vec2I::new(by, 0);
        if self.can_move_by(shift_vec) {
            let new_position = self.state.cur_block_pos.get() + shift_vec;
            self.state.cur_block_pos.set(new_position);
            self.state.ghost_offset.set(self.hard_drop_distance());
        }
    }

    fn rotate(&mut self, by: i16) {
        let rotation = self.state.cur_block_rotation.get();
        let next_rotation = next_rotation(rotation, by);
        if self.can_rotate(next_rotation) {
            self.state.cur_block_rotation.set(next_rotation);
            self.state.ghost_offset.set(self.hard_drop_distance());
        }
    }

    fn hard_drop(&mut self, lock: bool) {
        let distance = self.hard_drop_distance();
        if distance == 0 {
            self.place_cur_block();
        } else {
            let offset = Vec2I::new(0, i16::from(distance));
            let new_position = self.state.cur_block_pos.get() + offset;
            self.state.cur_block_pos.set(new_position);
            let new_ghost_offset = self.state.ghost_offset.get() - distance;
            self.state.ghost_offset.set(new_ghost_offset);
            self.add_points(&[ScoredAction::HardDrop(distance)], None);
            if lock {
                self.place_cur_block();
            }
        }
        self.state.timer.reset();
    }

    fn soft_drop(&mut self) {
        self.add_points(&[ScoredAction::SoftDrop], None);
        self.perform_soft_drop();
        self.state.timer.reset();
    }

    fn hold(&mut self) {
        if self.state.can_hold.get() {
            let held_id = self.state.cur_block_id.get();
            if let Some(held_block_id) = self.state.hold_block.get() {
                self.generate_block(held_block_id);
            } else {
                self.generate_new_block();
            }
            self.state.hold_block.set(Some(held_id));
            self.state.timer.reset();
        }
    }

    fn play(&mut self) {
        self.state.status.set(GameStatus::Active);
    }

    fn pause(&mut self) {
        self.state.status.set(GameStatus::Paused);
    }

    fn resume(&mut self) {
        self.state.status.set(GameStatus::Active);
    }

    fn process(&mut self, delta: Duration) {
        if self.state.status.get() == GameStatus::Active {
            self.state.timer.update(delta);
            for _ in 0..self.state.timer.tick_count() {
                self.perform_soft_drop();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use test_case::test_case;
    use tetris_core::block::{BlockPoints, BlockShape};
    use tetris_core::points;

    use super::*;
    use crate::game::GameConfig;
    use crate::test::mocks::{BlocksBagMock, ScoreComputerMock};

    const BLOCK_CUBE_C: usize = 2;
    const BLOCK_C: usize = 7;
    type TestGame<'a, 'b> =
        GameImpl<'a, 'b, BLOCK_CUBE_C, BLOCK_C, 10, 21, 3, 0>;

    const POINTS: [Vec2I; BLOCK_CUBE_C] = points![(0, 0), (1, 0)];
    const SHAPE: BlockShape<BLOCK_CUBE_C> =
        BlockShape::new(POINTS, Vec2I::ZERO);
    const GAME_CONFIG: GameConfig<BLOCK_CUBE_C, BLOCK_C> = GameConfig {
        block_points: BlockPoints::new(&[SHAPE; _]),

        initial_block_position: Vec2I::new(1, 1),
    };

    fn with_game(action: impl FnOnce(&mut TestGame)) {
        let options = GameOptions { initial_level: 1 };

        let mut bag = BlocksBagMock::new(BLOCK_C);
        let mut level_computer = |_, _| 0;
        let mut score_computer = ScoreComputerMock::new();
        let mut tick_duration_computer = |l| Duration::from_millis(l);

        let components = GameComponents {
            blocks_bag: &mut bag,
            level_computer: &mut level_computer,
            score_computer: &mut score_computer,
            tick_duration_coputer: &mut tick_duration_computer,
        };

        let mut game = GameImpl::new(&GAME_CONFIG, options, components);

        action(&mut game);
    }

    #[test]
    fn test_new() {
        let expected_id = BlockId(0);
        let expected_pos = Vec2I::new(1, 1);
        let expected_rotation = 0;
        with_game(|game| {
            assert_eq!(game.state.cur_block_id.get(), expected_id);
            assert_eq!(game.state.cur_block_pos.get(), expected_pos);
            assert_eq!(game.state.cur_block_rotation.get(), expected_rotation);
            assert_eq!(game.state.can_hold.get(), true);
            assert_eq!(game.is_board_empty(), true);
        });
    }

    #[test_case(|_| {}, GameStatus::Initialized; "initial")]
    #[test_case(|game| game.play(), GameStatus::Active; "play")]
    #[test_case(|game| game.pause(), GameStatus::Paused; "pause")]
    #[test_case(|game| game.resume(), GameStatus::Active; "resume")]
    fn test_status(action: impl Fn(&mut TestGame), expected: GameStatus) {
        with_game(|game| {
            action(game);

            assert_eq!(game.state.status.get(), expected);
        });
    }

    #[test_case(Vec2I::ZERO, 0, Vec2I::ZERO; "zero")]
    #[test_case(Vec2I::new(5, 0), -2, Vec2I::new(3, 0); "left_valid")]
    #[test_case(Vec2I::new(0, 0), -2, Vec2I::new(0, 0); "left_invalid")]
    #[test_case(Vec2I::new(5, 0), 2, Vec2I::new(7, 0); "right_valid")]
    #[test_case(Vec2I::new(8, 0), 2, Vec2I::new(8, 0); "right_invalid")]
    fn test_move_by(position: Vec2I, by: i16, expected_position: Vec2I) {
        with_game(|game| {
            game.state.cur_block_pos.set(position);
            game.move_x(by);

            let actual_position = game.state.cur_block_pos.get();

            assert_eq!(actual_position, expected_position);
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
            game.state.cur_block_pos.set(position);
            game.state.cur_block_rotation.set(rotation);
            game.rotate(by);

            let actual_rotation = game.state.cur_block_rotation.get();

            assert_eq!(actual_rotation, expected_rotation);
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
            game.insert_into_board(insert_block, BlockId::default());
            game.hard_drop(lock);

            assert_eq!(game.state.cur_block_id.get(), expected_id);
            assert_eq!(game.state.cur_block_pos.get(), expected_position);
            assert_eq!(game.state.status.get(), expected_status);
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
            game.insert_into_board(insert_block, BlockId::default());
            game.soft_drop();

            let actual_position = game.state.cur_block_pos.get();

            assert_eq!(actual_position, expected_position);
            assert_eq!(game.state.status.get(), expected_status);
        });
    }

    #[test_case(true, BlockId(1), Some(BlockId(0)); "can_store")]
    #[test_case(false, BlockId(0), None; "store_blocked")]
    fn test_hold(
        can_hold: bool,
        expected_id: BlockId,
        expected_stored_id: Option<BlockId>,
    ) {
        with_game(|game| {
            game.state.can_hold.set(can_hold);
            game.hold();

            let stored_id = game.state.hold_block.get();

            assert_eq!(stored_id, expected_stored_id);
            assert_eq!(game.state.cur_block_id.get(), expected_id);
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

            assert_eq!(game.state.cur_block_id.get(), expected_id);
            assert_eq!(game.state.cur_block_pos.get(), expected_position);
            assert_eq!(game.state.status.get(), expected_status);
        });
    }
}
