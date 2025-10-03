use enumset::EnumSetType;

#[derive(Debug, EnumSetType)]
pub enum GameEvent {
    StatusChanged,
    ScoreChanged,
    LevelChanged,
    LinesChanged,
    Held,
    GeneratedBlock,
    Rotated,
    Moved,
    SoftDropped,
    HardDropped,
}
