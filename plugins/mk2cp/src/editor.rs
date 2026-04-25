use std::sync::Arc;
use std::sync::mpsc::channel;

use baseview::{Size, WindowHandle, WindowOpenOptions, WindowScalePolicy};
use egui_baseview::egui::style::HandleShape;
use egui_baseview::{EguiWindow, Queue};
use egui_baseview::egui::*;
use clack_extensions::gui::Window;

use crate::params::{Mk2cpSharedParams, LocalParams, SharedParams};
use crate::knob::*;

pub const WIDTH: f64 = 1080.0;
pub const HEIGHT: f64 = 300.0;
pub const TITLE: &'static str = "mk2cp";

pub struct AppState {
    pub local_params: LocalParams,
    pub shared_params: Arc<SharedParams>,
}

impl AppState {
    pub fn new(shared: &Arc<SharedParams>) -> Self {
        Self {
            local_params: LocalParams::from_shared_params(shared),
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
            gl_config: Some(Default::default()),
        };

        let (tx, rx) = channel();

        let handle = EguiWindow::open_parented(
            &parent,
            settings,
            Default::default(),
            AppState::new(&state.params),
            move |cx: &Context, _queue: &mut Queue, _state: &mut AppState| {
                tx.send(cx.clone()).unwrap()
            },
            update
        );

        let cx = rx.recv().unwrap();

        Self {
            handle,
            cx,
        }
    }

    #[inline]
    pub fn request_redraw(&self) {
        self.cx.request_repaint();
    }
}

fn update(cx: &Context, _queue: &mut Queue, state: &mut AppState) {
    state.local_params = LocalParams::from_shared_params(&state.shared_params);

    CentralPanel::default().show(cx, |ui| {
        ui.set_width(WIDTH as _);
        ui.set_height(HEIGHT as _);

        ui.horizontal(|ui| {
            volume1(ui, state);
            knob_panels(ui, state);
            post_eq(ui, state);
        });

    });
}

fn volume1(ui: &mut Ui, state: &mut AppState) {
    Frame::new()
        .corner_radius(8)
        .outer_margin(Margin::symmetric(2, 0))
        .inner_margin(Margin::symmetric(8, 20))
        .fill(Color32::from_rgb(0x28, 0x28, 0x28))
        .stroke(Stroke::new(2.0, Color32::from_rgb(0x3c, 0x38, 0x36)))
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                let volume1_knob = ui.add(knob(&mut state.local_params.volume1, "Volume1"));
                if volume1_knob.changed() { state.shared_params.set_volume1(state.local_params.volume1) }
            })
        });
}

#[inline]
fn knob_panels(ui: &mut Ui, state: &mut AppState) {
    let layout = Layout::top_down(Align::Center);
    let builder = UiBuilder::new().layout(layout);
    ui.scope_builder(builder, |ui| {
        knob_controls(ui, state);
        switches(ui, state);
    });
}

#[inline]
fn knob_controls(ui: &mut Ui, state: &mut AppState) {
    Frame::new()
        .corner_radius(8)
        .outer_margin(Margin::symmetric(2, 0))
        .inner_margin(Margin::symmetric(10, 5))
        .fill(Color32::from_rgb(0x28, 0x28, 0x28))
        .stroke(Stroke::new(2.0, Color32::from_rgb(0x3c, 0x38, 0x36)))
        .show(ui, |ui| {
            let layout = Layout::left_to_right(Align::Center);
            let mut style = Style::default();
            style.spacing.item_spacing = vec2(20.0, 5.0);
            let builder = UiBuilder::new().layout(layout).style(style);
            ui.scope_builder(builder, |ui| {
                let treble_knob = ui.add(knob(&mut state.local_params.treble, "Treble"));
                let bass_knob = ui.add(knob(&mut state.local_params.bass, "Bass"));
                let middle_knob = ui.add(knob(&mut state.local_params.middle, "Middle"));
                let master_knob = ui.add(knob(&mut state.local_params.master, "Master1"));
                let lead_drive_knob = ui.add(knob(&mut state.local_params.lead_drive, "Lead Drive"));
                let lead_master_knob = ui.add(knob(&mut state.local_params.lead_master, "Lead Master"));

                if treble_knob.changed() { state.shared_params.set_treble(state.local_params.treble) }
                if bass_knob.changed() { state.shared_params.set_bass(state.local_params.bass) }
                if middle_knob.changed() { state.shared_params.set_middle(state.local_params.middle) }
                if master_knob.changed() { state.shared_params.set_master(state.local_params.master) }
                if lead_drive_knob.changed() { state.shared_params.set_lead_drive(state.local_params.lead_drive) }
                if lead_master_knob.changed() { state.shared_params.set_lead_master(state.local_params.lead_master) }
            })
        });
}

#[inline]
fn switches(ui: &mut Ui, state: &mut AppState) {
    Frame::new()
        .corner_radius(8)
        .outer_margin(Margin::symmetric(2, 10))
        .inner_margin(Margin::symmetric(25, 10))
        .fill(Color32::from_rgb(0x28, 0x28, 0x28))
        .stroke(Stroke::new(2.0, Color32::from_rgb(0x3c, 0x38, 0x36)))
        .show(ui, |ui| {
            let layout = Layout::left_to_right(Align::Center);
            let mut style = Style::default();
            style.spacing.item_spacing = vec2(50.0, 5.0);
            let builder = UiBuilder::new().layout(layout).style(style);
            ui.scope_builder(builder, |ui| {
                let treble_shift = ui.add(toggle(&mut state.local_params.treble_shift, "Treble Shift"));
                let bass_shift = ui.add(toggle(&mut state.local_params.bass_shift, "Bass Shift"));
                let rhythm_bright = ui.add(toggle(&mut state.local_params.rhythm_bright, "Rhythm Bright"));
                let lead_bright = ui.add(toggle(&mut state.local_params.lead_bright, "Lead Bright"));
                let deep = ui.add(toggle(&mut state.local_params.deep, "Deep"));
                let lead = ui.add(toggle(&mut state.local_params.lead, "Lead"));
                let post_eq = ui.add(toggle(&mut state.local_params.post_eq, "Graphic Eq"));

                if treble_shift.changed() { state.shared_params.toggle_treble_shift(state.local_params.treble_shift) }
                if bass_shift.changed() { state.shared_params.toggle_bass_shift(state.local_params.bass_shift) }
                if rhythm_bright.changed() { state.shared_params.toggle_rhythm_bright(state.local_params.rhythm_bright) }
                if lead_bright.changed() { state.shared_params.toggle_lead_bright(state.local_params.lead_bright) }
                if deep.changed() { state.shared_params.toggle_deep(state.local_params.deep) }
                if lead.changed() { state.shared_params.toggle_lead(state.local_params.lead) }
                if post_eq.changed() { state.shared_params.toggle_post_eq(state.local_params.post_eq) }
            })
        });
}

#[inline]
fn post_eq(ui: &mut Ui, state: &mut AppState) {
    Frame::new()
        .corner_radius(8)
        .outer_margin(Margin::symmetric(2, 0))
        .inner_margin(Margin::symmetric(10, 10))
        .fill(Color32::from_rgb(0x28, 0x28, 0x28))
        .stroke(Stroke::new(2.0, Color32::from_rgb(0x3c, 0x38, 0x36)))
        .show(ui, |ui| {
            let layout = Layout::left_to_right(Align::Center);
            let mut style = Style::default();
            style.spacing.item_spacing = vec2(40.0, 0.0);
            style.spacing.slider_width = 100.0;
            let builder = UiBuilder::new().layout(layout).style(style);
            ui.scope_builder(builder, |ui| {
                let eq80 = ui.add(slider(&mut state.local_params.post_eq_80));
                if eq80.changed() { state.shared_params.set_80hz(state.local_params.post_eq_80) }
                let rect = eq80.rect;
                ui.painter().text(
                    pos2(rect.center().x, rect.max.y + 30.0),
                    Align2::CENTER_BOTTOM,
                    "80 hz",
                    FontId::proportional(12.0),
                    Color32::WHITE
                );

                let eq240 = ui.add(slider(&mut state.local_params.post_eq_240));
                if eq240.changed() { state.shared_params.set_240hz(state.local_params.post_eq_240) }
                let rect = eq240.rect;
                ui.painter().text(
                    pos2(rect.center().x, rect.max.y + 30.0),
                    Align2::CENTER_BOTTOM,
                    "240 hz",
                    FontId::proportional(12.0),
                    Color32::WHITE
                );

                let eq750 = ui.add(slider(&mut state.local_params.post_eq_750));
                if eq750.changed() { state.shared_params.set_750hz(state.local_params.post_eq_750) }
                let rect = eq750.rect;
                ui.painter().text(
                    pos2(rect.center().x, rect.max.y + 30.0),
                    Align2::CENTER_BOTTOM,
                    "750 hz",
                    FontId::proportional(12.0),
                    Color32::WHITE
                );
            
                let eq2200 = ui.add(slider(&mut state.local_params.post_eq_2200));
                if eq2200.changed() { state.shared_params.set_2200hz(state.local_params.post_eq_2200) }
                let rect = eq2200.rect;
                ui.painter().text(
                    pos2(rect.center().x, rect.max.y + 30.0),
                    Align2::CENTER_BOTTOM,
                    "2200 hz",
                    FontId::proportional(12.0),
                    Color32::WHITE
                );
            
                let eq6600 = ui.add(slider(&mut state.local_params.post_eq_6600));
                if eq6600.changed() { state.shared_params.set_6600hz(state.local_params.post_eq_6600) }
                let rect = eq6600.rect;
                ui.painter().text(
                    pos2(rect.center().x, rect.max.y + 30.0),
                    Align2::CENTER_BOTTOM,
                    "6600 hz",
                    FontId::proportional(12.0),
                    Color32::WHITE
                );

                ui.painter().hline(
                    eq80.rect.min.x - 4.0..=eq6600.rect.max.x + 4.0,
                    eq80.rect.center().y,
                    Stroke::new(0.5, Color32::from_rgb(0xd5, 0xc4, 0xa1))
                );

                ui.painter().hline(
                    eq80.rect.min.x + 20.0..=eq6600.rect.max.x - 20.0,
                    eq80.rect.min.y + 10.0,
                    Stroke::new(0.5, Color32::from_rgb(0xd5, 0xc4, 0xa1))
                );

                ui.painter().hline(
                    eq80.rect.min.x + 20.0..=eq6600.rect.max.x - 20.0,
                    eq80.rect.max.y - 10.0,
                    Stroke::new(0.5, Color32::from_rgb(0xd5, 0xc4, 0xa1))
                );
            })
        });
}

#[inline]
fn slider<'a>(value: &'a mut f32) -> Slider<'a> {
    Slider::new(value, 0.0..=1.0)
        .vertical()
        .show_value(false)
        .handle_shape(HandleShape::Rect { aspect_ratio: 1.0 })
        // .text(hz)
}

#[inline]
fn toggle_ui(ui: &mut Ui, on: &mut bool, label: &str) -> Response {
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
        let how_on = ui.ctx().animate_bool_responsive(response.id, *on);
        let visuals = ui.style().interact_selectable(&response, *on);
        let rect = rect.expand(visuals.expansion);
        let radius = 0.5 * rect.height();
        ui.painter().rect(
            rect,
            radius,
            visuals.bg_fill,
            visuals.bg_stroke,
            StrokeKind::Inside,
        );
        let circle_x = lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
        let center = pos2(circle_x, rect.center().y);
        ui.painter().circle(center, 0.75 * radius, visuals.bg_fill, visuals.fg_stroke);
        ui.painter().text(
            Vec2::new(rect.center().x, rect.max.y + 30.0).to_pos2(),
            Align2::CENTER_BOTTOM,
            label,
            FontId::proportional(12.0),
            Color32::WHITE,
        );
    }

    response
}

fn toggle<'a>(active: &'a mut bool, label: &'a str) -> impl Widget + 'a {
    move |ui: &mut Ui| toggle_ui(ui, active, label)
}
