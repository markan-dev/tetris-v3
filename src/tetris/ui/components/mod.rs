use crate::ui::Sprite;

pub struct UiComponents<const BLOCK_QUEUE_SIZE: usize> {
    pub bg: Vec<Sprite>,
    pub hold_block: Sprite,
    pub level: Vec<Sprite>,
    pub board: Vec<Sprite>,
    pub falling_block: Sprite,
    pub ghost_block: Option<Sprite>,
    pub blocks_queue: [Sprite; BLOCK_QUEUE_SIZE],
    pub score: Vec<Sprite>,
}

impl<const BLOCK_QUEUE_SIZE: usize> UiComponents<BLOCK_QUEUE_SIZE> {
    #[must_use]
    pub fn new() -> Self {
        Self {
            bg: Vec::new(),
            hold_block: Sprite::default(),
            level: Vec::new(),
            board: Vec::new(),
            falling_block: Sprite::default(),
            ghost_block: None,
            blocks_queue: [(); BLOCK_QUEUE_SIZE].map(|()| Sprite::default()),
            score: Vec::new(),
        }
    }
}

impl<const BLOCK_QUEUE_SIZE: usize> Default for UiComponents<BLOCK_QUEUE_SIZE> {
    fn default() -> Self {
        Self::new()
    }
}
