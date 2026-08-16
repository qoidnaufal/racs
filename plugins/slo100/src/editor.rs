use std::sync::Arc;
use std::sync::mpsc::channel;

use egui_baseview::baseview::{Size, WindowHandle, WindowOpenOptions, WindowScalePolicy};
use egui_baseview::{EguiWindow, Queue};
use egui::*;
use clack_extensions::gui::Window;

use sampler::OversamplingMode;
use mna::components::triode::TriodeModel;

use gui::colors::*;
use gui::knob::knob;
use gui::toggle::{toggle, LabelPosition};

use crate::params::*;

pub(crate) const WIDTH: f64 = 960.0;
pub(crate) const HEIGHT: f64 = 300.0;
pub(crate) const TITLE: &'static str = "slo100";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Od,
    Crunch,
    Clean,
}

struct AppState {
    local_params: GUIParams,
    shared_params: Arc<AtomicParams>,
    mode: Mode,
}

unsafe impl Send for AppState {}

impl AppState {
    fn new(shared: &Arc<AtomicParams>) -> Self {
        let local_params = GUIParams::from_atomic_params(shared);
        let mode = if local_params.od {
            Mode::Od
        } else if local_params.crunch {
            Mode::Crunch
        } else { Mode::Clean };
        Self {
            local_params,
            shared_params: Arc::clone(&shared),
            mode,
        }
    }
}

pub struct PreampGUI {
    pub handle: WindowHandle,
    pub cx: Context,
}

impl PreampGUI {
    pub(crate) fn new(parent: &Window<'_>, state: &SharedParams) -> Self {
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
            AppState::new(&state.inner),
            move |cx, _, _| tx.send(cx.clone()).unwrap(),
            |ui, queue, state| update(ui, queue, state)
        );

        let cx = rx.recv().unwrap();

        Self {
            handle,
            cx,
        }
    }

    pub(crate) fn request_redraw(&self) {
        self.cx.request_repaint();
    }
}

fn update(ui: &mut egui::Ui, _queue: &mut Queue, state: &mut AppState) {
    state.local_params = GUIParams::from_atomic_params(&state.shared_params);

    CentralPanel::default().show_inside(ui, |ui| {
        ui.set_width(WIDTH as _);
        ui.set_height(HEIGHT as _);

        ui.vertical_centered(|ui| {
            list_selector(ui, state);
            ui.horizontal(|ui| {
                switches(ui, state);
                knob_controls(ui, state);
            });
        })
    });
}

macro_rules! switch {
    ($param:ident, $update:ident, $label:literal, $ui:ident, $state:ident, $dirty:ident) => {
        let response = $ui.add(toggle(
            &mut $state.local_params.$param,
            $label,
            LabelPosition::Right,
            ORANGE,
            RED1
        ));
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
        .inner_margin(Margin::symmetric(10, 10))
        .fill(BG)
        .stroke(Stroke::new(2f32, FG2))
        .show(ui, |ui| {
            let layout = Layout::top_down(Align::Min);
            let mut style = Style::default();
            style.spacing.item_spacing = vec2(0.0, 8.0);

            let builder = UiBuilder::new().layout(layout).style(style);
            ui.scope_builder(builder, |ui| {
                ui.set_height(100.0);
                ui.set_width(100.0);

                let mut dirty = false;

                let prev_mode = state.mode;
                ui.visuals_mut().widgets.inactive.bg_fill = RED1;
                ui.radio_value(&mut state.mode, Mode::Od, "Od");
                ui.visuals_mut().widgets.inactive.bg_fill = ORANGE;
                ui.radio_value(&mut state.mode, Mode::Crunch, "Crunch");
                ui.visuals_mut().widgets.inactive.bg_fill = GREEN;
                ui.radio_value(&mut state.mode, Mode::Clean, "Clean");
                let new_mode = state.mode;

                state.local_params.od = new_mode == Mode::Od;
                state.local_params.crunch = new_mode == Mode::Crunch && new_mode != Mode::Clean;

                if new_mode != prev_mode {
                    state.shared_params.toggle_overdrive(state.local_params.od);
                    state.shared_params.toggle_crunch(state.local_params.crunch);
                    dirty = true;
                }

                switch!(bright, toggle_bright, "Bright", ui, state, dirty);

                if dirty { state.shared_params.set_dirty() }
            })
        });
}

macro_rules! create_knob {
    ($param:ident, $update:ident, $label:literal, $ui:ident, $state:ident, $dirty:ident, $color:ident) => {
        let response = $ui.add(knob(&mut $state.local_params.$param, $label, $color));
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

                create_knob!(gain1, set_gain1, "Gain1", ui, state, dirty, GREEN);
                create_knob!(gain2, set_gain2, "Gain2", ui, state, dirty, RED1);
                create_knob!(bass, set_bass, "Bass", ui, state, dirty, FG1);
                create_knob!(mid, set_mid, "Middle", ui, state, dirty, FG1);
                create_knob!(treble, set_treble, "Treble", ui, state, dirty, FG1);
                create_knob!(master1, set_master1, "Master1", ui, state, dirty, GREEN);
                create_knob!(master2, set_master2, "Master2", ui, state, dirty, RED1);
                create_knob!(presence, set_presence, "Presence", ui, state, dirty, FG1);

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
                ui.selectable_value(&mut $state.local_params.$tube, TriodeModel::Rsd1, "Hard");
                ui.selectable_value(&mut $state.local_params.$tube, TriodeModel::Rsd2, "Medium");
                ui.selectable_value(&mut $state.local_params.$tube, TriodeModel::Ehx, "Soft");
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
        ComboBox::from_label("Oversampling")
            .selected_text(state.local_params.oversampling.to_string())
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut state.local_params.oversampling, OversamplingMode::None, "x1");
                ui.selectable_value(&mut state.local_params.oversampling, OversamplingMode::X2, "x2");
                ui.selectable_value(&mut state.local_params.oversampling, OversamplingMode::X4, "x4");
            });
        if before != state.local_params.oversampling {
            state.shared_params.set_oversampling(state.local_params.oversampling.factor() as f32);
            dirty = true;
        }
        select_tube!(ui, state, v1b, set_v1b, dirty, "V1B");
        select_tube!(ui, state, v1a, set_v1a, dirty, "V1A");
        select_tube!(ui, state, v2a, set_v2a, dirty, "V2A");
        select_tube!(ui, state, v2b, set_v2b, dirty, "V2B");

        if dirty { state.shared_params.set_dirty() }
    });
}
