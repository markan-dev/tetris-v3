mod state_messages;

pub use state_messages::*;

use crate::Vec2I;
use crate::block::BlockPointsConfig;
use crate::constants::{BLOCK_SIZE, BLOCKS_COUNT};

pub struct GameConfig {
    pub block_points: BlockPointsConfig<BLOCK_SIZE, BLOCKS_COUNT>,
    pub messages: GameStateMessagesConfig,
    pub initial_block_position: Vec2I,
    pub board_offset: u8,
}
