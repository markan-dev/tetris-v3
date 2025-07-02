use crate::Vec2I;

pub enum InsertPosition {
    Position(Vec2I),
    Align { vertical: Align, horizontal: Align },
}

pub enum Align {
    Start,
    Center,
    End,
}
