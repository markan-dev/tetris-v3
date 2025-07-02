use crate::ui::ColorId;

pub enum BorderType {
    Left,
    Right,
    Top,
    Bottom,
    All,
}

pub struct BorderStyle {
    pub width: usize,
    pub color_id: ColorId,
    pub border_type: BorderType,
}
