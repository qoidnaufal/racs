use std::sync::Arc;
use std::sync::mpsc::channel;

use egui_baseview::baseview::{Size, WindowHandle, WindowOpenOptions, WindowScalePolicy};
use egui::style::HandleShape;
use egui_baseview::{EguiWindow, Queue};
use egui::*;
use clack_extensions::gui::Window;

use sampler::OversamplingMode;
use mna::components::triode::TriodeModel;

use crate::params::{Mk2cpSharedParams, GUIParams, SharedParams};
use crate::knob::*;

pub const WIDTH: f64 = 1080.0;
pub const HEIGHT: f64 = 300.0;
pub const TITLE: &'static str = "mk2cp";

pub const BG: Color32 = Color32::from_rgb(0x28, 0x28, 0x28);
pub const FG0: Color32 = Color32::from_rgb(0xfb, 0xf1, 0xc7);
pub const FG1: Color32 = Color32::from_rgb(0xeb, 0xdb, 0xb2);
pub const FG2: Color32 = Color32::from_rgb(0x3c, 0x38, 0x36);
pub const GRAY: Color32 = Color32::from_rgb(0x50, 0x49, 0x45);
pub const GRAY2: Color32 = Color32::from_rgb(0x92, 0x83, 0x74);
pub const ORANGE: Color32 = Color32::from_rgb(0xfe, 0x80, 0x19);
pub const GREEN: Color32 = Color32::from_rgb(0x98, 0x97, 0x1a);
pub const YELLOW: Color32 = Color32::from_rgb(0xd7, 0x99, 0x21);
pub const YELLOW2: Color32 = Color32::from_rgb(0xfa, 0xbd, 0x2f);
pub const RED1: Color32 = Color32::from_rgb(0xcc, 0x24, 0x1d);

pub struct AppState {
    pub local_params: GUIParams,
    pub shared_params: Arc<SharedParams>,
}

unsafe impl Send for AppState {}

impl AppState {
    pub fn new(shared: &Arc<SharedParams>) -> Self {
        Self {
            local_params: GUIParams::from_shared_params(shared),
            shared_params: Arc::clone(shared),
        }
    }
}

pub struct PreampGUI {
    pub handle: WindowHandle,
    pub cx: Context,
}

impl PreampGUI {
    pub fn new(parent: &Window<'_>, state: &Mk2cpSharedParams) -> Self {
        let settings = WindowOpenOptions {
            title: TITLE.to_owned(),
            size: Size::new(WIDTH, HEIGHT),
            scale: WindowScalePolicy::SystemScaleFactor,
            ..Default::default()
        };

        let (tx, rx) = channel();

        let handle = EguiWindow::open_parented(
            &parent,
            settings,
            Default::default(),
            AppState::new(&state.params),
            move |cx, _queue, _state| {
                tx.send(cx.clone()).unwrap();
            },
            |ui, queue, state| update(ui, queue, state)
        );

        let cx = rx.recv().unwrap();

        Self {
            handle,
            cx,
        }
    }

    pub fn request_redraw(&self) {
        self.cx.request_repaint();
    }
}

fn update(ui: &mut egui::Ui, _queue: &mut Queue, state: &mut AppState) {
    state.local_params = GUIParams::from_shared_params(&state.shared_params);

    CentralPanel::default().show_inside(ui, |ui| {
        ui.set_width(WIDTH as _);
        ui.set_height(HEIGHT as _);

        ui.vertical_centered(|ui| {
            list_selector(ui, state);

            ui.horizontal(|ui| {
                knobs_and_switches(ui, state);
                post_eq(ui, state);

                ui.add_space(8.0);
                let post_eq = ui.add(toggle(&mut state.local_params.post_eq, "Graphic Eq", GREEN, YELLOW2));
                let post_eq_changed = post_eq.changed();
                if post_eq_changed {
                    state.shared_params.toggle_post_eq(state.local_params.post_eq);
                    state.shared_params.dirty.store(true, std::sync::atomic::Ordering::Relaxed);
                }
            });
        });
    });
}

fn knobs_and_switches(ui: &mut Ui, state: &mut AppState) {
    let layout = Layout::top_down(Align::Min);
    let builder = UiBuilder::new().layout(layout);
    ui.scope_builder(builder, |ui| {
        knob_controls(ui, state);
        switches(ui, state);
    });
}

macro_rules! create_knob {
    ($param:ident, $update:ident, $label:literal, $ui:ident, $state:ident, $dirty:ident) => {
        let response = $ui.add(knob(&mut $state.local_params.$param, $label, ORANGE));
        if response.changed() {
            $state.shared_params.$update($state.local_params.$param);
            $dirty = true;
        }
    };
}

fn knob_controls(ui: &mut Ui, state: &mut AppState) {
    Frame::new()
        .corner_radius(8)
        .outer_margin(Margin::symmetric(2, 0))
        .inner_margin(Margin::symmetric(10, 10))
        .fill(BG)
        .stroke(Stroke::new(2f32, FG2))
        .show(ui, |ui| {
            let layout = Layout::left_to_right(Align::Min);
            let mut style = Style::default();
            style.spacing.item_spacing = vec2(20.0, 0.0);
            let builder = UiBuilder::new().layout(layout).style(style);
            ui.scope_builder(builder, |ui| {
                ui.set_height(100.0);

                let mut dirty = false;

                create_knob!(volume1, set_volume1, "Volume1", ui, state, dirty);
                create_knob!(treble, set_treble, "Treble", ui, state, dirty);
                create_knob!(bass, set_bass, "Bass", ui, state, dirty);
                create_knob!(middle, set_middle, "Middle", ui, state, dirty);
                create_knob!(master, set_master, "Master", ui, state, dirty);
                create_knob!(lead_drive, set_lead_drive, "Lead Drive", ui, state, dirty);
                create_knob!(lead_master, set_lead_master, "Lead Master", ui, state, dirty);

                if dirty { state.shared_params.set_dirty() }
            })
        });
}

macro_rules! green_switch {
    ($param:ident, $update:ident, $label:literal, $ui:ident, $state:ident, $dirty:ident) => {
        let response = $ui.add(toggle(&mut $state.local_params.$param, $label, GREEN, YELLOW2));
        if response.changed() {
            $state.shared_params.$update($state.local_params.$param);
            $dirty = true;
        }
    };
}

macro_rules! red_switch {
    ($param:ident, $update:ident, $label:literal, $ui:ident, $state:ident, $dirty:ident) => {
        let response = $ui.add(toggle(&mut $state.local_params.$param, $label, ORANGE, RED1));
        if response.changed() {
            $state.shared_params.$update($state.local_params.$param);
            $dirty = true;
        }
    };
}

fn switches(ui: &mut Ui, state: &mut AppState) {
    Frame::new()
        .corner_radius(8)
        .outer_margin(Margin::symmetric(2, 0))
        .inner_margin(Margin::symmetric(10, 2))
        .fill(BG)
        .stroke(Stroke::new(2f32, FG2))
        .show(ui, |ui| {
            let layout = Layout::left_to_right(Align::Center);
            let mut style = Style::default();
            style.spacing.item_spacing = vec2(64.0, 0.0);

            let builder = UiBuilder::new().layout(layout).style(style);
            ui.scope_builder(builder, |ui| {
                ui.set_height(20.0);
                ui.set_width(680.0);
                ui.add_space(22.0);

                let mut dirty = true;

                green_switch!(rhythm_bright, toggle_rhythm_bright, "Bright1", ui, state, dirty);
                green_switch!(treble_shift, toggle_treble_shift, "Treble Shift", ui, state, dirty);
                green_switch!(bass_shift, toggle_bass_shift, "Bass Shift", ui, state, dirty);
                ui.add_space(100.0);
                green_switch!(deep, toggle_deep, "Deep/Boost", ui, state, dirty);
                red_switch!(lead, toggle_lead, "Lead", ui, state, dirty);
                red_switch!(lead_bright, toggle_lead_bright, "Lead Bright", ui, state, dirty);

                if dirty { state.shared_params.set_dirty() }
            })
        });
}

macro_rules! eq_slider {
    ($hz:ident, $update:ident, $ui:ident, $state:ident, $dirty:ident, $label:literal) => {
        let response = $ui.add(slider(&mut $state.local_params.$hz));
        if response.changed() {
            $dirty = true;
            $state.shared_params.$update($state.local_params.$hz)
        }
        response.clone().on_hover_text(format!("{:.2}", $state.local_params.$hz));
        let rect = response.rect;
        $ui.painter().text(
            pos2(rect.center().x, rect.max.y + 30.0),
            Align2::CENTER_BOTTOM,
            $label,
            FontId::proportional(12.0),
            FG1
        );
    };
}

fn post_eq(ui: &mut Ui, state: &mut AppState) {
    Frame::new()
        .corner_radius(8)
        .outer_margin(Margin::symmetric(2, 0))
        .inner_margin(Margin::symmetric(10, 10))
        .fill(BG)
        .stroke(Stroke::new(2f32, FG2))
        .show(ui, |ui| {
            let layout = Layout::left_to_right(Align::Min);
            let mut style = Style::default();
            style.spacing.item_spacing = vec2(40.0, 0.0);
            style.spacing.slider_width = 130.0;
            let builder = UiBuilder::new().layout(layout).style(style);
            ui.scope_builder(builder, |ui| {
                ui.set_height(130.0);
                let mut dirty = false;

                let rect = ui.available_rect_before_wrap();
                let max_x = rect.min.x + 40.0 * 4.0 + 18.0 * 5.0;
                let min_y = rect.min.y;
                let max_y = rect.max.y;
                let center_y = rect.center().y;
                ui.painter().rect_stroke(
                    Rect {
                        min: pos2(rect.min.x, min_y + (center_y - min_y) / 4.0),
                        max: pos2(max_x + 1.0, max_y - (max_y - center_y) / 4.0),
                    },
                    CornerRadius::same(5),
                    Stroke::new(0.5f32, FG0),
                    StrokeKind::Outside
                );
                ui.painter().hline(
                    rect.min.x + 20.0..=max_x - 21.0,
                    rect.center().y,
                    Stroke::new(0.5f32, FG0)
                );

                eq_slider!(post_eq_80, set_80hz, ui, state, dirty, "80hz");
                eq_slider!(post_eq_240, set_240hz, ui, state, dirty, "240hz");
                eq_slider!(post_eq_750, set_750hz, ui, state, dirty, "750hz");
                eq_slider!(post_eq_2200, set_2200hz, ui, state, dirty, "2200hz");
                eq_slider!(post_eq_6600, set_6600hz, ui, state, dirty, "6600hz");

                if dirty { state.shared_params.set_dirty() }
            })
        });
}

macro_rules! select_tube {
    ($ui:ident, $state:ident, $tube:ident, $set_tube:ident, $dirty:ident, $label:literal) => {
        let $tube = $state.local_params.$tube;
        ComboBox::from_label($label)
            .selected_text($state.local_params.$tube.to_string())
            .show_ui($ui, |ui| {
                ui.selectable_value(&mut $state.local_params.$tube, TriodeModel::Rsd1, "RSD new");
                ui.selectable_value(&mut $state.local_params.$tube, TriodeModel::Rsd2, "RSD old");
                ui.selectable_value(&mut $state.local_params.$tube, TriodeModel::Ehx, "EHX");
            });
        if $tube != $state.local_params.$tube {
            $state.shared_params.$set_tube($state.local_params.$tube as u32 as f32);
            $dirty = true;
        }
    };
}

fn list_selector(ui: &mut Ui, state: &mut AppState) {
    ui.horizontal(|ui| {
        let mut dirty = false;
        let before = state.local_params.oversampling;
        ComboBox::from_label("Oversampling Mode")
            .selected_text(state.local_params.oversampling.to_string())
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut state.local_params.oversampling, OversamplingMode::None, "x1");
                ui.selectable_value(&mut state.local_params.oversampling, OversamplingMode::X2, "x2");
                ui.selectable_value(&mut state.local_params.oversampling, OversamplingMode::X4, "x4");
            });
        if before != state.local_params.oversampling {
            state.shared_params.set_oversampling(state.local_params.oversampling.into());
            dirty = true;
        }
        select_tube!(ui, state, v1a, set_v1a, dirty, "V1A");
        select_tube!(ui, state, v1b, set_v1b, dirty, "V1B");
        select_tube!(ui, state, v3b, set_v3b, dirty, "V3B");
        select_tube!(ui, state, v4a, set_v4a, dirty, "V4A");
        select_tube!(ui, state, v2a, set_v2a, dirty, "V2A");
        select_tube!(ui, state, v2b, set_v2b, dirty, "V2B");

        if dirty { state.shared_params.set_dirty() }
    });
}

fn slider<'a>(value: &'a mut f32) -> Slider<'a> {
    Slider::new(value, 0.0..=1.0)
        .vertical()
        .show_value(false)
        .handle_shape(HandleShape::Rect { aspect_ratio: 1.0 })
}

fn toggle_ui(
    ui: &mut Ui,
    on: &mut bool,
    label: &str,
    active_color: Color32,
    active_stroke: Color32,
) -> Response {
    let desired_size = ui.spacing().interact_size.y * vec2(2.0, 1.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    response.widget_info(|| {
        WidgetInfo::selected(WidgetType::Checkbox, ui.is_enabled(), *on, "")
    });

    if ui.is_rect_visible(rect) {
        let fill = if *on { active_color } else { GRAY };
        let stroke = if *on { active_stroke } else { GRAY2 };

        let how_on = ui.ctx().animate_bool_responsive(response.id, *on);
        let visuals = ui.style().interact_selectable(&response, *on);
        let rect = rect.expand(visuals.expansion);
        let radius = 0.5 * rect.height();

        ui.painter().rect(
            rect,
            radius,
            fill,
            Stroke::new(1f32, stroke),
            StrokeKind::Inside,
        );
        let circle_x = lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
        let center = pos2(circle_x, rect.center().y);
        ui.painter().circle(center, 0.75 * radius, fill, Stroke::new(1f32, stroke));
        ui.painter().text(
            Vec2::new(rect.center().x, rect.max.y + 25.0).to_pos2(),
            Align2::CENTER_BOTTOM,
            label,
            FontId::proportional(12.0),
            FG1
        );
    }

    response
}

fn toggle<'a>(
    active: &'a mut bool,
    label: &'a str,
    active_color: Color32,
    active_stroke: Color32
) -> impl Widget + 'a {
    move |ui: &mut Ui| toggle_ui(ui, active, label, active_color, active_stroke)
}
