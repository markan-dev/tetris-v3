mod block;
mod state_messages;

pub use block::*;
pub use state_messages::*;

use crate::core::Vec2I;
use crate::core::constants::{
    BLOCK_SIZE,
    BLOCKS_COUNT,
};

pub struct GameConfig {
    pub block_points: GameBlockPointsConfig<BLOCK_SIZE, BLOCKS_COUNT>,
    pub messages: GameStateMessagesConfig,
    pub initial_block_position: Vec2I,
    pub board_offset: u8,
}
