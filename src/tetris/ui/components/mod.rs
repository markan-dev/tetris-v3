use crate::ui::renderer::Sprite;

#[derive(Default)]
pub struct UiComponents {
    pub bg: Vec<Sprite>,
    pub hold_block: Sprite,
    pub level: Sprite,
    pub score: Sprite,
    pub board: Vec<Sprite>,
    pub falling_block: Sprite,
    pub ghost_block: Option<Sprite>,
    pub blocks_queue: Vec<Sprite>,
}
