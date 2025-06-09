use crate::core::Vec2U;
use crate::ui::renderer::Rectangle;
use crate::ui::renderer::utils::WrappedArgs;

pub struct SpriteRendererModal {
    pub text: WrappedArgs,
    pub display: Rectangle,
    pub padding: Vec2U,
    pub border_width: Vec2U,
}
