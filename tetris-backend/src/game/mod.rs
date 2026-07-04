mod components;
mod config;
mod state;
mod status;

use core::time::Duration;

pub use components::*;
pub use config::*;
pub use state::*;
pub use status::*;
use tetris_core::arrayvec::ArrayVec;
use tetris_core::block::{Block, BlockId};
use tetris_core::computers::score_computer::ScoredAction;
use tetris_core::constants::ROTATION_C;
use tetris_core::math::{Point, Translate};
use tetris_core::{Board, Game, avec};

#[must_use]
pub fn block_points<const BLOCK_CUBE_C: usize, const BLOCK_C: usize>(
    config: &GameConfig<BLOCK_CUBE_C, BLOCK_C>,
    block: &Block,
) -> [Point; BLOCK_CUBE_C] {
    let points = config.block_points.get(block.id, block.rotation);
    points.translated(block.position)
}

#[must_use]
pub fn drop_distance<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
>(
    board: &dyn Board<BOARD_X, BOARD_Y, BLOCK_CUBE_C>,
    buf: &[[Option<BlockId>; BOARD_X]; BOARD_Y],
    points: [Point; BLOCK_CUBE_C],
) -> i32 {
    let mut points = points.translated(Point::DOWN);
    let mut distance = 0;
    while board.points_valid(buf, &points) {
        distance += 1;
        points = points.translated(Point::DOWN);
    }
    distance
}

pub struct GameImpl<
    'a,
    'b,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_C: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_SCORED_ACTION_C: usize,
    const MAX_POINTS_C: usize,
> {
    config: GameConfig<'a, BLOCK_CUBE_C, BLOCK_C>,
    cp: GameComponents<
        'b,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_SCORED_ACTION_C,
        MAX_POINTS_C,
    >,
    state:
        GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>,
}

type ScoredActions<const MAX_SCORED_ACTION_C: usize> =
    ArrayVec<ScoredAction, MAX_SCORED_ACTION_C>;

impl<
    'a,
    'b,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_C: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_SCORED_ACTION_C: usize,
    const MAX_POINTS_C: usize,
>
    GameImpl<
        'a,
        'b,
        BOARD_X,
        BOARD_Y,
        BLOCK_C,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_SCORED_ACTION_C,
        MAX_POINTS_C,
    >
{
    #[must_use]
    pub const fn new(
        config: GameConfig<'a, BLOCK_CUBE_C, BLOCK_C>,
        state: GameState<
            BOARD_X,
            BOARD_Y,
            BLOCK_CUBE_C,
            BLOCK_QUEUE_L,
            MAX_POINTS_C,
        >,
        cp: GameComponents<
            'b,
            BOARD_X,
            BOARD_Y,
            BLOCK_CUBE_C,
            BLOCK_QUEUE_L,
            MAX_SCORED_ACTION_C,
            MAX_POINTS_C,
        >,
    ) -> Self {
        Self { config, cp, state }
    }

    fn generate_block(&mut self, id: BlockId) {
        let mut position = self.config.initial_block_pos;
        let points = self.config.block_points.get(id, 0);
        let min_y = points.iter().map(|p| p.y).min().unwrap_or(0);
        let valid = loop {
            let points = points.translated(position);
            let valid =
                self.cp.board.points_valid(&self.state.board_buf, &points);
            if !valid && (min_y + position.y > 0) {
                position.y -= 1;
            } else {
                break valid;
            }
        };
        if !valid {
            self.state.status = GameStatus::Ended;
        }
        self.state.block = Block::new(id, position, 0);
        self.refresh_drop_distance();
    }

    fn refresh_drop_distance(&mut self) {
        let points = block_points(&self.config, &self.state.block);
        self.state.drop_distance =
            drop_distance(self.cp.board, &self.state.board_buf, points);
    }

    #[allow(clippy::unused_self)]
    const fn is_t_spin(&self) -> bool {
        false
    }

    #[allow(clippy::unused_self)]
    const fn is_mini_t_spin(&self) -> bool {
        false
    }

    fn set_rotation(&mut self, rotation: usize) {
        self.state.block.rotation = rotation;
        self.refresh_drop_distance();
    }

    const fn set_hold_block(&mut self, id: BlockId) -> Option<BlockId> {
        let held_id = self.state.hold_block;
        self.state.hold_block = Some(id);
        self.state.can_hold = false;
        held_id
    }

    fn set_level(&mut self, level: u64) {
        if level != self.state.level {
            self.state.level = level;
            let duration = self.cp.tick_duration_computer.compute(level);
            self.state.timer.set_duration(duration);
        }
    }

    fn set_points(
        &mut self,
        mut actions: ScoredActions<MAX_SCORED_ACTION_C>,
        placed: bool,
    ) {
        if placed {
            actions.extend(self.scored_actions_for_lines());
        }
        let level = self.state.level;
        let lines = placed.then_some(self.state.line_indices.len());
        let points = self.cp.score_computer.compute(actions, level, lines);
        if !points.is_empty() {
            self.state.score += points.iter().map(|p| p.value).sum::<u64>();
            self.state.points = points;
        }
    }

    fn generate_random_block(&mut self) {
        let buf = &mut self.state.block_queue;
        let new_id = self.cp.block_bag.next();
        let next_id = self.cp.block_queue.shift(buf, new_id);
        self.generate_block(next_id);
    }

    #[must_use]
    const fn next_rotation(&self, by: i32) -> usize {
        let rotation = self.state.block.rotation;
        (rotation + ROTATION_C).saturating_add_signed(by as isize) % ROTATION_C
    }

    #[must_use]
    fn can_move_by(&self, by: Point) -> bool {
        let moved_block = Block {
            position: self.state.block.position + by,
            ..self.state.block
        };
        let points = block_points(&self.config, &moved_block);
        self.cp.board.points_valid(&self.state.board_buf, &points)
    }

    #[must_use]
    fn can_rotate(&self, new_rotation: usize) -> bool {
        let rotated_block = Block {
            rotation: new_rotation,
            ..self.state.block
        };
        let points = block_points(&self.config, &rotated_block);
        self.cp.board.points_valid(&self.state.board_buf, &points)
    }

    fn scored_actions_for_lines(&self) -> ScoredActions<MAX_SCORED_ACTION_C> {
        [
            (self.is_t_spin(), ScoredAction::TSpin),
            (self.is_mini_t_spin(), ScoredAction::MiniTSpin),
            (self.state.board_buf.is_empty(), ScoredAction::PerfectClear),
        ]
        .into_iter()
        .filter_map(|(predicate, action)| predicate.then_some(action))
        .collect()
    }

    fn place_block(&mut self) {
        let block = &self.state.block;
        let points = block_points(&self.config, block);
        let buf = &mut self.state.board_buf;
        self.state.line_indices = self.cp.board.insert(buf, points, block.id);
        let line_count = self.state.line_indices.len();
        let lines = self.state.lines + line_count as u64;
        self.state.lines = lines;
        let level = self.cp.level_computer.compute(lines);
        self.set_level(level);
        self.generate_random_block();
        self.state.can_hold = true;
    }

    #[must_use]
    fn perform_soft_drop(&mut self) -> bool {
        let can_drop = self.can_move_by(Point::DOWN);
        if can_drop {
            self.state.block.position += Point::DOWN;
            self.state.drop_distance -= 1;
        } else {
            self.place_block();
        }
        !can_drop
    }
}

impl<
    const BLOCK_CUBE_C: usize,
    const BLOCK_C: usize,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_SCORED_ACTION_C: usize,
    const MAX_POINTS_C: usize,
> Game<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>
    for GameImpl<
        '_,
        '_,
        BOARD_X,
        BOARD_Y,
        BLOCK_C,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_SCORED_ACTION_C,
        MAX_POINTS_C,
    >
{
    type State =
        GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>;

    fn state(
        &self,
    ) -> &GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>
    {
        &self.state
    }

    fn move_x(&mut self, by: i32) {
        let shift_vec = Point::new(by, 0);
        if self.can_move_by(shift_vec) {
            self.state.block.position += shift_vec;
            self.refresh_drop_distance();
        }
    }

    fn rotate(&mut self, by: i32) {
        let next_rotation = self.next_rotation(by);
        if self.can_rotate(next_rotation) {
            self.set_rotation(next_rotation);
        }
    }

    fn hard_drop(&mut self, lock: bool) {
        let distance = self.state.drop_distance;
        self.state.block.position += Point::new(0, distance);
        let should_place = distance == 0 || lock;
        if should_place {
            self.place_block();
        } else {
            self.state.drop_distance = 0;
        }
        let scored_action = ScoredAction::HardDrop(distance as u8);
        self.set_points(avec![scored_action], should_place);
        self.state.timer.reset();
    }

    fn soft_drop(&mut self) {
        let placed = self.perform_soft_drop();
        self.set_points(avec![ScoredAction::SoftDrop], placed);
        self.state.timer.reset();
    }

    fn hold(&mut self) {
        if self.state.can_hold {
            let id = self.state.block.id;
            let held_block = self.set_hold_block(id);
            if let Some(id) = held_block {
                self.generate_block(id);
            } else {
                self.generate_random_block();
            }
            self.state.timer.reset();
        }
    }

    fn play(&mut self) {
        self.state.status = GameStatus::Active;
    }

    fn pause(&mut self) {
        self.state.status = GameStatus::Paused;
    }

    fn resume(&mut self) {
        self.state.status = GameStatus::Active;
    }

    fn process(&mut self, delta: Duration) {
        self.state.timer.update(delta);
        for _ in 0..self.state.timer.tick_count() {
            if self.state.status != GameStatus::Ended {
                let _ = self.perform_soft_drop();
            }
        }
    }
}

#[cfg(test)]
mod tests {

    use pretty_assertions::assert_eq;
    use test_case::test_case;
    use tetris_core::block::{BlockPoints, BlockShape};
    use tetris_core::board;
    use tetris_core::computers::score_computer::Points;
    use tetris_core::time::TickTimer;

    use super::*;
    use crate::game::GameConfig;
    use crate::mocks::{
        BlockBagMock,
        LevelComputerMock,
        ScoreComputerMock,
        TickDurationComputerMock,
    };
    use crate::{BlockQueueImpl, BoardImpl};

    const BOARD_X: usize = 6;
    const BOARD_Y: usize = 6;
    const BLOCK_CUBE_C: usize = 2;
    const MAX_POINTS_C: usize = 4;
    const MAX_SCORED_ACTION_C: usize = 4;
    const BLOCK_QUEUE_L: usize = 3;
    const BLOCK_C: usize = 7;
    const SHAPE: BlockShape<BLOCK_CUBE_C> =
        BlockShape::new([(0, 0), (1, 0)], Point::ZERO);
    const INITIAL_BLOCK_POSITION: Point = Point::new(2, 1);
    const INITIAL_LEVEL: u64 = 1;

    type TestGame<'a, 'b> = GameImpl<
        'a,
        'b,
        BOARD_X,
        BOARD_Y,
        BLOCK_C,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_SCORED_ACTION_C,
        MAX_POINTS_C,
    >;

    fn with_game(action: impl FnOnce(&mut TestGame)) {
        let mut block_bag = BlockBagMock::new(BLOCK_C);
        let mut level_computer = LevelComputerMock::new(INITIAL_LEVEL);
        let mut score_computer = ScoreComputerMock;

        let mut components = GameComponents {
            block_bag: &mut block_bag,
            block_queue: &BlockQueueImpl,
            board: &BoardImpl,
            level_computer: &mut level_computer,
            score_computer: &mut score_computer,
            tick_duration_computer: &TickDurationComputerMock,
        };

        let config = GameConfig {
            block_points: &BlockPoints::new(&[SHAPE; _]),
            initial_block_pos: INITIAL_BLOCK_POSITION,
        };
        let state = GameState::new(&mut components, &config, INITIAL_LEVEL);
        let mut game = GameImpl::new(config, state, components);
        action(&mut game);
    }

    #[test]
    fn test_new() {
        with_game(|game| {
            let expected = GameState {
                status: GameStatus::Initialized,
                hold_block: None,
                board_buf: [[None; _]; _],
                block: Block::new(BlockId(0), Point::new(2, 1), 0),
                drop_distance: 4,
                block_queue: [BlockId(1), BlockId(2), BlockId(3)],
                score: 0,
                level: 1,
                lines: 0,
                can_hold: true,
                timer: TickTimer::new(Duration::from_millis(1)),
                line_indices: ArrayVec::new(),
                points: ArrayVec::new(),
            };

            assert_eq!(game.state, expected);
        });
    }
    #[test_case(|_| {}, GameStatus::Initialized; "initial")]
    #[test_case(|game| game.play(), GameStatus::Active; "play")]
    #[test_case(|game| game.pause(), GameStatus::Paused; "pause")]
    #[test_case(|game| game.resume(), GameStatus::Active; "resume")]
    fn test_status_change(
        action: impl Fn(&mut TestGame),
        expected: GameStatus,
    ) {
        with_game(|game| {
            action(game);

            assert_eq!(game.state.status, expected);
        });
    }

    #[test_case(0, Point::new(2, 1); "zero")]
    #[test_case(-2, Point::new(0, 1); "left_valid")]
    #[test_case(-3, Point::new(2, 1); "left_invalid")]
    #[test_case(2, Point::new(4, 1); "right_valid")]
    #[test_case(3, Point::new(2, 1); "right_invalid")]
    fn test_move_by(by: i32, expected: Point) {
        with_game(|game| {
            game.move_x(by);

            assert_eq!(game.state.block.position, expected);
        });
    }

    #[test_case(Point::ZERO, 0, 0, 0; "zero")]
    #[test_case(Point::new(2, 1), 0, 1, 1; "right_1_valid")]
    #[test_case(Point::new(2, 1), 0, 2, 2; "right_2_valid")]
    #[test_case(Point::new(2, 1), 0, 3, 3; "right_3_valid")]
    #[test_case(Point::ZERO, 0, 4, 0; "right_4_valid")]
    #[test_case(Point::ZERO, 1, 1, 1; "right_1_invalid")]
    #[test_case(Point::ZERO, 0, 2, 0; "right_2_invalid")]
    #[test_case(Point::new(5, 0), 1, 3, 1; "right_3_invalid")]
    #[test_case(Point::new(2, 1), 0, -1, 3; "left_1_valid")]
    #[test_case(Point::new(2, 1), 0, -2, 2; "left_2_valid")]
    #[test_case(Point::new(2, 1), 0, -3, 1; "left_3_valid")]
    #[test_case(Point::ZERO, 0, -4, 0; "left_4_valid")]
    #[test_case(Point::ZERO, 0, -1, 0; "left_1_invalid")]
    #[test_case(Point::ZERO, 0, -2, 0; "left_2_invalid")]
    #[test_case(Point::new(0, 5), 0, -3, 0; "left_3_invalid")]
    fn test_rotate(position: Point, rotation: usize, by: i32, expected: usize) {
        with_game(|game| {
            game.state.block.position = position;
            game.state.block.rotation = rotation;
            game.rotate(by);

            assert_eq!(game.state.block.rotation, expected);
        });
    }

    #[test_case(
        &board![
            [. . . . . .]
            [. . . . . .]
            [. . . . . .]
            [. . . . . .]
            [. . . . . .]
            [. . . . . .]
        ],
        true,
        (
            BlockId(1),
            Point::new(2, 1),
            GameStatus::Initialized,
            1,
            1,
            0,
            &[Points::new("HardDrop", 1), Points::new("Lines", 0)],
        );
        "locked_empty"
    )]
    #[test_case(
        &board![
            [. . . . . .]
            [. . . . . .]
            [. . . . . .]
            [. . 1 1 . .]
            [. . . . . .]
            [. . . . . .]
        ],
        true,
        (
            BlockId(1),
            Point::new(2, 1),
            GameStatus::Initialized,
            1,
            1,
            0,
            &[Points::new("HardDrop", 1), Points::new("Lines", 0)],
        );
        "locked_center"
    )]
    #[test_case(
        &board![
            [. . . . . .]
            [. . . . . .]
            [. . 1 1 . .]
            [. . . . . .]
            [. . . . . .]
            [. . . . . .]
        ],
        true,
        (
            BlockId(1),
            Point::new(2, 0),
            GameStatus::Initialized,
            1,
            1,
            0,
            &[Points::new("HardDrop", 1), Points::new("Lines", 0)],
        );
        "locked_top"
    )]
    #[test_case(
        &board![
            [. . 1 . . .]
            [. . . . . .]
            [. . 1 1 . .]
            [. . . . . .]
            [. . . . . .]
            [. . . . . .]
        ],
        true,
        (
            BlockId(1),
            Point::new(2, 0),
            GameStatus::Ended,
            1,
            1,
            0,
            &[Points::new("HardDrop", 1), Points::new("Lines", 0)],
        );
        "locked_game_end"
    )]
    #[test_case(
        &board![
            [. . . . . .]
            [. . . . . .]
            [. . . . . .]
            [. . . . . .]
            [. . . . . .]
            [. . . . . .]
        ],
        false,
        (
            BlockId(0),
            Point::new(2, 5),
            GameStatus::Initialized,
            1,
            1,
            0,
            &[Points::new("HardDrop", 1)],
        );
        "empty"
    )]
    #[test_case(
        &board![
            [. . . . . .]
            [. . . . . .]
            [. . . . . .]
            [. . 1 1 . .]
            [. . . . . .]
            [. . . . . .]
        ],
        false,
        (
            BlockId(0),
            Point::new(2, 2),
            GameStatus::Initialized,
            1,
            1,
            0,
            &[Points::new("HardDrop", 1)],
        );
        "center"
    )]
    #[test_case(
        &board![
            [. . . . . .]
            [. . . . . .]
            [. . 1 1 . .]
            [. . . . . .]
            [. . . . . .]
            [. . . . . .]
        ],
        false,
        (
            BlockId(1),
            Point::new(2, 0),
            GameStatus::Initialized,
            1,
            1,
            0,
            &[Points::new("HardDrop", 1), Points::new("Lines", 0)],
        );
        "new_block"
    )]
    #[test_case(
        &board![
            [. . 1 . . .]
            [. . . . . .]
            [. . 1 1 . .]
            [. . . . . .]
            [. . . . . .]
            [. . . . . .]
        ],
        false,
        (
            BlockId(1),
            Point::new(2, 0),
            GameStatus::Ended,
            1,
            1,
            0,
            &[Points::new("HardDrop", 1), Points::new("Lines", 0)],
        );
        "game_end"
    )]
    fn test_hard_drop(
        board: &[[Option<BlockId>; BOARD_X]; BOARD_Y],
        lock: bool,
        expected: (BlockId, Point, GameStatus, u64, u64, u64, &[Points]),
    ) {
        with_game(|game| {
            game.state.board_buf = *board;
            game.refresh_drop_distance();
            game.hard_drop(lock);

            assert_eq!(game.state.block.id, expected.0);
            assert_eq!(game.state.block.position, expected.1);
            assert_eq!(game.state.status, expected.2);
            assert_eq!(game.state.level, expected.3);
            assert_eq!(game.state.score, expected.4);
            assert_eq!(game.state.lines, expected.5);
            assert_eq!(&game.state.points, expected.6);
        });
    }

    #[test_case(
        &board![
            [. . . . . .]
            [. . . . . .]
            [. . . . . .]
            [. . . . . .]
            [. . . . . .]
            [. . . . . .]
        ],
        (
            BlockId(0),
            Point::new(2, 2),
            GameStatus::Initialized,
            1,
            1,
            0,
            &[Points::new("SoftDrop", 1)],
        );
        "empty"
    )]
    #[test_case(
        &board![
            [. . . . . .]
            [. . . . . .]
            [. . 1 1 . .]
            [. . . . . .]
            [. . . . . .]
            [. . . . . .]
        ],
        (
            BlockId(1),
            Point::new(2, 0),
            GameStatus::Initialized,
            1,
            1,
            0,
            &[Points::new("SoftDrop", 1), Points::new("Lines", 0)],
        );
        "new_block"
    )]
    #[test_case(
        &board![
            [. . 1 . . .]
            [. . . . . .]
            [. . 1 1 . .]
            [. . . . . .]
            [. . . . . .]
            [. . . . . .]
        ],
        (
            BlockId(1),
            Point::new(2, 0),
            GameStatus::Ended,
            1,
            1,
            0,
            &[Points::new("SoftDrop", 1), Points::new("Lines", 0)],
        );
        "game_end"
    )]
    fn test_soft_drop(
        board: &[[Option<BlockId>; BOARD_X]; BOARD_Y],
        expected: (BlockId, Point, GameStatus, u64, u64, u64, &[Points]),
    ) {
        with_game(|game| {
            game.state.board_buf = *board;
            game.refresh_drop_distance();
            game.soft_drop();

            assert_eq!(game.state.block.id, expected.0);
            assert_eq!(game.state.block.position, expected.1);
            assert_eq!(game.state.status, expected.2);
            assert_eq!(game.state.level, expected.3);
            assert_eq!(game.state.score, expected.4);
            assert_eq!(game.state.lines, expected.5);
            assert_eq!(&game.state.points, expected.6);
        });
    }

    #[test]
    fn test_hold() {
        with_game(|game| {
            game.hold();
            assert_eq!(game.state.block.id, BlockId(1));
            assert_eq!(game.state.hold_block, Some(BlockId(0)));

            game.hold();
            assert_eq!(game.state.block.id, BlockId(1));
            assert_eq!(game.state.hold_block, Some(BlockId(0)));

            game.hard_drop(true);

            game.hold();
            assert_eq!(game.state.block.id, BlockId(0));
            assert_eq!(game.state.hold_block, Some(BlockId(2)));
        });
    }

    #[test_case(
        Duration::ZERO,
        (
            BlockId(0),
            Point::new(2, 1),
            GameStatus::Initialized,
        );
        "delta_0ms"
    )]
    #[test_case(
        Duration::from_millis(1),
        (
            BlockId(0),
            Point::new(2, 2),
            GameStatus::Initialized,
        );
        "delta_1ms"
    )]
    #[test_case(
        Duration::from_millis(16),
        (
            BlockId(6),
            Point::new(2, 0),
            GameStatus::Ended,
        );
        "delta_16ms"
    )]
    fn test_process(delta: Duration, expected: (BlockId, Point, GameStatus)) {
        with_game(|game| {
            game.process(delta);

            assert_eq!(game.state.block.id, expected.0);
            assert_eq!(game.state.block.position, expected.1);
            assert_eq!(game.state.status, expected.2);
        });
    }
}
