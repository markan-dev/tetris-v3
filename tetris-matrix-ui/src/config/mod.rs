mod blocks;
mod centered_blocks;
mod modals;

pub use blocks::*;
pub use centered_blocks::*;
pub use modals::*;

pub struct UiConfig {
    pub blocks: UiBlocks,
    pub centered_blocks: UiCenteredBlocks,
    pub modals: UiModals,
}
