use crate::ui::renderer::utils::WrappedArgs;

pub struct SpriteRendererLabeledValue {
    pub label_text: &'static str,
    pub label: WrappedArgs,
    pub value_length: usize,
    pub value: WrappedArgs,
}
