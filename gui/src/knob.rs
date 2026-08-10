use core::f32::consts::FRAC_PI_2;

use egui::*;
use egui::epaint::TextShape;

use crate::colors::*;

pub fn knob<'a>(value: &'a mut f32, label: &'a str, color: Color32) -> Knob<'a> {
    Knob::new(value, 0.0, 1.0, color)
        .with_label(label)
        .with_angle(120.0, 420.0)
}

pub struct KnobConfig<'a> {
    pub(crate) size: f32,
    pub(crate) font_size: f32,
    pub(crate) stroke_width: f32,
    pub(crate) label: Option<&'a str>,
    pub(crate) step: f32,
    pub(crate) min_angle: f32,
    pub(crate) max_angle: f32,
    pub(crate) value_min_angle: f32,
    pub(crate) value_max_angle: f32,
    pub(crate) last_value_min_angle: f32,
    pub(crate) last_value_max_angle: f32,
    pub(crate) reset_value: Option<f32>,
    pub(crate) color: Color32,
}

impl<'a> KnobConfig<'a> {
    pub fn new(color: Color32) -> Self {
        let start = 120f32;
        let end = 420f32;
        Self {
            size: 40.0,
            font_size: 12.0,
            stroke_width: 2.0,
            label: None,
            step: 0.001,
            min_angle: start.to_radians(),
            max_angle: end.to_radians(),
            value_min_angle: (start - 6.0).to_radians(),
            value_max_angle: (end - 6.0).to_radians(),
            last_value_min_angle: (start - 12.0).to_radians(),
            last_value_max_angle: (end - 12.0).to_radians(),
            reset_value: None,
            color
        }
    }
}

pub struct Knob<'a> {
    pub(crate) value: &'a mut f32,
    pub(crate) min: f32,
    pub(crate) max: f32,
    pub(crate) config: KnobConfig<'a>,
}

impl<'a> Knob<'a> {
    pub fn new(value: &'a mut f32, min: f32, max: f32, color: Color32) -> Self {
        Self {
            value,
            min,
            max,
            config: KnobConfig::new(color),
        }
    }

    pub fn with_angle(mut self, start: f32, end: f32) -> Self {
        self.config.min_angle = start.to_radians();
        self.config.max_angle = end.to_radians();
        self.config.value_min_angle = (start - 6.0).to_radians();
        self.config.value_max_angle = (end - 6.0).to_radians();
        self.config.last_value_min_angle = (start - 12.0).to_radians();
        self.config.last_value_max_angle = (end - 12.0).to_radians();
        self
    }

    pub fn with_label(mut self, label: &'a str) -> Self {
        self.config.label = Some(label);
        self
    }

    pub fn with_reset_value(mut self, value: f32) -> Self {
        self.config.reset_value = Some(value);
        self
    }
}

pub(crate) struct KnobRenderer<'a> {
    config: &'a KnobConfig<'a>,
    raw: f32,
    min: f32,
    max: f32,
}

impl<'a> KnobRenderer<'a> {
    fn new(config: &'a KnobConfig, raw: f32, min: f32, max: f32) -> Self {
        Self {
            config,
            raw,
            min,
            max,
        }
    }

    fn compute_angle(&self) -> f32 {
        if self.min == self.max || self.raw.is_nan() {
            self.config.min_angle
        } else {
            self.config.min_angle
                + self.raw * (self.config.max_angle - self.config.min_angle)
        }
    }

    fn render_knob(&self, painter: &Painter, center: Pos2, radius: f32, hovered: bool) {
        let knob_color = if hovered {
            GRAY.linear_multiply(1.15)
        } else {
            GRAY
        };

        painter.circle_filled(
            center,
            radius - self.config.stroke_width / 2.0,
            BG.gamma_multiply(0.15),
        );

        painter.circle_stroke(
            center,
            radius,
            Stroke::new(self.config.stroke_width, knob_color),
        );

        self.render_background_arc(painter, center, radius);

        let angle = self.compute_angle();
        let pointer = center + Vec2::angled(angle) * (radius * 0.65);
        painter.line_segment(
            [center, pointer],
            Stroke::new(
                self.config.stroke_width * 1.2,
                self.config.color,
            ),
        );
    }

    fn render_background_arc(&self, painter: &Painter, center: Pos2, radius: f32) {
        let arc_start = self.config.min_angle;
        let arc_end = self.config.max_angle - arc_start;
        let segments = 128;
        let arc_color = GRAY.gamma_multiply(0.45);
        let arc_radius = radius * 0.85;

        let mut points = Vec::with_capacity(segments + 1);
        for i in 0..=segments {
            let t = i as f32 / segments as f32;
            let angle = arc_start + arc_end * t;
            let pos = center + Vec2::angled(angle) * arc_radius;
            points.push(pos);
        }

        painter.add(Shape::line(
            points,
            Stroke::new(self.config.stroke_width, arc_color),
        ));

        let filled_segments = (segments as f32
            * self.raw.clamp(0.0, 1.0))
            as usize;

        if filled_segments > 0 {
            let mut fill_points = Vec::with_capacity(filled_segments + 1);
            for i in 0..=filled_segments {
                let t = i as f32 / segments as f32;
                let angle = arc_start + arc_end * t;
                let pos = center + Vec2::angled(angle) * arc_radius;
                fill_points.push(pos);
            }

            painter.add(Shape::line(
                fill_points,
                Stroke::new(
                    self.config.stroke_width * 1.2,
                    self.config.color,
                ),
            ));
        }
    }

    fn render_value_range(&self, painter: &Painter, center: Pos2, radius: f32) {
        let arc_start = self.config.value_min_angle;
        let arc_end = self.config.value_max_angle - arc_start;

        let font_id = FontId::proportional(self.config.font_size * 0.7);
        let arc_radius = radius * 1.6;

        for i in 0..10 {
            let t = i as f32 / 10.0;
            let angle = arc_start + arc_end * t;
            let pos = center + Vec2::angled(angle) * arc_radius;
    
            let galley = painter.fonts_mut(|f| f.layout_no_wrap(
                i.to_string(),
                font_id.clone(),
                FG1
            ));
    
            painter.add(Shape::Text(TextShape {
                pos,
                galley,
                override_text_color: None,
                angle: angle + FRAC_PI_2,
                underline: Stroke::NONE,
                fallback_color: YELLOW,
                opacity_factor: 1.0,
            }));
        }

        let arc_start = self.config.last_value_min_angle;
        let arc_end = self.config.last_value_max_angle - arc_start;
        let t = 1.0;
        let angle = arc_start + arc_end * t;
        let pos = center + Vec2::angled(angle) * arc_radius;

        let galley = painter.fonts_mut(|f| f.layout_no_wrap(
            10.to_string(),
            font_id.clone(),
            FG1
        ));

        painter.add(Shape::Text(TextShape {
            pos,
            galley,
            override_text_color: None,
            angle: angle + FRAC_PI_2,
            underline: Stroke::NONE,
            fallback_color: YELLOW,
            opacity_factor: 1.0,
        }));
    }

    fn render_label(&self, ui: &Ui, center: Pos2, radius: f32) {
        if let Some(label) = &self.config.label {
            let label_margin = 8.0;
            let label_pos = Vec2::new(center.x, center.y + radius * 2.0 + label_margin);

            ui.painter().text(
                label_pos.to_pos2(),
                Align2::CENTER_BOTTOM,
                format!("{}", label),
                FontId::proportional(self.config.font_size),
                FG1,
            );
        }
    }

    fn calculate_size(&self) -> Vec2 {
        let s = self.config.size * 2.0;
        let knob_size = Vec2::new(s, s);

        knob_size
    }

    fn calculate_knob_rect(&self, rect: Rect) -> Rect {
        let knob_size = Vec2::splat(self.config.size);

        Rect::from_center_size(rect.center(), knob_size)
    }
}

impl Widget for Knob<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        if self.value.is_nan() {
            *self.value = self.min;
        }

        let mut raw = remap(*self.value, self.min..=self.max, 0.0..=1.0);

        let renderer = KnobRenderer::new(&self.config, raw, self.min, self.max);
        let adjusted_size = renderer.calculate_size();

        let (rect, response) = ui.allocate_exact_size(adjusted_size, Sense::click_and_drag());

        let mut response = response;
        if response.dragged() {
            let delta = response.drag_delta().y;
            let step = self.config.step;
            raw = (raw - delta * step).clamp(0.0,1.0);

            raw = {
                let steps = (raw / step).round();
                (steps * step).clamp(0.0, 1.0)
            };

            if self.value.is_nan() {
                *self.value = 0.0;
            }

            response.mark_changed();
        } else if response.hovered() && let Some(scroll) = ui.input(|input| {
                input.events.iter().find_map(|e| match e {
                    Event::MouseWheel { delta, .. } => Some(*delta),
                    _ => None,
                })
            }) {
            raw = (raw + scroll.y * self.config.step)
            .clamp(0.0, 1.0);

            response.mark_changed();
        }

        *self.value = remap(raw, 0.0..=1.0, self.min..=self.max);

        if response.double_clicked()
            && let Some(reset_value) = self.config.reset_value {
                *self.value = reset_value;
                response.mark_changed();
            }

        let knob_rect = renderer.calculate_knob_rect(rect);
        let center = knob_rect.center();
        let radius = self.config.size / 2.0;

        let updated_renderer = KnobRenderer::new(&self.config, raw, self.min, self.max);
        updated_renderer.render_knob(ui.painter(), center, radius, response.hovered());
        updated_renderer.render_value_range(ui.painter(), center, radius);
        updated_renderer.render_label(ui, center, radius);

        if self.config.label.is_some() && response.hovered() {
            response.clone()
                .on_hover_text(format!("{:.2}", *self.value * 10.0));
        }

        response
    }
}
