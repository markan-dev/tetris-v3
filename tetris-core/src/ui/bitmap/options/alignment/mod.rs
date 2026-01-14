#[derive(Debug, Clone, Copy)]
pub enum Alignment {
    Start,
    Center,
    End,
}

impl Alignment {
    #[must_use]
    pub const fn position(
        self,
        container: usize,
        content: usize,
        ceil: bool,
    ) -> i32 {
        match self {
            Self::Start => 0,
            Self::Center => {
                let available_space = container as i32 - content as i32;
                available_space.midpoint(ceil as i32)
            }
            Self::End => container as i32 - content as i32,
        }
    }
}
