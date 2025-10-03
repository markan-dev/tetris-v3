mod board;
mod theme;

pub use board::*;
pub use theme::*;

#[derive(Debug, Clone)]
pub struct UiConfig<'a, const BLOCK_C: usize> {
    pub board: UiBoardConfig,
    pub theme: &'a Theme<BLOCK_C>,
}
