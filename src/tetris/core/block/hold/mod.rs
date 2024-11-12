use rand::Error;

use super::BlockName;

pub struct HoldBlock {
    name: Option<BlockName>,
    can_store: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum HoldBlockError {
    NotAllowed,
}

impl HoldBlock {
    pub fn new() -> Self {
        Self {
            name: None,
            can_store: true,
        }
    }

    pub fn get(&self) -> Option<BlockName> {
        self.name
    }

    pub fn can_store(&self) -> bool {
        self.can_store
    }

    pub fn store(&mut self, name: BlockName) -> Result<(), HoldBlockError> {
        if !self.can_store {
            return Err(HoldBlockError::NotAllowed);
        }
        self.name = Some(name);
        self.can_store = false;
        Ok(())
    }

    pub fn reset(&mut self) {
        self.can_store = true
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

        assert_eq!(hold_block.get(), hold_block.name);
        assert_eq!(hold_block.can_store(), true);

        hold_block.store(block_name);

        assert_eq!(hold_block.get(), Some(block_name));
        assert_eq!(hold_block.can_store(), false);

        assert_eq!(
            hold_block.store(BlockName::Z),
            Err(HoldBlockError::NotAllowed)
        );
        hold_block.reset();

        assert_eq!(hold_block.can_store(), true)
    }
}
