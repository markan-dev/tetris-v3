use crate::core::utils::Translate;
use crate::core::{Vec2I, Vec2U};
use crate::ui::components::renderer::Shape;

pub trait ConcatShape {
    fn concat_shape(self) -> Shape;
}

impl<T> ConcatShape for T
where
    T: Iterator<Item = Shape>,
{
    fn concat_shape(self) -> Shape {
        concat(self, 0, |_, _, _| (Vec2I::ZERO, Vec2U::ZERO))
    }
}

pub trait HConcatShape {
    fn h_concat_shape(self, gap: u32) -> Shape;
}

impl<T> HConcatShape for T
where
    T: Iterator<Item = Shape>,
{
    fn h_concat_shape(self, gap: u32) -> Shape {
        concat(self, gap, h_offset_and_size)
    }
}

pub trait VConcatShape {
    fn v_concat_shape(self, gap: u32) -> Shape;
}

impl<T> VConcatShape for T
where
    T: Iterator<Item = Shape>,
{
    fn v_concat_shape(self, gap: u32) -> Shape {
        concat(self, gap, v_offset_and_size)
    }
}

fn concat(
    mut iter: impl Iterator<Item = Shape>,
    gap: u32,
    offset_and_size: fn(u32, &Shape, &Shape) -> (Vec2I, Vec2U),
) -> Shape {
    let first = iter.next().unwrap_or_default();
    iter.fold(first, |acc, s| {
        let (offset, size) = offset_and_size(gap, &acc, &s);
        let pixels = [acc.pixels, s.pixels.translated(offset)].concat();
        Shape::new(size, pixels)
    })
}

#[allow(clippy::cast_possible_wrap)]
fn v_offset_and_size(gap: u32, acc: &Shape, s: &Shape) -> (Vec2I, Vec2U) {
    (
        Vec2I::new(0, (acc.size.y + gap) as i32),
        Vec2U::new(s.size.x.max(acc.size.x), acc.size.y + gap + s.size.y),
    )
}

#[allow(clippy::cast_possible_wrap)]
fn h_offset_and_size(gap: u32, acc: &Shape, s: &Shape) -> (Vec2I, Vec2U) {
    (
        Vec2I::new((acc.size.x + gap) as i32, 0),
        Vec2U::new(acc.size.x + gap + s.size.x, s.size.y.max(acc.size.y)),
    )
}
