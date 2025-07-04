#[derive(Debug, Clone, Copy)]
pub enum ScoredAction {
    LineClear,
    MiniTSpin,
    TSpin,
    SoftDrop,
    HardDrop(u8),
    PerfectClear,
}
