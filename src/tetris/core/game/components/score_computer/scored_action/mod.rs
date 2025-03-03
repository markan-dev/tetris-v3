pub enum ScoredAction {
    LineClear,
    MiniTSpin,
    TSpin,
    SoftDrop,
    HardDrop(usize),
    PerfectClear,
}
