pub enum ScoredAction {
    LineClear(usize),
    TSpin,
    MiniTSpin,
    SoftDrop,
    HardDrop(usize),
    PerfectClear,
}
