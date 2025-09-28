use enumset::EnumSetType;

#[derive(Debug, EnumSetType)]
pub enum GameStateEvent {
    StatusChanged,
    ScoreChanged,
    LevelChanged,
    LinesChanged,
    HoldBlockChanged,
    BlockGenerated,
    Rotated,
    Moved,
    SoftDropped,
    HardDropped,
}
