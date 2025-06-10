use crate::ui::renderer::config::SrTextConfig;

pub struct SrLabeledValueConfig {
    pub label_text: &'static str,
    pub label: SrTextConfig,
    pub value_length: usize,
    pub value: SrTextConfig,
}
