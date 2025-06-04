use crate::ui::Sprite;

pub struct UiComponents<
    const BLOCK_QUEUE_SIZE: usize,
    const SCORE_TEXT_LENGTH: usize,
    const LEVEL_TEXT_LENGTH: usize,
> {
    pub bg: Vec<Sprite>,
    pub hold_block: Sprite,
    pub level: [Sprite; LEVEL_TEXT_LENGTH],
    pub board: Vec<Sprite>,
    pub falling_block: Sprite,
    pub ghost_block: Option<Sprite>,
    pub blocks_queue: [Sprite; BLOCK_QUEUE_SIZE],
    pub score: [Sprite; SCORE_TEXT_LENGTH],
}

impl<
    const BLOCK_QUEUE_SIZE: usize,
    const SCORE_TEXT_LENGTH: usize,
    const LEVEL_TEXT_LENGTH: usize,
> UiComponents<BLOCK_QUEUE_SIZE, SCORE_TEXT_LENGTH, LEVEL_TEXT_LENGTH>
{
    #[must_use]
    pub fn new() -> Self {
        Self {
            bg: Vec::new(),
            hold_block: Sprite::default(),
            level: [(); LEVEL_TEXT_LENGTH].map(|()| Sprite::default()),
            board: Vec::new(),
            falling_block: Sprite::default(),
            ghost_block: None,
            blocks_queue: [(); BLOCK_QUEUE_SIZE].map(|()| Sprite::default()),
            score: [(); SCORE_TEXT_LENGTH].map(|()| Sprite::default()),
        }
    }
}

impl<
    const BLOCK_QUEUE_SIZE: usize,
    const SCORE_TEXT_LENGTH: usize,
    const LEVEL_TEXT_LENGTH: usize,
> Default
    for UiComponents<BLOCK_QUEUE_SIZE, SCORE_TEXT_LENGTH, LEVEL_TEXT_LENGTH>
{
    fn default() -> Self {
        Self::new()
    }
}
