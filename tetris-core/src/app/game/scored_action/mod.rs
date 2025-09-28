#[derive(Debug, Clone, Copy)]
pub enum ScoredAction {
    MiniTSpin,
    TSpin,
    SoftDrop,
    HardDrop(u8),
    PerfectClear,
}
