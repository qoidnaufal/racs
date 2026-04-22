use std::sync::Arc;

use iced_baseview::baseview::{WindowOpenOptions, WindowScalePolicy, Size};
use iced_baseview::shell::window::WindowHandle;
use iced_baseview::widget::Column;
use iced_baseview::{PollSubNotifier, IcedBaseviewSettings, Element, open_parented};
use clack_extensions::gui::Window;

use crate::params::*;

pub const WIDTH: f64 = 800.0;
pub const HEIGHT: f64 = 400.0;
pub const TITLE: &'static str = "mk2cp";

#[derive(Debug, Clone, Copy)]
pub enum Message {
    Volume1Changed(f32),
}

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

pub struct SendWindowHandle(iced_baseview::shell::window::WindowHandle<Message>);

unsafe impl Send for SendWindowHandle {}

pub struct IcedGUI {
    handle: WindowHandle<Message>,
}

impl IcedGUI {
    pub fn new(parent: Window<'_>, state: &Mk2cpSharedParams) -> Self {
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
            &parent,
            settings,
            PollSubNotifier::new(),
            || EditorApp::new(params)
        );

        Self {
            handle
        }
    }
}

pub struct EditorApp {
    shared_params: Arc<SharedParams>,
}

impl EditorApp {
    fn new(shared_params: Arc<SharedParams>) -> Self {
        Self {
            shared_params: shared_params,
        }
    }
}

impl iced_baseview::Program for EditorApp {
    type State = AppState;

    type Message = Message;

    type Theme = iced_baseview::Theme;

    type Renderer = iced_baseview::Renderer;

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
        _window: iced_baseview::core::window::Id,
    ) -> Option<Self::Theme> {
        Some(iced_baseview::Theme::GruvboxDark)
    }

    fn window(&self) -> Option<iced_baseview::core::window::Settings> {
        let w = iced_baseview::core::window::Settings::default();

        Some(w)
    }

    fn boot(&self) -> (Self::State, iced_baseview::Task<Self::Message>) {
        (AppState::new(&self.shared_params), iced_baseview::Task::none())
    }

    fn update(
        &self,
        state: &mut Self::State,
        message: Self::Message,
    ) -> iced_baseview::Task<Self::Message> {
        todo!()
    }

    fn view<'a>(
        &self,
        state: &'a Self::State,
        window: iced_baseview::core::window::Id,
    ) -> iced_baseview::core::Element<'a, Self::Message, Self::Theme, Self::Renderer> {
        iced_baseview::widget::column!["abc"].into()
    }
}
