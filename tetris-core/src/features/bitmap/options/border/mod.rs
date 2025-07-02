use crate::ui::ColorId;

pub struct BorderStyle {
    pub width: usize,
    pub color_id: ColorId,
    pub border_type: BorderType,
}

pub enum BorderType {
    Left,
    Right,
    Top,
    Bottom,
    Horizontal,
    Vertical,
    All,
}
