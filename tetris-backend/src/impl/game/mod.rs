use core::mem;
use core::time::Duration;

use tetris_core::app::game::block::{Block, BlockId};
use tetris_core::app::game::state::{GameState, GameStatus};
use tetris_core::app::game::{Game, GameEvent, GameOptions, ScoredAction};
use tetris_core::arrayvec::ArrayVec;
use tetris_core::constants::ROTATION_C;
use tetris_core::enumset::EnumSet;
use tetris_core::math::Vec2I;
use tetris_core::utils::{self, Translate};

use crate::game::{GameComponents, GameConfig};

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
    config: &'a GameConfig<BLOCK_CUBE_C, BLOCK_C>,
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
    events: EnumSet<GameEvent>,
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
    pub fn new(
        config: &'a GameConfig<BLOCK_CUBE_C, BLOCK_C>,
        options: &GameOptions,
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
        let id = cp.blocks_bag.next();
        let position = config.initial_block_pos;
        let block = Block::new(id, position, 0);

        let block_queue = utils::from_fn(|| cp.blocks_bag.next());
        let level = options.initial_level;
        let tick_duration = (cp.tick_duration_coputer)(options.initial_level);
        let state = GameState::new(block, block_queue, level, tick_duration);

        Self {
            config,
            cp,
            state,
            events: EnumSet::new(),
        }
    }

    fn generate_block(&mut self, id: BlockId) {
        self.events.insert(GameEvent::GeneratedBlock);
        let mut position = self.config.initial_block_pos;
        let points = self.config.block_points.get(id, 0);
        let min_y = points.iter().map(|p| p.y).min().unwrap_or(0);
        let valid = loop {
            let points = points.translated(position);
            let valid = self.cp.board.points_valid(&self.state.board, &points);
            if !valid && (min_y + position.y > 0) {
                position.y -= 1;
            } else {
                break valid;
            }
        };
        if !valid {
            self.set_status(GameStatus::Ended);
        }
        self.state.block = Block::new(id, position, 0);
        self.state.hard_drop_distance = self.max_drop_distance();
    }

    #[allow(clippy::unused_self)]
    const fn is_t_spin(&self) -> bool {
        false
    }

    #[allow(clippy::unused_self)]
    const fn is_mini_t_spin(&self) -> bool {
        false
    }

    fn set_status(&mut self, status: GameStatus) {
        self.events.insert(GameEvent::StatusChanged);
        self.state.status = status;
    }

    fn set_rotation(&mut self, rotation: usize) {
        self.events.insert(GameEvent::Rotated);
        self.state.block.rotation = rotation;
        self.state.hard_drop_distance = self.max_drop_distance();
    }

    fn set_hold_block(&mut self, id: BlockId) -> Option<BlockId> {
        self.events.insert(GameEvent::Held);
        let held_id = self.state.hold_block;
        self.state.hold_block = Some(id);
        self.state.can_hold = false;
        held_id
    }

    fn set_level(&mut self, level: u64) {
        if level != self.state.level {
            self.events.insert(GameEvent::LevelChanged);
            self.state.level = level;
            let duration = (self.cp.tick_duration_coputer)(level);
            self.state.timer.duration = duration;
        }
    }

    fn set_lines(&mut self, lines: u64) {
        if lines != self.state.lines {
            self.events.insert(GameEvent::LinesChanged);
            self.state.lines = lines;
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
            self.events.insert(GameEvent::ScoreChanged);
            self.state.score += points.iter().map(|p| p.value).sum::<u64>();
            self.state.points = points;
        }
    }

    fn generate_random_block(&mut self) {
        let buf = &mut self.state.block_queue;
        let random_id = self.cp.block_queue.shift(buf, self.cp.blocks_bag);
        self.generate_block(random_id);
    }

    #[must_use]
    const fn next_rotation(&self, by: i16) -> usize {
        let rotation = self.state.block.rotation;
        ((rotation + ROTATION_C) as i16 + by) as usize % ROTATION_C
    }

    #[must_use]
    fn block_points(&self, block: &Block) -> [Vec2I; BLOCK_CUBE_C] {
        let points = self.config.block_points.get(block.id, block.rotation);
        points.translated(block.position)
    }

    #[must_use]
    fn can_move_by(&self, by: Vec2I) -> bool {
        let moved_block = Block {
            position: self.state.block.position + by,
            ..self.state.block
        };
        let points = self.block_points(&moved_block);
        self.cp.board.points_valid(&self.state.board, &points)
    }

    #[must_use]
    fn can_rotate(&self, new_rotation: usize) -> bool {
        let rotated_block = Block {
            rotation: new_rotation,
            ..self.state.block
        };
        let points = self.block_points(&rotated_block);
        self.cp.board.points_valid(&self.state.board, &points)
    }

    #[must_use]
    fn max_drop_distance(&self) -> i16 {
        let block = Block {
            position: self.state.block.position + Vec2I::DOWN,
            ..self.state.block
        };
        let mut points = self.block_points(&block);
        let mut distance = 0;
        while self.cp.board.points_valid(&self.state.board, &points) {
            distance += 1;
            points = points.translated(Vec2I::DOWN);
        }
        distance
    }

    fn scored_actions_for_lines(&self) -> ScoredActions<MAX_SCORED_ACTION_C> {
        [
            (self.is_t_spin(), ScoredAction::TSpin),
            (self.is_mini_t_spin(), ScoredAction::MiniTSpin),
            (self.state.board.is_empty(), ScoredAction::PerfectClear),
        ]
        .into_iter()
        .filter_map(|(predicate, action)| predicate.then_some(action))
        .collect()
    }

    fn place_block(&mut self) {
        let block = &self.state.block;
        let points = self.block_points(block);
        let buf = &mut self.state.board;
        self.state.line_indices = self.cp.board.insert(buf, points, block.id);
        let line_count = self.state.line_indices.len();
        self.set_lines(self.state.lines + line_count as u64);
        let level = self.cp.level_computer.compute(line_count);
        self.set_level(level);
        self.generate_random_block();
        self.state.can_hold = true;
    }

    #[must_use]
    fn perform_soft_drop(&mut self) -> bool {
        self.events.insert(GameEvent::SoftDropped);
        let can_drop = self.can_move_by(Vec2I::DOWN);
        if can_drop {
            self.state.block.position += Vec2I::DOWN;
            self.state.hard_drop_distance -= 1;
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
    fn state(
        &self,
    ) -> &GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>
    {
        &self.state
    }

    fn read_events(&mut self) -> EnumSet<GameEvent> {
        mem::take(&mut self.events)
    }

    fn move_x(&mut self, by: i16) {
        let shift_vec = Vec2I::new(by, 0);
        if self.can_move_by(shift_vec) {
            self.events.insert(GameEvent::Moved);
            self.state.block.position += shift_vec;
            self.state.hard_drop_distance = self.max_drop_distance();
        }
    }

    fn rotate(&mut self, by: i16) {
        let next_rotation = self.next_rotation(by);
        if self.can_rotate(next_rotation) {
            self.set_rotation(next_rotation);
        }
    }

    fn hard_drop(&mut self, lock: bool) {
        self.events.insert(GameEvent::HardDropped);
        let distance = self.state.hard_drop_distance;
        self.state.block.position += Vec2I::new(0, distance);
        let should_place = distance == 0 || lock;
        if should_place {
            self.place_block();
        } else {
            self.state.hard_drop_distance = 0;
        }
        let scored_action = ScoredAction::HardDrop(distance as u8);
        self.set_points(utils::vec([scored_action]), should_place);
        self.state.timer.reset();
    }

    fn soft_drop(&mut self) {
        let placed = self.perform_soft_drop();
        self.set_points(utils::vec([ScoredAction::SoftDrop]), placed);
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
        self.set_status(GameStatus::Active);
        self.events = EnumSet::all();
        self.state.hard_drop_distance = self.max_drop_distance();
    }

    fn pause(&mut self) {
        self.set_status(GameStatus::Paused);
    }

    fn resume(&mut self) {
        self.set_status(GameStatus::Active);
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
    use tetris_core::app::game::block::{
        BlockPoints,
        BlockQueueImpl,
        BlockShape,
    };
    use tetris_core::math::Vec2U;
    use tetris_core::points;
    use tetris_core::test::{
        BlocksBagMock,
        LevelComputerMock,
        ScoreComputerMock,
        tick_duration_computer_mock,
    };

    use super::*;
    use crate::game::GameConfig;
    use crate::r#impl::BoardImpl;

    const BLOCK_CUBE_C: usize = 2;
    const BLOCK_C: usize = 7;
    type TestGame<'a, 'b> =
        GameImpl<'a, 'b, 10, 21, BLOCK_C, BLOCK_CUBE_C, 3, 4, 0>;

    const POINTS: [Vec2I; BLOCK_CUBE_C] = points![(0, 0), (1, 0)];
    const SHAPE: BlockShape<BLOCK_CUBE_C> =
        BlockShape::new(POINTS, Vec2I::ZERO);

    const GAME_CONFIG: GameConfig<BLOCK_CUBE_C, BLOCK_C> = GameConfig {
        block_points: BlockPoints::new(&[SHAPE; _]),
        initial_block_pos: Vec2I::new(1, 1),
    };

    fn with_game(
        setup: impl FnOnce(&mut TestGame),
        action: impl FnOnce(&mut TestGame),
    ) {
        let options = GameOptions { initial_level: 1 };

        let mut bag = BlocksBagMock::new(BLOCK_C);
        let mut level_computer = LevelComputerMock;
        let mut score_computer = ScoreComputerMock;

        let components = GameComponents {
            blocks_bag: &mut bag,
            block_queue: &BlockQueueImpl,
            board: &BoardImpl,
            level_computer: &mut level_computer,
            score_computer: &mut score_computer,
            tick_duration_coputer: tick_duration_computer_mock,
        };

        let mut game = GameImpl::new(&GAME_CONFIG, &options, components);
        setup(&mut game);
        game.play();
        action(&mut game);
    }

    #[test]
    fn test_new() {
        let expected_id = BlockId(0);
        let expected_pos = Vec2I::new(1, 1);
        let expected_rotation = 0;
        with_game(
            |_| {},
            |game| {
                assert_eq!(game.state.block.id, expected_id);
                assert_eq!(game.state.block.position, expected_pos);
                assert_eq!(game.state.block.rotation, expected_rotation);
                assert_eq!(game.state.can_hold, true);
                assert_eq!(game.cp.board.is_empty(&game.state.board), true);
            },
        );
    }

    #[test_case(|_| {}, GameStatus::Initialized; "initial")]
    #[test_case(|game| game.play(), GameStatus::Active; "play")]
    #[test_case(|game| game.pause(), GameStatus::Paused; "pause")]
    #[test_case(|game| game.resume(), GameStatus::Active; "resume")]
    fn test_status(action: impl Fn(&mut TestGame), expected: GameStatus) {
        with_game(
            |game| {
                action(game);
                assert_eq!(game.state.status, expected);
            },
            |_| {},
        );
    }

    #[test_case(Vec2I::ZERO, 0, Vec2I::ZERO; "zero")]
    #[test_case(Vec2I::new(5, 0), -2, Vec2I::new(3, 0); "left_valid")]
    #[test_case(Vec2I::new(0, 0), -2, Vec2I::new(0, 0); "left_invalid")]
    #[test_case(Vec2I::new(5, 0), 2, Vec2I::new(7, 0); "right_valid")]
    #[test_case(Vec2I::new(8, 0), 2, Vec2I::new(8, 0); "right_invalid")]
    fn test_move_by(position: Vec2I, by: i16, expected_pos: Vec2I) {
        with_game(
            |game| {
                game.state.block.position = position;
            },
            |game| {
                game.move_x(by);
                assert_eq!(game.state.block.position, expected_pos);
            },
        );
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
        with_game(
            |game| {
                game.state.block.position = position;
                game.state.block.rotation = rotation;
            },
            |game| {
                game.rotate(by);
                assert_eq!(game.state.block.rotation, expected_rotation);
            },
        );
    }

    #[test_case(
        [],
        true,
        BlockId(1),
        Vec2I::new(1, 1),
        GameStatus::Active;
        "locked_empty"
    )]
    #[test_case(
        [Vec2I::new(1, 11)],
        true,
        BlockId(1),
        Vec2I::new(1, 1),
        GameStatus::Active;
        "locked_center"
    )]
    #[test_case(
        [Vec2I::new(1, 2)],
        true,
        BlockId(1),
        Vec2I::new(1, 0),
        GameStatus::Active;
        "locked_top"
    )]
    #[test_case(
        [Vec2I::new(1, 1), Vec2I::new(1, 0)],
        true,
        BlockId(1),
        Vec2I::new(1, 0),
        GameStatus::Ended;
        "locked_game_end"
    )]
    #[test_case(
        [],
        false,
        BlockId(0),
        Vec2I::new(1, 20),
        GameStatus::Active;
        "empty"
    )]
    #[test_case(
        [Vec2I::new(1, 11)],
        false,
        BlockId(0),
        Vec2I::new(1, 10),
        GameStatus::Active;
        "center"
    )]
    #[test_case(
        [Vec2I::new(1, 2)],
        false,
        BlockId(1),
        Vec2I::new(1, 0),
        GameStatus::Active;
        "new_block"
    )]
    #[test_case(
        [Vec2I::new(1, 0), Vec2I::new(1, 2)],
        false,
        BlockId(1),
        Vec2I::new(1, 0),
        GameStatus::Ended;
        "game_end"
    )]
    fn test_hard_drop<const N: usize>(
        points: [Vec2I; N],
        lock: bool,
        expected_id: BlockId,
        expected_pos: Vec2I,
        expected_status: GameStatus,
    ) {
        with_game(
            |game| {
                for point in points {
                    let Vec2U { x, y } = point.as_vec2u();
                    game.state.board[y][x] = Some(BlockId::default());
                }
            },
            |game| {
                game.hard_drop(lock);
                assert_eq!(game.state.block.id, expected_id);
                assert_eq!(game.state.block.position, expected_pos);
                assert_eq!(game.state.status, expected_status);
            },
        );
    }

    #[test_case(
        [],
        Vec2I::new(1, 2),
        GameStatus::Active;
        "empty"
    )]
    #[test_case(
        [Vec2I::new(1, 2)],
        Vec2I::new(1, 0),
        GameStatus::Active;
        "new_block"
    )]
    #[test_case(
        [Vec2I::new(1, 0), Vec2I::new(1, 2)],
        Vec2I::new(1, 0),
        GameStatus::Ended;
        "game_end"
    )]
    fn test_soft_drop<const N: usize>(
        points: [Vec2I; N],
        expected_pos: Vec2I,
        expected_status: GameStatus,
    ) {
        with_game(
            |game| {
                for point in points {
                    let Vec2U { x, y } = point.as_vec2u();
                    game.state.board[y][x] = Some(BlockId::default());
                }
            },
            |game| {
                game.soft_drop();
                assert_eq!(game.state.block.position, expected_pos);
                assert_eq!(game.state.status, expected_status);
            },
        );
    }

    #[test_case(true, BlockId(1), Some(BlockId(0)); "can_store")]
    #[test_case(false, BlockId(0), None; "store_blocked")]
    fn test_hold(
        can_hold: bool,
        expected_id: BlockId,
        expected_stored_id: Option<BlockId>,
    ) {
        with_game(
            |game| {
                game.state.can_hold = can_hold;
            },
            |game| {
                game.hold();
                assert_eq!(game.state.hold_block, expected_stored_id);
                assert_eq!(game.state.block.id, expected_id);
            },
        );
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
        Duration::from_millis(211),
        BlockId(0),
        Vec2I::new(1, 0),
        GameStatus::Ended;
        "delta_211ms"
    )]
    #[test_case(
        Duration::from_millis(500),
        BlockId(0),
        Vec2I::new(1, 0),
        GameStatus::Ended;
        "delta_500ms"
    )]
    fn test_process(
        delta: Duration,
        expected_id: BlockId,
        expected_pos: Vec2I,
        expected_status: GameStatus,
    ) {
        with_game(
            |_| {},
            |game| {
                game.process(delta);

                assert_eq!(game.state.block.id, expected_id);
                assert_eq!(game.state.block.position, expected_pos);
                assert_eq!(game.state.status, expected_status);
            },
        );
    }
}
