use crate::ui::{Theme, UiSizesConfig};

#[derive(Debug, Clone)]
pub struct UiConfig {
    pub sizes: UiSizesConfig,
    pub theme: Theme,
}
