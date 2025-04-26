mod blocks;
mod options;
mod stats;
mod status;

pub use blocks::*;
pub use options::*;
pub use stats::*;
pub use status::*;

pub struct GameState<const BLOCK_QUEUE_SIZE: usize, const BLOCK_SIZE: usize> {
    pub stats: GameStats,
    pub blocks: GameBlocks<BLOCK_QUEUE_SIZE, BLOCK_SIZE>,
    pub is_finished: bool,
}

impl<const BLOCK_QUEUE_SIZE: usize, const BLOCK_SIZE: usize>
    GameState<BLOCK_QUEUE_SIZE, BLOCK_SIZE>
{
    #[must_use]
    pub fn new(options: &GameOptions) -> Self {
        Self {
            stats: GameStats {
                level: options.initial_level,
                score: 0,
            },
            blocks: GameBlocks::new(),
            is_finished: false,
        }
    }
}
