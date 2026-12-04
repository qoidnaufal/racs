use std::sync::Arc;
use std::sync::mpsc::channel;

use egui_baseview::baseview::{Size, WindowHandle, WindowOpenOptions, WindowScalePolicy};
use egui_baseview::{EguiWindow, Queue};
use egui::*;
use clack_extensions::gui::Window;

use gui::colors::*;
use gui::knob::knob;

use crate::params::{AdsrSharedParams, Envelope, SharedParams};

pub const WIDTH: f64 = 400.0;
pub const HEIGHT: f64 = 400.0;
pub const TITLE: &'static str = "mk2cp";

pub struct AppState {
    pub envelope: Envelope,
    pub shared_params: Arc<SharedParams>,
}

unsafe impl Send for AppState {}

impl AppState {
    pub fn new(shared: &Arc<SharedParams>) -> Self {
        Self {
            envelope: Envelope::from_shared_params(shared),
            shared_params: Arc::clone(shared),
        }
    }
}

pub struct AdsrGUI {
    pub handle: WindowHandle,
    pub cx: Context,
}

impl AdsrGUI {
    pub fn new(parent: &Window<'_>, state: &AdsrSharedParams) -> Self {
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

macro_rules! create_knob {
    ($param:ident, $update:ident, $label:literal, $ui:ident, $state:ident, $dirty:ident) => {
        let response = $ui.add(knob(&mut $state.envelope.$param, $label, ORANGE));
        if response.changed() {
            $state.shared_params.$update($state.envelope.$param);
            $dirty = true;
        }
    };
}

fn update(ui: &mut egui::Ui, _queue: &mut Queue, state: &mut AppState) {
    state.envelope = Envelope::from_shared_params(&state.shared_params);

    CentralPanel::default().show_inside(ui, |ui| {
        ui.set_width(WIDTH as _);
        ui.set_height(HEIGHT as _);

        ui.vertical_centered(|ui| {
            ui.horizontal(|ui| {
                knobs(ui, state);
            });
        });
    });
}

fn knobs(ui: &mut Ui, state: &mut AppState) {
    let layout = Layout::top_down(Align::Min);
    let builder = UiBuilder::new().layout(layout);
    ui.scope_builder(builder, |ui| {
        attack_decay(ui, state);
        sustain_release(ui, state);
    });
}

fn attack_decay(ui: &mut Ui, state: &mut AppState) {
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

                create_knob!(attack, set_attack, "Attack", ui, state, dirty);
                create_knob!(decay, set_decay, "Decay", ui, state, dirty);

                if dirty { state.shared_params.set_dirty() }
            })
        });
}

fn sustain_release(ui: &mut Ui, state: &mut AppState) {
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

                create_knob!(sustain, set_sustain, "Sustain", ui, state, dirty);
                create_knob!(release, set_release, "Release", ui, state, dirty);

                if dirty { state.shared_params.set_dirty() }
            })
        });
}
