use egui_baseview::egui::*;

pub fn knob<'a>(value: &'a mut f32, label: &'a str) -> Knob<'a> {
    Knob::new(value, 0.0, 10.0, KnobStyle::Wiper)
        .with_label(label, LabelPosition::Bottom)
        .with_step(Some(0.01))
        .with_sweep_range(0.125, 0.75)
        .with_middle_scroll()
}

#[allow(unused)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnobStyle {
    Wiper,
    Dot,
}

#[allow(unused)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelPosition {
    Top,
    Bottom,
    Left,
    Right,
}

/// Color configuration for the knob widget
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

pub struct KnobConfig {
    pub(crate) size: f32,
    pub(crate) font_size: f32,
    pub(crate) stroke_width: f32,
    pub(crate) colors: KnobColors,
    pub(crate) label: Option<String>,
    pub(crate) label_position: LabelPosition,
    pub(crate) style: KnobStyle,
    pub(crate) label_offset: f32,
    pub(crate) label_format: Box<dyn Fn(f32) -> String>,
    pub(crate) step: Option<f32>,
    pub(crate) drag_sensitivity: f32,
    pub(crate) show_background_arc: bool,
    pub(crate) show_filled_segments: bool,
    pub(crate) min_angle: f32,
    pub(crate) max_angle: f32,
    pub(crate) reset_value: Option<f32>,
    pub(crate) allow_scroll: bool,
    pub(crate) logarithmic_scaling: bool,
}

impl KnobConfig {
    pub fn new(style: KnobStyle) -> Self {
        Self {
            size: 40.0,
            font_size: 12.0,
            stroke_width: 2.0,
            colors: KnobColors::default(),
            label: None,
            label_position: LabelPosition::Bottom,
            style,
            label_offset: 1.0,
            label_format: Box::new(|v| format!("{:.1}", v)),
            step: None,
            min_angle: -std::f32::consts::PI,
            max_angle: std::f32::consts::PI * 0.5,
            drag_sensitivity: 0.005,
            show_background_arc: true,
            show_filled_segments: true,
            reset_value: None,
            allow_scroll:false,
            logarithmic_scaling: false,
        }
    }
}

pub(crate) struct KnobRenderer<'a> {
    config: &'a KnobConfig,
    value: f32,
    raw: f32,
    min: f32,
    max: f32,
}

impl<'a> KnobRenderer<'a> {
    pub fn new(config: &'a KnobConfig, value: f32, raw: f32, min: f32, max: f32) -> Self {
        Self {
            config,
            value,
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

        if self.config.show_background_arc {
            self.render_background_arc(painter, center, radius);
        }

        let angle = self.compute_angle();
        match self.config.style {
            KnobStyle::Wiper => {
                let pointer = center + Vec2::angled(angle) * (radius * 0.65);
                painter.line_segment(
                    [center, pointer],
                    Stroke::new(
                        self.config.stroke_width * 1.2,
                        self.config.colors.line_color,
                    ),
                );
            }
            KnobStyle::Dot => {
                let dot_pos = center + Vec2::angled(angle) * (radius * 0.7);
                painter.circle_filled(
                    dot_pos,
                    self.config.stroke_width * 1.8,
                    self.config.colors.line_color,
                );
            }
        }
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

        if self.config.show_filled_segments {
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
    }

    #[inline]
    pub fn render_label(&self, ui: &Ui, rect: Rect) {
        if let Some(label) = &self.config.label {
            let label_text = format!("{}: {}", label, (self.config.label_format)(self.value));
            let font_id = FontId::proportional(self.config.font_size);
            let label_padding = 4.0;

            let (label_pos, alignment) = match self.config.label_position {
                LabelPosition::Top => (
                    Vec2::new(rect.center().x, rect.min.y + label_padding),
                    Align2::CENTER_TOP,
                ),
                LabelPosition::Bottom => (
                    Vec2::new(rect.center().x, rect.max.y - label_padding),
                    Align2::CENTER_BOTTOM,
                ),
                LabelPosition::Left => (
                    Vec2::new(rect.min.x + label_padding, rect.center().y),
                    Align2::LEFT_CENTER,
                ),
                LabelPosition::Right => (
                    Vec2::new(rect.max.x - label_padding, rect.center().y),
                    Align2::RIGHT_CENTER,
                ),
            };

            ui.painter().text(
                label_pos.to_pos2(),
                alignment,
                label_text,
                font_id,
                self.config.colors.text_color,
            );
        }
    }

    #[inline]
    pub fn calculate_size(&self, ui: &Ui) -> Vec2 {
        let knob_size = Vec2::splat(self.config.size + self.config.stroke_width * 2.0);

        let label_size = if let Some(label) = &self.config.label {
            let font_id = FontId::proportional(self.config.font_size);
            let max_text = format!("{}: {}", label, (self.config.label_format)(self.max));
            ui.painter()
                .layout(max_text, font_id, Color32::WHITE, f32::INFINITY)
                .size()
        } else {
            Vec2::ZERO
        };

        let label_padding = 8.0;

        match self.config.label_position {
            LabelPosition::Top | LabelPosition::Bottom => Vec2::new(
                knob_size.x.max(label_size.x + label_padding * 2.0),
                knob_size.y + label_size.y + label_padding + self.config.label_offset,
            ),
            LabelPosition::Left | LabelPosition::Right => Vec2::new(
                knob_size.x + label_size.x + label_padding + self.config.label_offset,
                knob_size.y.max(label_size.y + label_padding),
            ),
        }
    }

    #[inline]
    pub fn calculate_knob_rect(&self, rect: Rect) -> Rect {
        let knob_size = Vec2::splat(self.config.size);

        match self.config.label_position {
            LabelPosition::Left => {
                Rect::from_min_size(rect.right_top() + Vec2::new(-knob_size.x, 0.0), knob_size)
            }
            LabelPosition::Right => Rect::from_min_size(rect.left_top(), knob_size),
            LabelPosition::Top => Rect::from_min_size(
                rect.left_bottom() + Vec2::new((rect.width() - knob_size.x) / 2.0, -knob_size.y),
                knob_size,
            ),
            LabelPosition::Bottom => Rect::from_min_size(
                rect.left_top() + Vec2::new((rect.width() - knob_size.x) / 2.0, 0.0),
                knob_size,
            ),
        }
    }
}

pub struct Knob<'a> {
    pub(crate) value: &'a mut f32,
    pub(crate) min: f32,
    pub(crate) max: f32,
    pub(crate) config: KnobConfig,
}

impl<'a> Knob<'a> {
    pub fn new(value: &'a mut f32, min: f32, max: f32, style: KnobStyle) -> Self {
        Self {
            value,
            min,
            max,
            config: KnobConfig::new(style),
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

    // pub fn with_size(mut self, size: f32) -> Self {
    //     self.config.size = size;
    //     self
    // }

    // pub fn with_font_size(mut self, size: f32) -> Self {
    //     self.config.font_size = size;
    //     self
    // }

    // pub fn with_stroke_width(mut self, width: f32) -> Self {
    //     self.config.stroke_width = width;
    //     self
    // }

    // pub fn with_colors(
    //     mut self,
    //     knob_color: Color32,
    //     line_color: Color32,
    //     text_color: Color32,
    // ) -> Self {
    //     self.config.colors.knob_color = knob_color;
    //     self.config.colors.line_color = line_color;
    //     self.config.colors.text_color = text_color;
    //     self
    // }

    #[inline]
    pub fn with_label(mut self, label: impl Into<String>, position: LabelPosition) -> Self {
        self.config.label = Some(label.into());
        self.config.label_position = position;
        self
    }

    // pub fn with_label_offset(mut self, offset: f32) -> Self {
    //     self.config.label_offset = offset;
    //     self
    // }

    // pub fn with_label_format(mut self, format: impl Fn(f32) -> String + 'static) -> Self {
    //     self.config.label_format = Box::new(format);
    //     self
    // }

    #[inline]
    pub fn with_step(mut self, step: Option<f32>) -> Self {
        self.config.step = step;
        self
    }

    // pub fn with_background_arc(mut self, enabled: bool) -> Self {
    //     self.config.show_background_arc = enabled;
    //     self
    // }

    // pub fn with_show_filled_segments(mut self, enabled: bool) -> Self {
    //     self.config.show_filled_segments = enabled;
    //     self
    // }

    // pub fn with_drag_sensitivity(mut self, sensitivity: f32) -> Self {
    //     self.config.drag_sensitivity = sensitivity;
    //     self
    // }

    // #[inline]
    // pub fn with_double_click_reset(mut self, reset_value: f32) -> Self {
    //     self.config.reset_value = Some(reset_value);
    //     self
    // }

    #[inline]
    pub fn with_middle_scroll(mut self) -> Self {
        self.config.allow_scroll = true;
        self
    }
    // pub fn with_logarithmic_scaling(mut self) -> Self {
    //     self.config.logarithmic_scaling = true;
    //     self
    // }
}

impl Widget for Knob<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        if self.value.is_nan() {
            *self.value = self.min;
        }

        let mut raw = if self.config.logarithmic_scaling {
            remap(*self.value, self.min..=self.max, 1.0..=10.0).log(10.0)
        } else {
            remap(*self.value, self.min..=self.max, 0.0..=1.0)
        };

        let renderer = KnobRenderer::new(&self.config, *self.value, raw, self.min, self.max);
        let adjusted_size = renderer.calculate_size(ui);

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

        *self.value = if self.config.logarithmic_scaling {
            remap(10f32.powf(raw), 1.0..=10.0, self.min..=self.max)
        }else {
            remap(raw, 0.0..=1.0, self.min..=self.max)
        };

        if response.double_clicked()
            && let Some(reset_value) = self.config.reset_value {
                *self.value = reset_value;
                response.mark_changed();
            }

        let knob_rect = renderer.calculate_knob_rect(rect);
        let center = knob_rect.center();
        let radius = self.config.size / 2.0;

        let updated_renderer = KnobRenderer::new(&self.config, *self.value, raw, self.min, self.max);
        updated_renderer.render_knob(ui.painter(), center, radius, response.hovered());
        updated_renderer.render_label(ui, rect);

        if self.config.label.is_some() && response.hovered() {
            response
                .clone()
                .on_hover_text((self.config.label_format)(*self.value));
        }

        response
    }
}
