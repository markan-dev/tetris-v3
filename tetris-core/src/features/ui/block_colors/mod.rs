use crate::game::block::BlockId;
use crate::ui::ColorId;

#[derive(Clone, Debug)]
pub struct BlockColors<const N: usize> {
    colors: [ColorId; N],
}

impl<const N: usize> BlockColors<N> {
    #[must_use]
    pub const fn new(colors: [ColorId; N]) -> Self {
        Self { colors }
    }

    #[must_use]
    pub const fn get(&self, id: BlockId) -> ColorId {
        self.colors[id.0]
    }
}
