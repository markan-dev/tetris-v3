use tetris_core::app::ui::ColorId;

#[derive(Debug, Clone)]
pub struct Theme<const COLOR_C: usize> {
    pub block: [ColorId; COLOR_C],
    pub background: ColorId,
    pub foreground: ColorId,
    pub highlight: ColorId,
}
