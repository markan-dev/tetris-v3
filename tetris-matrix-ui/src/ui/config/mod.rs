use crate::ui::{Theme, UiBoardConfig};

#[derive(Debug, Clone)]
pub struct UiConfig {
    pub ghost_block: bool,
    pub board: UiBoardConfig,
    pub theme: Theme,
}
