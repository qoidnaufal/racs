use egui_baseview::egui::*;
use egui_baseview::egui::epaint::TextShape;

pub fn knob<'a>(value: &'a mut f32, label: &'a str) -> Knob<'a> {
    Knob::new(value, 0.0, 1.0)
        .with_label(label)
        .with_step(Some(0.001))
        .with_sweep_range(0.125, 0.75)
        .with_middle_scroll()
}

#[derive(Debug, Clone, Copy)]
pub struct KnobColors {
    pub knob_color: Color32,
    pub line_color: Color32,
    pub text_color: Color32,
}

impl Default for KnobColors {
    fn default() -> Self {
        Self {
            knob_color: Color32::GRAY,
            line_color: Color32::GRAY,
            text_color: Color32::WHITE,
        }
    }
}

pub struct KnobConfig<'a> {
    pub(crate) size: f32,
    pub(crate) font_size: f32,
    pub(crate) stroke_width: f32,
    pub(crate) colors: KnobColors,
    pub(crate) label: Option<&'a str>,
    pub(crate) step: Option<f32>,
    pub(crate) drag_sensitivity: f32,
    pub(crate) min_angle: f32,
    pub(crate) max_angle: f32,
    pub(crate) reset_value: Option<f32>,
    pub(crate) allow_scroll: bool,
}

impl<'a> KnobConfig<'a> {
    pub fn new() -> Self {
        Self {
            size: 40.0,
            font_size: 12.0,
            stroke_width: 2.0,
            colors: KnobColors::default(),
            label: None,
            step: None,
            min_angle: -std::f32::consts::PI,
            max_angle: std::f32::consts::PI * 0.5,
            drag_sensitivity: 0.005,
            reset_value: None,
            allow_scroll:false,
        }
    }
}

pub(crate) struct KnobRenderer<'a> {
    config: &'a KnobConfig<'a>,
    raw: f32,
    min: f32,
    max: f32,
}

impl<'a> KnobRenderer<'a> {
    pub fn new(config: &'a KnobConfig, raw: f32, min: f32, max: f32) -> Self {
        Self {
            config,
            raw,
            min,
            max,
        }
    }

    #[inline]
    pub fn compute_angle(&self) -> f32 {
        if self.min == self.max || self.raw.is_nan() {
            self.config.min_angle
        } else {
            self.config.min_angle
                + self.raw * (self.config.max_angle - self.config.min_angle)
        }
    }

    #[inline]
    pub fn render_knob(&self, painter: &Painter, center: Pos2, radius: f32, hovered: bool) {
        let knob_color = if hovered {
            self.config.colors.knob_color.linear_multiply(1.15)
        } else {
            self.config.colors.knob_color
        };

        painter.circle_filled(
            center,
            radius - self.config.stroke_width / 2.0,
            self.config.colors.knob_color.gamma_multiply(0.15),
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
                self.config.colors.line_color,
            ),
        );
    }

    #[inline]
    fn render_background_arc(&self, painter: &Painter, center: Pos2, radius: f32) {
        let arc_start = self.config.min_angle;
        let arc_end = self.config.max_angle;
        let segments = 128;
        let arc_color = self.config.colors.knob_color.gamma_multiply(0.35);
        let arc_radius = radius * 0.85;

        let mut points = Vec::with_capacity(segments + 1);
        for i in 0..=segments {
            let t = i as f32 / segments as f32;
            let angle = arc_start + (arc_end - arc_start) * t;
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
                let angle = arc_start + (arc_end - arc_start) * t;
                let pos = center + Vec2::angled(angle) * arc_radius;
                fill_points.push(pos);
            }

            painter.add(Shape::line(
                fill_points,
                Stroke::new(
                    self.config.stroke_width * 1.2,
                    self.config.colors.line_color,
                ),
            ));
        }
    }

    #[inline]
    pub fn render_value_range(&self, painter: &Painter, center: Pos2, radius: f32) {
        let arc_start = self.config.min_angle;
        let arc_end = self.config.max_angle;

        let font_id = FontId::proportional(self.config.font_size * 0.7);
        let color = Color32::WHITE;
        let arc_radius = radius * 1.6;

        for i in 0..=10 {
            let val = i.to_string();
            let t = i as f32 / if i < 10 { 10.0 } else { 9.9 };
            let angle = arc_start + (arc_end - arc_start) * t;
            let pos = center + Vec2::angled(angle) * arc_radius;
    
            let galley = painter.fonts_mut(|f| f.layout_no_wrap(
                val,
                font_id.clone(),
                color
            ));
    
            painter.add(Shape::Text(TextShape {
                pos,
                galley,
                override_text_color: None,
                angle: angle + std::f32::consts::FRAC_PI_2,
                underline: Stroke::NONE,
                fallback_color: Color32::BLACK,
                opacity_factor: 1.0,
            }));
        }
    }

    #[inline]
    pub fn render_label(&self, ui: &Ui, center: Pos2, radius: f32) {
        if let Some(label) = &self.config.label {
            let label_text = format!("{}", label);
            let font_id = FontId::proportional(self.config.font_size);
            let label_margin = 8.0;

            let label_pos = Vec2::new(center.x, center.y + radius * 2.0 + label_margin);

            ui.painter().text(
                label_pos.to_pos2(),
                Align2::CENTER_BOTTOM,
                label_text,
                font_id,
                self.config.colors.text_color,
            );
        }
    }

    #[inline]
    pub fn calculate_size(&self) -> Vec2 {
        let s = self.config.size * 2.0;
        let knob_size = Vec2::new(s, s);

        knob_size
    }

    #[inline]
    pub fn calculate_knob_rect(&self, rect: Rect) -> Rect {
        let knob_size = Vec2::splat(self.config.size);

        Rect::from_center_size(rect.center(), knob_size)

        // Rect::from_min_size(
        //     rect.left_top() + Vec2::new((rect.width() - knob_size.x) / 2.0, 0.0),
        //     knob_size,
        // )
    }
}

pub struct Knob<'a> {
    pub(crate) value: &'a mut f32,
    pub(crate) min: f32,
    pub(crate) max: f32,
    pub(crate) config: KnobConfig<'a>,
}

impl<'a> Knob<'a> {
    pub fn new(value: &'a mut f32, min: f32, max: f32) -> Self {
        Self {
            value,
            min,
            max,
            config: KnobConfig::new(),
        }
    }

    pub fn with_sweep_range(mut self, start_angle_normalized: f32, range: f32) -> Self {
        if start_angle_normalized.is_nan() || range.is_nan() {
            return self;
        }

        self.config.min_angle = 
            start_angle_normalized.rem_euclid(1.0) * std::f32::consts::TAU + std::f32::consts::PI / 2.0;
        self.config.max_angle = self.config.min_angle + range.max(0.0) * std::f32::consts::TAU;
        self
    }

    #[inline]
    pub fn with_label(mut self, label: &'a str) -> Self {
        self.config.label = Some(label);
        self
    }

    #[inline]
    pub fn with_step(mut self, step: Option<f32>) -> Self {
        self.config.step = step;
        self
    }

    #[inline]
    pub fn with_middle_scroll(mut self) -> Self {
        self.config.allow_scroll = true;
        self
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
            let step = self.config.step.unwrap_or(self.config.drag_sensitivity);
            raw = (raw - delta * step).clamp(0.0,1.0);

            raw = if let Some(step) = self.config.step {
                let steps = (raw / step).round();
                (steps * step).clamp(0.0, 1.0)
            } else {
                raw
            };

            if self.value.is_nan() {
                *self.value = 0.0;
            }

            response.mark_changed();
        } else if response.hovered() & self.config.allow_scroll && let Some(scroll) = ui.input(|input| {
                input.events.iter().find_map(|e| match e {
                    Event::MouseWheel { delta, .. } => Some(*delta),
                    _ => None,
                })
            }) {
            raw = (raw
                + scroll.y * self.config.step.unwrap_or(self.config.drag_sensitivity))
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
                .on_hover_text(format!("{:.3}", self.value));
        }

        response
    }
}
