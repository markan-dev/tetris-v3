mod block;
mod state_messages;

pub use block::*;
pub use state_messages::*;

use crate::core::Vec2I;

pub struct GameConfig<const S: usize, const N: usize> {
    pub block_points: GameBlockPointsConfig<S, N>,
    pub messages: GameStateMessagesConfig,
    pub initial_block_position: Vec2I,
    pub board_offset: u32,
}
