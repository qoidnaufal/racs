use std::sync::Arc;
use std::sync::mpsc::channel;

use egui_baseview::baseview::{Size, WindowHandle, WindowOpenOptions, WindowScalePolicy};
use egui::style::HandleShape;
use egui_baseview::{EguiWindow, Queue};
use egui::*;
use clack_extensions::gui::Window;
use oversampling::OversamplingMode;
use components::triode::TriodeModel;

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

fn knob_controls(ui: &mut Ui, state: &mut AppState) {
    Frame::new()
        .corner_radius(8)
        .outer_margin(Margin::symmetric(2, 0))
        .inner_margin(Margin::symmetric(10, 10))
        .fill(BG)
        .stroke(Stroke::new(2.0, FG2))
        .show(ui, |ui| {
            let layout = Layout::left_to_right(Align::Min);
            let mut style = Style::default();
            style.spacing.item_spacing = vec2(20.0, 0.0);
            let builder = UiBuilder::new().layout(layout).style(style);
            ui.scope_builder(builder, |ui| {
                ui.set_height(100.0);

                let volume1_knob = ui.add(knob(&mut state.local_params.volume1, "Volume1", ORANGE));
                let treble_knob = ui.add(knob(&mut state.local_params.treble, "Treble", ORANGE));
                let bass_knob = ui.add(knob(&mut state.local_params.bass, "Bass", ORANGE));
                let middle_knob = ui.add(knob(&mut state.local_params.middle, "Middle", ORANGE));
                let master_knob = ui.add(knob(&mut state.local_params.master, "Master", ORANGE));
                let lead_drive_knob = ui.add(knob(&mut state.local_params.lead_drive, "Lead Drive", ORANGE));
                let lead_master_knob = ui.add(knob(&mut state.local_params.lead_master, "Lead Master", ORANGE));

                let volume1_changed = volume1_knob.changed();
                let treble_changed = treble_knob.changed();
                let bass_changed = bass_knob.changed();
                let middle_changed = middle_knob.changed();
                let master_changed = master_knob.changed();
                let lead_drive_changed = lead_drive_knob.changed();
                let lead_master_changed = lead_master_knob.changed();

                if volume1_changed { state.shared_params.set_volume1(state.local_params.volume1) }
                if treble_changed { state.shared_params.set_treble(state.local_params.treble) }
                if bass_changed { state.shared_params.set_bass(state.local_params.bass) }
                if middle_changed { state.shared_params.set_middle(state.local_params.middle) }
                if master_changed { state.shared_params.set_master(state.local_params.master) }
                if lead_drive_changed { state.shared_params.set_lead_drive(state.local_params.lead_drive) }
                if lead_master_changed { state.shared_params.set_lead_master(state.local_params.lead_master) }

                let dirty = volume1_changed
                    || treble_changed
                    || bass_changed
                    || middle_changed
                    || master_changed
                    || lead_drive_changed
                    || lead_master_changed;

                if dirty {
                    state.shared_params.dirty.store(dirty, std::sync::atomic::Ordering::Relaxed);
                }
            })
        });
}

fn switches(ui: &mut Ui, state: &mut AppState) {
    Frame::new()
        .corner_radius(8)
        .outer_margin(Margin::symmetric(2, 0))
        .inner_margin(Margin::symmetric(10, 2))
        .fill(BG)
        .stroke(Stroke::new(2.0, FG2))
        .show(ui, |ui| {
            let layout = Layout::left_to_right(Align::Center);
            let mut style = Style::default();
            style.spacing.item_spacing = vec2(64.0, 0.0);

            let builder = UiBuilder::new().layout(layout).style(style);
            ui.scope_builder(builder, |ui| {
                ui.set_height(20.0);
                ui.set_width(680.0);
                ui.add_space(22.0);

                let rhythm_bright = ui.add(toggle(&mut state.local_params.rhythm_bright, "Bright1", GREEN, YELLOW2));
                let treble_shift = ui.add(toggle(&mut state.local_params.treble_shift, "Treble Shift", GREEN, YELLOW2));
                let bass_shift = ui.add(toggle(&mut state.local_params.bass_shift, "Bass Shift", GREEN, YELLOW2));
                ui.add_space(100.0);
                let deep = ui.add(toggle(&mut state.local_params.deep, "Deep/Boost", GREEN, YELLOW2));
                let lead = ui.add(toggle(&mut state.local_params.lead, "Lead", ORANGE, RED1));
                let lead_bright = ui.add(toggle(&mut state.local_params.lead_bright, "Lead Bright", ORANGE, RED1));

                let rhythm_bright_changed = rhythm_bright.changed();
                let treble_shift_changed = treble_shift.changed();
                let bass_shift_changed = bass_shift.changed();
                let deep_changed = deep.changed();
                let lead_changed = lead.changed();
                let lead_bright_changed = lead_bright.changed();

                if treble_shift_changed { state.shared_params.toggle_treble_shift(state.local_params.treble_shift) }
                if bass_shift_changed { state.shared_params.toggle_bass_shift(state.local_params.bass_shift) }
                if deep_changed { state.shared_params.toggle_deep(state.local_params.deep) }
                if rhythm_bright_changed { state.shared_params.toggle_rhythm_bright(state.local_params.rhythm_bright) }
                if lead_changed { state.shared_params.toggle_lead(state.local_params.lead) }
                if lead_bright_changed { state.shared_params.toggle_lead_bright(state.local_params.lead_bright) }

                let dirty = rhythm_bright_changed
                    || treble_shift_changed
                    || bass_shift_changed
                    || deep_changed
                    || lead_changed
                    || lead_bright_changed;

                if dirty {
                    state.shared_params.dirty.store(dirty, std::sync::atomic::Ordering::Relaxed);
                }
            })
        });
}

fn post_eq(ui: &mut Ui, state: &mut AppState) {
    Frame::new()
        .corner_radius(8)
        .outer_margin(Margin::symmetric(2, 0))
        .inner_margin(Margin::symmetric(10, 10))
        .fill(BG)
        .stroke(Stroke::new(2.0, FG2))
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
                    Stroke::new(0.5, FG0),
                    StrokeKind::Outside
                );
                ui.painter().hline(
                    rect.min.x + 20.0..=max_x - 21.0,
                    rect.center().y,
                    Stroke::new(0.5, FG0)
                );

                let eq80 = ui.add(slider(&mut state.local_params.post_eq_80));
                if eq80.changed() {
                    dirty = true;
                    state.shared_params.set_80hz(state.local_params.post_eq_80)
                }
                let rect = eq80.rect;
                ui.painter().text(
                    pos2(rect.center().x, rect.max.y + 30.0),
                    Align2::CENTER_BOTTOM,
                    "80 hz",
                    FontId::proportional(12.0),
                    FG1
                );

                let eq240 = ui.add(slider(&mut state.local_params.post_eq_240));
                if eq240.changed() {
                    dirty = true;
                    state.shared_params.set_240hz(state.local_params.post_eq_240)
                }
                let rect = eq240.rect;
                ui.painter().text(
                    pos2(rect.center().x, rect.max.y + 30.0),
                    Align2::CENTER_BOTTOM,
                    "240 hz",
                    FontId::proportional(12.0),
                    FG1
                );

                let eq750 = ui.add(slider(&mut state.local_params.post_eq_750));
                if eq750.changed() {
                    dirty = true;
                    state.shared_params.set_750hz(state.local_params.post_eq_750)
                }
                let rect = eq750.rect;
                ui.painter().text(
                    pos2(rect.center().x, rect.max.y + 30.0),
                    Align2::CENTER_BOTTOM,
                    "750 hz",
                    FontId::proportional(12.0),
                    FG1
                );
            
                let eq2200 = ui.add(slider(&mut state.local_params.post_eq_2200));
                if eq2200.changed() {
                    dirty = true;
                    state.shared_params.set_2200hz(state.local_params.post_eq_2200)
                }
                let rect = eq2200.rect;
                ui.painter().text(
                    pos2(rect.center().x, rect.max.y + 30.0),
                    Align2::CENTER_BOTTOM,
                    "2200 hz",
                    FontId::proportional(12.0),
                    FG1
                );
            
                let eq6600 = ui.add(slider(&mut state.local_params.post_eq_6600));
                if eq6600.changed() {
                    dirty = true;
                    state.shared_params.set_6600hz(state.local_params.post_eq_6600)
                }
                let rect = eq6600.rect;
                ui.painter().text(
                    pos2(rect.center().x, rect.max.y + 30.0),
                    Align2::CENTER_BOTTOM,
                    "6600 hz",
                    FontId::proportional(12.0),
                    FG1
                );

                if dirty {
                    state.shared_params.dirty.store(dirty, std::sync::atomic::Ordering::Relaxed);
                }
            })
        });
}

macro_rules! select_tube {
    ($ui:ident, $state:ident, $tube:ident, $set_tube:ident) => {
        let $tube = $state.local_params.$tube;
        ComboBox::from_label(stringify!($tube).to_uppercase())
            .selected_text($state.local_params.$tube.to_string())
            .show_ui($ui, |ui| {
                ui.selectable_value(&mut $state.local_params.$tube, TriodeModel::Rsd1, "RSD new");
                ui.selectable_value(&mut $state.local_params.$tube, TriodeModel::Rsd2, "RSD old");
                ui.selectable_value(&mut $state.local_params.$tube, TriodeModel::Ehx, "EHX");
            });
        if $tube != $state.local_params.$tube {
            $state.shared_params.$set_tube($state.local_params.$tube as u32 as f32);
            $state.shared_params.dirty.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    };
}

fn list_selector(ui: &mut Ui, state: &mut AppState) {
    ui.horizontal(|ui| {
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
            state.shared_params.dirty.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        select_tube!(ui, state, v1a, set_v1a);
        select_tube!(ui, state, v1b, set_v1b);
        select_tube!(ui, state, v3b, set_v3b);
        select_tube!(ui, state, v4a, set_v4a);
        select_tube!(ui, state, v2a, set_v2a);
        select_tube!(ui, state, v2b, set_v2b);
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
            Stroke::new(1.0, stroke),
            StrokeKind::Inside,
        );
        let circle_x = lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
        let center = pos2(circle_x, rect.center().y);
        ui.painter().circle(center, 0.75 * radius, fill, Stroke::new(1.0, stroke));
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
