mod blocks;
mod name;
mod options;
mod stats;

pub use blocks::*;
pub use name::*;
pub use options::*;
pub use stats::*;

pub struct GameState<const BLOCK_QUEUE_SIZE: usize, const BLOCK_SIZE: usize> {
    pub name: GameStateName,
    pub stats: GameStats,
    pub blocks: GameBlocks<BLOCK_QUEUE_SIZE, BLOCK_SIZE>,
}

impl<const BLOCK_QUEUE_SIZE: usize, const BLOCK_SIZE: usize>
    GameState<BLOCK_QUEUE_SIZE, BLOCK_SIZE>
{
    #[must_use]
    pub fn new(options: &GameOptions) -> Self {
        Self {
            name: GameStateName::Initialized,
            stats: GameStats {
                level: options.initial_level,
                score: 0,
            },
            blocks: GameBlocks::new(),
        }
    }
}
