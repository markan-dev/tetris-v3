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
    ) -> i16 {
        match self {
            Self::Start => 0,
            Self::Center => {
                let available_space = container as i16 - content as i16;
                available_space.midpoint(ceil as i16)
            }
            Self::End => container as i16 - content as i16,
        }
    }
}
