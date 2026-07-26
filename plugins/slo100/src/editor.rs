use std::sync::Arc;
use std::sync::mpsc::channel;

use egui_baseview::baseview::{Size, WindowHandle, WindowOpenOptions, WindowScalePolicy};
use egui::style::HandleShape;
use egui_baseview::{EguiWindow, Queue};
use egui::*;
use clack_extensions::gui::Window;

use sampler::OversamplingMode;
use mna::components::triode::TriodeModel;

use gui::colors::*;
use gui::knob::knob;
use gui::toggle::toggle;

use crate::params::*;

pub(crate) const WIDTH: f64 = 1080.0;
pub(crate) const HEIGHT: f64 = 300.0;
pub(crate) const TITLE: &'static str = "slo100";

struct AppState {
    local_params: GUIParams,
    shared_params: Arc<AtomicParams>,
}

unsafe impl Send for AppState {}

impl AppState {
    fn new(shared: &Arc<AtomicParams>) -> Self {
        Self {
            local_params: GUIParams::from_atomic_params(shared),
            shared_params: Arc::clone(&shared),
        }
    }
}

pub(crate) struct PreampGUI {
    handle: WindowHandle,
    cx: Context,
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

fn update(ui: &mut egui::Ui, _queue: &mut Queue, state: &mut AppState) {}
