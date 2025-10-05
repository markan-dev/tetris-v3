use crate::ui::ColorId;

#[derive(Debug, Clone, Copy)]
pub enum FillType {
    Cover(ColorId),
    Fill(ColorId),
}
