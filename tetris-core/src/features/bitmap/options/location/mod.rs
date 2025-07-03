use crate::Vec2I;

pub enum Location {
    At(Vec2I),
    AlignAll(Alignment),
    Align {
        vertical: Alignment,
        horizontal: Alignment,
    },
    VAlign(Alignment, i16),
    HAlign(Alignment, i16),
}

pub enum Alignment {
    Start,
    Center,
    End,
}
