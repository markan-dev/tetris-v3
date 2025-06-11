use crate::ui::components::renderer::config::{
    SrTextConfig, SrValueFormatConfig,
};

pub struct SrLabeledValueConfig {
    pub label_text: &'static str,
    pub label: SrTextConfig,
    pub value_format: SrValueFormatConfig,
    pub value: SrTextConfig,
}
