use crate::ui::components::renderer::Sprite;

pub struct UiSprites {
    pub bg: Vec<Sprite>,
    pub hold_block: Sprite,
    pub level: Sprite,
    pub score: Sprite,
    pub board: Vec<Sprite>,
    pub falling_block: Sprite,
    pub ghost_block: Option<Sprite>,
    pub blocks_queue: Vec<Sprite>,
    pub animation_frames: Vec<Sprite>,
    pub lines_animation_frames: Vec<Sprite>,
}

impl UiSprites {
    #[must_use]
    pub fn new() -> Self {
        Self {
            bg: Vec::new(),
            hold_block: Sprite::default(),
            level: Sprite::default(),
            score: Sprite::default(),
            board: Vec::new(),
            falling_block: Sprite::default(),
            ghost_block: None,
            blocks_queue: Vec::new(),
            animation_frames: Vec::new(),
            lines_animation_frames: Vec::new(),
        }
    }
}

impl Default for UiSprites {
    fn default() -> Self {
        Self::new()
    }
}
