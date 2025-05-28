mod background;
mod block;
mod board;
mod border;

pub use background::*;
pub use block::*;
pub use board::*;
pub use border::*;

pub struct UiConfig<const BORDERS: usize> {
    pub background: UiBackgroundConfig,
    pub block: UiBlockConfig,
    pub board: UiBoardConfig,
    pub border: UiBorderConfig<BORDERS>,
}
