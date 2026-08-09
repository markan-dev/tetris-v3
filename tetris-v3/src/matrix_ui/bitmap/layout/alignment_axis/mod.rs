#[derive(Debug, Clone, Copy)]
pub enum AlignmentAxis {
    Start,
    Center,
    End,
    Fixed(i32),
}

impl AlignmentAxis {
    #[must_use]
    pub const fn offset(
        self,
        container_size: usize,
        content_size: usize,
        round_up: bool,
    ) -> i32 {
        match self {
            Self::Start => 0,
            Self::Center => {
                let space = container_size as i32 - content_size as i32;
                space.midpoint(round_up as i32)
            }
            Self::End => container_size as i32 - content_size as i32,
            Self::Fixed(value) => value,
        }
    }
}
