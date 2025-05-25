pub enum ScoredAction {
    LineClear,
    MiniTSpin,
    TSpin,
    SoftDrop,
    HardDrop(u32),
    PerfectClear,
}
