mod block;
mod controls;

pub use block::*;
pub use controls::*;

pub mod computer;

use tetris_backend::core::Vec2I;
use tetris_backend::game::GameConfig;

pub const GAME_CONFIG: GameConfig<BLOCK_CUBE_COUNT, BLOCK_COUNT> = GameConfig {
    block_points: BLOCK_POINTS,
    initial_block_position: Vec2I::new(4, 2),
};
