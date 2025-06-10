mod messages;

use std::time::Duration;

pub use messages::*;

pub struct UiConfig {
    pub messages: UiMessagesConfig,
    pub lines_animation_delay: Duration,
}
