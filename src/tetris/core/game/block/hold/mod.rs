use thiserror::Error;

use super::name::BlockName;

pub struct HoldBlock {
    name: Option<BlockName>,
    can_store: bool,
}

#[derive(Error, Debug, PartialEq, Eq)]
pub enum HoldBlockError {
    #[error("Block cannot be holded")]
    NotAllowed,
}

impl HoldBlock {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            name: None,
            can_store: true,
        }
    }

    #[must_use]
    pub const fn can_store(&self) -> bool {
        self.can_store
    }

    pub const fn store(
        &mut self,
        name: BlockName,
    ) -> Result<Option<BlockName>, HoldBlockError> {
        if !self.can_store {
            return Err(HoldBlockError::NotAllowed);
        }
        let previous_name = self.name;
        self.name = Some(name);
        self.can_store = false;
        Ok(previous_name)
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
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_usage() {
        let mut hold_block = HoldBlock::new();
        let block_name = BlockName::T;

        assert_eq!(hold_block.can_store(), true);

        assert_eq!(hold_block.store(block_name), Ok(None));
        assert_eq!(hold_block.can_store(), false);

        hold_block.reset();

        assert_eq!(hold_block.can_store(), true);
        assert_eq!(hold_block.store(BlockName::O), Ok(Some(block_name)));
        assert_eq!(hold_block.can_store(), false);
        assert_eq!(
            hold_block.store(BlockName::Z),
            Err(HoldBlockError::NotAllowed)
        );
    }
}
