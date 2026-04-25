use iced_baseview::{Length, Rectangle, Size, Theme, Vector, color};
use iced_baseview::advanced::Widget;
use iced_baseview::border::{Radius, Border};
use iced_baseview::core::renderer::{Quad, Style};
use iced_baseview::core::widget::Tree;
use iced_baseview::core::layout::*;
use iced_baseview::core::mouse::*;

use crate::iced_gui::Message;

pub fn knob<F>(value: f32, label: &'static str, on_change: F) -> Knob<F>
where
    F: FnMut(f32) -> Message
{
    let min_angle = 0.127_f32.rem_euclid(1.0) * core::f32::consts::TAU + core::f32::consts::PI / 2.0;
    let max_angle = min_angle + 0.75 * core::f32::consts::TAU;
    Knob {
        radius: 40.0,
        min_angle,
        max_angle,
        value,
        min: 0.0,
        max: 10.0,
        on_change,
        label,
    }
}

pub struct Knob<F> {
    radius: f32,
    min_angle: f32,
    max_angle: f32,
    value: f32,
    min: f32,
    max: f32,
    on_change: F,
    label: &'static str,
}

impl<F, Renderer> Widget<Message, Theme, Renderer> for Knob<F>
where
    F: FnMut(f32) -> Message,
    Renderer: iced_baseview::core::text::Renderer,
{
    fn size(&self) -> Size<Length> {
        let r = Length::Fixed(self.radius);
        Size::new(r, r)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &Limits,
    ) -> Node {
        let limit = limits.width(self.radius).height(self.radius);
        let size = limit.resolve(Length::Shrink, Length::Shrink, Size::new(40.0, 40.0));
        Node::new(size)
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &Style,
        layout: Layout<'_>,
        _cursor: Cursor,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let border = Border {
            color: color!(0x504945),
            width: self.radius,
            radius: Radius::new(self.radius),
        };
        let quad = Quad {
            bounds,
            border: border,
            shadow: Default::default(),
            snap: false,
        };
        let background = color!(0x282828);
        renderer.fill_quad(quad, background);

        let center = bounds.center();

        for tick in 0..=10 {
            let t = tick as f32 / 10.0;
            let angle = self.min_angle + (self.max_angle - self.min_angle) * t;
            let (x, y) = angle.sin_cos();
            let pos = center + Vector::new(x, y);
            // let transformation = Transformation::translate(x, y);

            let text = iced_baseview::advanced::Text {
                content: tick.to_string(),
                bounds: Size::new(24.0, 12.0),
                size: iced_baseview::Pixels(12.0),
                line_height: Default::default(),
                font: renderer.default_font(),
                align_x: iced_baseview::core::text::Alignment::Center,
                align_y: iced_baseview::alignment::Vertical::Center,
                shaping: iced_baseview::core::text::Shaping::Basic,
                wrapping: iced_baseview::core::text::Wrapping::None,
            };
            let clip_bounds = bounds;
            // renderer.with_transformation(, f);
            renderer.fill_text(text, pos, color!(0xebdbb2), clip_bounds);
        }
    }
}
