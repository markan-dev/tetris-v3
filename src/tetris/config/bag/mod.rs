use super::BlockName;

pub struct BagConfig<const N: usize> {
    pub block_names: [BlockName; N],
}
