#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointsLabel {
    LineClear(usize),
    MiniTSpin(usize),
    TSpin(usize),
    SoftDrop,
    HardDrop(usize),
    PerfectClear(usize),
    BackToBack,
    Combo(usize),
}
