use std::sync::Arc;

use iced_baseview::baseview::{WindowOpenOptions, WindowScalePolicy, Size};
use iced_baseview::shell::window::WindowHandle;
use iced_baseview::{Task, Theme, Renderer};
use iced_baseview::widget;
use iced_baseview::{PollSubNotifier, IcedBaseviewSettings, Element, open_parented};
use iced_baseview::core::window::{Settings, Id};
use clack_extensions::gui::Window;

use crate::params::*;

pub const WIDTH: f64 = 800.0;
pub const HEIGHT: f64 = 400.0;
pub const TITLE: &'static str = "mk2cp";

#[derive(Debug, Clone, Copy)]
pub enum Message {
    Volume1(f32),
    Treble(f32),
    Bass(f32),
    Middle(f32),
    Master1(f32),
    LeadDrive(f32),
    LeadMaster(f32),
    BassShift(bool),
    TrebleShift(bool),
    RhythmBright(bool),
    LeadBright(bool),
    Deep(bool),
    Lead(bool),
    PostEq(bool),
    PostEq80(f32),
    PostEq240(f32),
    PostEq750(f32),
    PostEq2200(f32),
    PostEq6600(f32),
}

pub struct IcedGUI {
    pub handle: WindowHandle<Message>,
}

impl IcedGUI {
    pub fn new(parent: &Window<'_>, state: &Mk2cpSharedParams, notifier: &PollSubNotifier) -> Self {
        let settings = IcedBaseviewSettings {
            window: WindowOpenOptions {
                title: TITLE.to_owned(),
                size: Size::new(WIDTH, HEIGHT),
                scale: WindowScalePolicy::SystemScaleFactor,
            },
            ignore_non_modifier_keys: false,
            always_redraw: false,
        };

        let params = Arc::clone(&state.params);

        let handle = open_parented(
            parent,
            settings,
            notifier.clone(),
            || EditorApp::new(params)
        );

        Self {
            handle
        }
    }
}

#[derive(Clone)]
pub struct AppState {
    pub local_params: LocalParams,
    pub shared_params: Arc<SharedParams>,
}

impl AppState {
    pub fn new(shared: Arc<SharedParams>) -> Self {
        Self {
            local_params: LocalParams::from_shared_params(&shared),
            shared_params: shared,
        }
    }
}

pub struct EditorApp {
    pub shared: Arc<SharedParams>,
}

impl EditorApp {
    fn new(shared: Arc<SharedParams>) -> Self {
        Self { shared }
    }
}

impl iced_baseview::Program for EditorApp {
    type State = LocalParams;

    type Message = Message;

    type Theme = Theme;

    type Renderer = Renderer;

    type Executor = iced_baseview::executor::Default;

    fn name() -> &'static str {
        &TITLE
    }

    fn settings(&self) -> iced_baseview::Settings {
        iced_baseview::Settings {
            id: Some(TITLE.to_owned()),
            ..Default::default()
        }
    }

    fn theme(
        &self,
        _state: &Self::State,
        _window: Id,
    ) -> Option<Self::Theme> {
        Some(Theme::GruvboxDark)
    }

    fn window(&self) -> Option<Settings> {
        let w = Settings::default();

        Some(w)
    }

    fn boot(&self) -> (Self::State, iced_baseview::Task<Self::Message>) {
        (LocalParams::from_shared_params(&self.shared), iced_baseview::Task::none())
    }

    fn update(
        &self,
        state: &mut Self::State,
        message: Self::Message,
    ) -> iced_baseview::Task<Self::Message> {
        match message {
            Message::Volume1(value) => { state.volume1 = value; self.shared.set_volume1(value) }
            Message::Treble(value) => { state.treble = value; self.shared.set_treble(value) }
            Message::Bass(value) => { state.bass = value; self.shared.set_bass(value) }
            Message::Middle(value) => { state.middle = value; self.shared.set_middle(value) }
            Message::Master1(value) => { state.master = value; self.shared.set_master(value) }
            Message::LeadDrive(value) => { state.lead_drive = value; self.shared.set_lead_drive(value) }
            Message::LeadMaster(value) => { state.lead_master = value; self.shared.set_lead_master(value) }
            Message::BassShift(active) => { state.bass_shift = active; self.shared.toggle_bass_shift(active) }
            Message::TrebleShift(active) => { state.treble_shift = active; self.shared.toggle_treble_shift(active) }
            Message::RhythmBright(active) => { state.rhythm_bright = active; self.shared.toggle_rhythm_bright(active) }
            Message::LeadBright(active) => { state.lead_bright = active; self.shared.toggle_lead_bright(active) }
            Message::Deep(active) => { state.deep = active; self.shared.toggle_deep(active) }
            Message::Lead(active) => { state.lead = active; self.shared.toggle_lead(active) }
            Message::PostEq(active) => { state.post_eq = active; self.shared.toggle_post_eq(active) }
            Message::PostEq80(value) => { state.post_eq_80 = value; self.shared.set_80hz(value) }
            Message::PostEq240(value) => { state.post_eq_240 = value; self.shared.set_240hz(value) }
            Message::PostEq750(value) => { state.post_eq_750 = value; self.shared.set_750hz(value) }
            Message::PostEq2200(value) => { state.post_eq_2200 = value; self.shared.set_2200hz(value) }
            Message::PostEq6600(value) => { state.post_eq_6600 = value; self.shared.set_6600hz(value) }
        }

        iced_baseview::Task::none()
    }

    fn view<'a>(
        &self,
        state: &'a Self::State,
        _window: Id,
    ) -> Element<'a, Self::Message, Self::Theme, Self::Renderer> {
        let volume1 = widget::slider(0.0..=10.0, state.volume1, Message::Volume1);
        widget::row![
            volume1
        ].into()
    }
}
