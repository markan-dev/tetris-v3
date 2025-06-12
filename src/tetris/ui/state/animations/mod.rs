use crate::ui::UiAnimation;
use crate::ui::options::UiOptions;

pub struct UiAnimations {
    pub lines: Option<UiAnimation>,
    pub points: Option<UiAnimation>,
}

impl UiAnimations {
    #[must_use]
    pub fn new(options: &UiOptions) -> Self {
        let UiOptions {
            lines_animation,
            points_animation,
        } = options;

        Self {
            lines: lines_animation
                .enabled
                .then_some(UiAnimation::new(lines_animation.frame_duration)),
            points: points_animation
                .enabled
                .then_some(UiAnimation::new(points_animation.frame_duration)),
        }
    }
}
