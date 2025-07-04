use thiserror::Error;

use crate::block::BlockId;

#[derive(Debug, Clone)]
pub struct HoldBlock {
    id: Option<BlockId>,
    can_store: bool,
}

#[derive(Error, Debug, PartialEq, Eq)]
pub enum HoldBlockError {
    #[error("Block cannot be held")]
    NotAllowed,
}

impl HoldBlock {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            id: None,
            can_store: true,
        }
    }

    #[must_use]
    pub const fn can_store(&self) -> bool {
        self.can_store
    }

    pub const fn store(
        &mut self,
        id: BlockId,
    ) -> Result<Option<BlockId>, HoldBlockError> {
        if !self.can_store {
            return Err(HoldBlockError::NotAllowed);
        }
        let previous_id = self.id;
        self.id = Some(id);
        self.can_store = false;
        Ok(previous_id)
    }

    pub const fn reset(&mut self) {
        self.can_store = true;
    }
}

impl Default for HoldBlock {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn test_usage() {
        let mut hold_block = HoldBlock::new();
        let id = BlockId(4);

        assert_eq!(hold_block.can_store(), true);

        assert_eq!(hold_block.store(id), Ok(None));
        assert_eq!(hold_block.can_store(), false);

        hold_block.reset();

        assert_eq!(hold_block.can_store(), true);
        assert_eq!(hold_block.store(BlockId(1)), Ok(Some(id)));
        assert_eq!(hold_block.can_store(), false);
        assert_eq!(hold_block.store(id), Err(HoldBlockError::NotAllowed));
    }
}
