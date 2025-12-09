mod components;
mod config;

use core::mem;
use core::time::Duration;

pub use components::*;
pub use config::*;
use tetris_core::arrayvec::ArrayVec;
use tetris_core::constants::ROTATION_C;
use tetris_core::enumset::EnumSet;
use tetris_core::game::block::{Block, BlockId};
use tetris_core::game::state::{GameState, GameStatus};
use tetris_core::game::{Game, GameEvent, GameOptions, ScoredAction};
use tetris_core::math::Vec2I;
use tetris_core::utils::{self, Translate};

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
        let id = cp.block_bag.next();
        let position = config.initial_block_pos;
        let block = Block::new(id, position, 0);

        let block_queue = utils::from_fn(|| cp.block_bag.next());
        let level = options.initial_level;
        let tick_duration = cp.tick_duration_computer.compute(level);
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
            let duration = self.cp.tick_duration_computer.compute(level);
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
        let random_id = self.cp.block_queue.shift(buf, self.cp.block_bag);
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
        let block = &self.state.block;
        let mut points = self.block_points(block).translated(Vec2I::DOWN);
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
        let lines = self.state.lines + line_count as u64;
        self.set_lines(lines);
        let level = self.cp.level_computer.compute(lines);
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
    use tetris_core::game::block::{BlockPoints, BlockShape};
    use tetris_core::game::score_computer::Points;
    use tetris_core::test::{
        BlockBagMock,
        LevelComputerMock,
        ScoreComputerMock,
        TickDurationComputerMock,
    };
    use tetris_core::time::TickTimer;
    use tetris_core::{board, points};

    use super::*;
    use crate::game::GameConfig;
    use crate::{BlockQueueImpl, BoardImpl};

    const BOARD_X: usize = 6;
    const BOARD_Y: usize = 6;
    const BLOCK_CUBE_C: usize = 2;
    const MAX_POINTS_C: usize = 4;
    const MAX_SCORED_ACTION_C: usize = 4;
    const BLOCK_QUEUE_L: usize = 3;
    const BLOCK_C: usize = 7;
    const POINTS: [Vec2I; BLOCK_CUBE_C] = points![(0, 0), (1, 0)];
    const SHAPE: BlockShape<BLOCK_CUBE_C> =
        BlockShape::new(POINTS, Vec2I::ZERO);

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

    const GAME_CONFIG: GameConfig<BLOCK_CUBE_C, BLOCK_C> = GameConfig {
        block_points: BlockPoints::new(&[SHAPE; _]),
        initial_block_pos: Vec2I::new(2, 1),
    };

    fn with_game(
        setup: impl FnOnce(&mut TestGame),
        action: impl FnOnce(&mut TestGame),
    ) {
        let initial_level = 1;
        let options = GameOptions { initial_level };

        let mut block_bag = BlockBagMock::new(BLOCK_C);
        let mut level_computer = LevelComputerMock::new(initial_level);
        let mut score_computer = ScoreComputerMock;

        let components = GameComponents {
            block_bag: &mut block_bag,
            block_queue: &BlockQueueImpl,
            board: &BoardImpl,
            level_computer: &mut level_computer,
            score_computer: &mut score_computer,
            tick_duration_computer: &TickDurationComputerMock,
        };

        let mut game = GameImpl::new(&GAME_CONFIG, &options, components);
        setup(&mut game);
        game.play();
        action(&mut game);
    }

    #[test]
    fn test_new() {
        with_game(
            |_| {},
            |game| {
                let expected = GameState {
                    status: GameStatus::Active,
                    hold_block: None,
                    board: [[None; _]; _],
                    block: Block::new(BlockId(0), Vec2I::new(2, 1), 0),
                    hard_drop_distance: 4,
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
                assert_eq!(game.read_events(), EnumSet::all());
            },
        );
    }

    #[test_case(
        |_| {},
        (
            GameStatus::Initialized,
            EnumSet::new()
        );
        "initial"
    )]
    #[test_case(
        |game| game.play(),
        (
            GameStatus::Active,
            EnumSet::all()
        );
        "play"
    )]
    #[test_case(
        |game| game.pause(),
        (
            GameStatus::Paused,
            EnumSet::only(GameEvent::StatusChanged)
        );
        "pause"
    )]
    #[test_case(
        |game| game.resume(),
        (
            GameStatus::Active,
            EnumSet::only(GameEvent::StatusChanged)
        );
        "resume"
    )]
    fn test_status_change(
        action: impl Fn(&mut TestGame),
        expected: (GameStatus, EnumSet<GameEvent>),
    ) {
        with_game(
            |game| {
                action(game);
                assert_eq!(game.state.status, expected.0);
                assert_eq!(game.read_events(), expected.1);
            },
            |_| {},
        );
    }

    #[test_case(
        0,
        (Vec2I::new(2, 1), EnumSet::only(GameEvent::Moved));
        "zero"
    )]
    #[test_case(
        -2,
        (Vec2I::new(0, 1), EnumSet::only(GameEvent::Moved));
        "left_valid"
    )]
    #[test_case(
        -3,
        (Vec2I::new(2, 1), EnumSet::new());
        "left_invalid"
    )]
    #[test_case(
        2,
        (Vec2I::new(4, 1), EnumSet::only(GameEvent::Moved));
        "right_valid"
    )]
    #[test_case(
        3,
        (Vec2I::new(2, 1), EnumSet::new());
        "right_invalid"
    )]
    fn test_move_by(by: i16, expected: (Vec2I, EnumSet<GameEvent>)) {
        with_game(
            |_| {},
            |game| {
                let _ = game.read_events();

                game.move_x(by);
                assert_eq!(game.state.block.position, expected.0);
                assert_eq!(game.read_events(), expected.1);
            },
        );
    }

    #[test_case(
        Vec2I::ZERO,
        0,
        0,
        (0, EnumSet::only(GameEvent::Rotated));
        "zero"
    )]
    #[test_case(
        Vec2I::new(2, 1),
        0,
        1,
        (1, EnumSet::only(GameEvent::Rotated));
        "right_1_valid"
    )]
    #[test_case(
        Vec2I::new(2, 1),
        0,
        2,
        (2, EnumSet::only(GameEvent::Rotated));
        "right_2_valid"
    )]
    #[test_case(
        Vec2I::new(2, 1),
        0,
        3,
        (3, EnumSet::only(GameEvent::Rotated));
        "right_3_valid"
    )]
    #[test_case(
        Vec2I::ZERO,
        0,
        4,
        (0, EnumSet::only(GameEvent::Rotated));
        "right_4_valid"
    )]
    #[test_case(
        Vec2I::ZERO,
        1,
        1,
        (1, EnumSet::new());
        "right_1_invalid"
    )]
    #[test_case(
        Vec2I::ZERO,
        0,
        2,
        (0, EnumSet::new());
        "right_2_invalid"
    )]
    #[test_case(
        Vec2I::new(5, 0),
        1,
        3,
        (1, EnumSet::new());
        "right_3_invalid"
    )]
    #[test_case(
        Vec2I::new(2, 1),
        0,
        -1,
        (3, EnumSet::only(GameEvent::Rotated));
        "left_1_valid"
    )]
    #[test_case(
        Vec2I::new(2, 1),
        0,
        -2,
        (2, EnumSet::only(GameEvent::Rotated));
        "left_2_valid"
    )]
    #[test_case(
        Vec2I::new(2, 1),
        0,
        -3,
        (1, EnumSet::only(GameEvent::Rotated));
        "left_3_valid"
    )]
    #[test_case(
        Vec2I::ZERO,
        0,
        -4,
        (0, EnumSet::only(GameEvent::Rotated));
        "left_4_valid"
    )]
    #[test_case(
        Vec2I::ZERO,
        0,
        -1,
        (0, EnumSet::new());
        "left_1_invalid"
    )]
    #[test_case(
        Vec2I::ZERO,
        0,
        -2, (0, EnumSet::new());
        "left_2_invalid"
    )]
    #[test_case(
        Vec2I::new(0, 5),
        0,
        -3,
        (0, EnumSet::new());
        "left_3_invalid"
    )]
    fn test_rotate(
        position: Vec2I,
        rotation: usize,
        by: i16,
        expected: (usize, EnumSet<GameEvent>),
    ) {
        with_game(
            |game| {
                game.state.block.position = position;
                game.state.block.rotation = rotation;
            },
            |game| {
                let _ = game.read_events();

                game.rotate(by);
                assert_eq!(game.state.block.rotation, expected.0);
                assert_eq!(game.read_events(), expected.1);
            },
        );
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
            Vec2I::new(2, 1),
            GameStatus::Active,
            1,
            1,
            0,
            &[Points::new("HardDrop", 1), Points::new("Lines", 0)],
            GameEvent::HardDropped
                | GameEvent::ScoreChanged
                | GameEvent::GeneratedBlock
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
            Vec2I::new(2, 1),
            GameStatus::Active,
            1,
            1,
            0,
            &[Points::new("HardDrop", 1), Points::new("Lines", 0)],
            GameEvent::HardDropped
                | GameEvent::ScoreChanged
                | GameEvent::GeneratedBlock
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
            Vec2I::new(2, 0),
            GameStatus::Active,
            1,
            1,
            0,
            &[Points::new("HardDrop", 1), Points::new("Lines", 0)],
            GameEvent::HardDropped
                | GameEvent::ScoreChanged
                | GameEvent::GeneratedBlock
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
            Vec2I::new(2, 0),
            GameStatus::Ended,
            1,
            1,
            0,
            &[Points::new("HardDrop", 1), Points::new("Lines", 0)],
            GameEvent::HardDropped
                | GameEvent::GeneratedBlock
                | GameEvent::ScoreChanged
                | GameEvent::StatusChanged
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
            Vec2I::new(2, 5),
            GameStatus::Active,
            1,
            1,
            0,
            &[Points::new("HardDrop", 1)],
            GameEvent::HardDropped | GameEvent::ScoreChanged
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
            Vec2I::new(2, 2),
            GameStatus::Active,
            1,
            1,
            0,
            &[Points::new("HardDrop", 1)],
            GameEvent::HardDropped | GameEvent::ScoreChanged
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
            Vec2I::new(2, 0),
            GameStatus::Active,
            1,
            1,
            0,
            &[Points::new("HardDrop", 1), Points::new("Lines", 0)],
            GameEvent::HardDropped
                | GameEvent::ScoreChanged
                | GameEvent::GeneratedBlock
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
            Vec2I::new(2, 0),
            GameStatus::Ended,
            1,
            1,
            0,
            &[Points::new("HardDrop", 1), Points::new("Lines", 0)],
            GameEvent::HardDropped
                | GameEvent::GeneratedBlock
                | GameEvent::ScoreChanged
                | GameEvent::StatusChanged
        );
        "game_end"
    )]
    fn test_hard_drop(
        board: &[[Option<BlockId>; BOARD_X]; BOARD_Y],
        lock: bool,
        expected: (
            BlockId,
            Vec2I,
            GameStatus,
            u64,
            u64,
            u64,
            &[Points],
            EnumSet<GameEvent>,
        ),
    ) {
        with_game(
            |game| game.state.board = *board,
            |game| {
                let _ = game.read_events();

                game.hard_drop(lock);
                assert_eq!(game.state.block.id, expected.0);
                assert_eq!(game.state.block.position, expected.1);
                assert_eq!(game.state.status, expected.2);
                assert_eq!(game.state.level, expected.3);
                assert_eq!(game.state.score, expected.4);
                assert_eq!(game.state.lines, expected.5);
                assert_eq!(&game.state.points, expected.6);
                assert_eq!(game.read_events(), expected.7);
            },
        );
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
            Vec2I::new(2, 2),
            GameStatus::Active,
            1,
            1,
            0,
            &[Points::new("SoftDrop", 1)],
            GameEvent::SoftDropped | GameEvent::ScoreChanged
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
            Vec2I::new(2, 0),
            GameStatus::Active,
            1,
            1,
            0,
            &[Points::new("SoftDrop", 1), Points::new("Lines", 0)],
            GameEvent::SoftDropped
                | GameEvent::ScoreChanged
                | GameEvent::GeneratedBlock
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
            Vec2I::new(2, 0),
            GameStatus::Ended,
            1,
            1,
            0,
            &[Points::new("SoftDrop", 1), Points::new("Lines", 0)],
            GameEvent::SoftDropped
                | GameEvent::ScoreChanged
                | GameEvent::GeneratedBlock
                | GameEvent::StatusChanged
        );
        "game_end"
    )]
    fn test_soft_drop(
        board: &[[Option<BlockId>; BOARD_X]; BOARD_Y],
        expected: (
            BlockId,
            Vec2I,
            GameStatus,
            u64,
            u64,
            u64,
            &[Points],
            EnumSet<GameEvent>,
        ),
    ) {
        with_game(
            |game| game.state.board = *board,
            |game| {
                let _ = game.read_events();

                game.soft_drop();
                assert_eq!(game.state.block.id, expected.0);
                assert_eq!(game.state.block.position, expected.1);
                assert_eq!(game.state.status, expected.2);
                assert_eq!(game.state.level, expected.3);
                assert_eq!(game.state.score, expected.4);
                assert_eq!(game.state.lines, expected.5);
                assert_eq!(&game.state.points, expected.6);
                assert_eq!(game.read_events(), expected.7);
            },
        );
    }

    #[test]
    fn test_hold() {
        with_game(
            |_| {},
            |game| {
                let _ = game.read_events();
                let hold_events = GameEvent::Held | GameEvent::GeneratedBlock;

                game.hold();
                assert_eq!(game.state.block.id, BlockId(1));
                assert_eq!(game.state.hold_block, Some(BlockId(0)));
                assert_eq!(game.read_events(), hold_events);

                game.hold();
                assert_eq!(game.state.block.id, BlockId(1));
                assert_eq!(game.state.hold_block, Some(BlockId(0)));
                assert_eq!(game.read_events(), EnumSet::new());

                game.hard_drop(true);
                let _ = game.read_events();

                game.hold();
                assert_eq!(game.state.block.id, BlockId(0));
                assert_eq!(game.state.hold_block, Some(BlockId(2)));
                assert_eq!(game.read_events(), hold_events);
            },
        );
    }

    #[test_case(
        Duration::ZERO,
        (
            BlockId(0),
            Vec2I::new(2, 1),
            GameStatus::Active,
            EnumSet::new()
        );
        "delta_0ms"
    )]
    #[test_case(
        Duration::from_millis(1),
        (
            BlockId(0),
            Vec2I::new(2, 2),
            GameStatus::Active,
            EnumSet::only(GameEvent::SoftDropped)
        );
        "delta_1ms"
    )]
    #[test_case(
        Duration::from_millis(16),
        (
            BlockId(6),
            Vec2I::new(2, 0),
            GameStatus::Ended,
            GameEvent::SoftDropped
                | GameEvent::GeneratedBlock
                | GameEvent::StatusChanged
        );
        "delta_16ms"
    )]
    fn test_process(
        delta: Duration,
        expected: (BlockId, Vec2I, GameStatus, EnumSet<GameEvent>),
    ) {
        with_game(
            |_| {},
            |game| {
                let _ = game.read_events();
                game.process(delta);

                assert_eq!(game.state.block.id, expected.0);
                assert_eq!(game.state.block.position, expected.1);
                assert_eq!(game.state.status, expected.2);
                assert_eq!(game.read_events(), expected.3);
            },
        );
    }
}
