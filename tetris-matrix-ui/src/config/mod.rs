mod blocks;
mod centered_blocks;
mod modals;

pub use blocks::*;
pub use centered_blocks::*;
pub use modals::*;

pub struct MatrixUiConfig {
    pub blocks: MatrixUiBlocks,
    pub centered_blocks: MatrixUiCenteredBlocks,
    pub modals: MatrixUiModals,
}
