use clack_extensions::gui::Window;
use iced_baseview::{IcedBaseviewSettings, PollSubNotifier, Program, Theme, Renderer, Task};
use iced_baseview::shell::window::WindowHandle;
use iced_baseview::baseview::{WindowOpenOptions, WindowScalePolicy, Size};
use iced_baseview::core::Element;

use crate::params::{PluginSharedParams, LocalParams};

pub const TITLE: &'static str = "Mocca";
pub const WIDTH: f64 = 1080.0;
pub const HEIGHT: f64 = 300.0;

#[derive(Clone, Debug)]
pub enum Message {
    Gain1(f32),
    Master1(f32),
    Treble1(f32),
    Middle1(f32),
    Bass1(f32),
    PostEQSelect1(f32),
    Bright1(bool),
    TrebleShift1(bool),
    BassShift1(bool),
    Gain2(f32),
    Master2(f32),
    Treble2(f32),
    Middle2(f32),
    Bass2(f32),
    PostEQSelect2(f32),
    Bright2(bool),
    TrebleShift2(bool),
    BassShift2(bool),
    Gain3(f32),
    Master3(f32),
    Treble3(f32),
    Middle3(f32),
    Bass3(f32),
    PostEQSelect3(f32),
    Bright3(bool),
    TrebleShift3(bool),
    BassShift3(bool),
    PostEQActiveA(bool),
    PostEQ80A(f32),
    PostEQ240A(f32),
    PostEQ750A(f32),
    PostEQ2200A(f32),
    PostEQ6600A(f32),
    PostEQActiveB(bool),
    PostEQ80B(f32),
    PostEQ240B(f32),
    PostEQ750B(f32),
    PostEQ2200B(f32),
    PostEQ6600B(f32),
    ChannelSelect(f32),
    Output(f32),
}

pub struct PluginEditor {
    pub handle: WindowHandle<Message>
}

impl PluginEditor {
    pub fn new(parent: &Window, shared_params: &PluginSharedParams, notifier: &PollSubNotifier) -> Self {
        let settings = IcedBaseviewSettings {
            window: WindowOpenOptions {
                title: TITLE.to_owned(),
                size: Size::new(WIDTH, HEIGHT),
                scale: WindowScalePolicy::SystemScaleFactor,
            },
            ignore_non_modifier_keys: false,
            always_redraw: false,
        };
        let shared_params = shared_params.clone();
        let handle = iced_baseview::open_parented(
            parent,
            settings,
            notifier.clone(),
            || PluginGui::new(shared_params)
        );
        PluginEditor {
            handle
        }
    }
}

pub struct PluginGui {
    shared_params: PluginSharedParams
}

impl PluginGui {
    pub fn new(shared_params: PluginSharedParams) -> Self {
        Self { shared_params }
    }
}

impl Program for PluginGui {
    type State = LocalParams;

    type Message = Message;

    type Theme = Theme;

    type Renderer = Renderer;

    type Executor = iced_baseview::executor::Default;

    fn name() -> &'static str {
        TITLE
    }

    fn settings(&self) -> iced_baseview::Settings {
        iced_baseview::Settings {
            id: Some(TITLE.to_owned()),
            fonts: vec![],
            default_font: iced_baseview::Font {
                family: iced_baseview::font::Family::SansSerif,
                weight: iced_baseview::font::Weight::Normal,
                stretch: iced_baseview::font::Stretch::Normal,
                style: iced_baseview::font::Style::Normal,
            },
            default_text_size: iced_baseview::Pixels(12.0),
            antialiasing: true,
            vsync: true,
        }
    }

    fn window(&self) -> Option<iced_baseview::core::window::Settings> {
        None
    }

    fn boot(&self) -> (Self::State, Task<Self::Message>) {
        (LocalParams::from_shared_params(&self.shared_params.inner), Task::none())
    }

    fn update(
        &self,
        state: &mut Self::State,
        message: Self::Message,
    ) -> Task<Self::Message> {
        match message {
            Message::Gain1(value) => {
                state.channel1.gain = value;
                self.shared_params.inner.set_gain1(value);
            },
            Message::Master1(value) => {
                state.channel1.master = value;
                self.shared_params.inner.set_master1(value);
            },
            Message::Treble1(value) => {
                state.channel1.treble = value;
                self.shared_params.inner.set_treble1(value);
            },
            Message::Middle1(value) => {
                state.channel1.middle = value;
                self.shared_params.inner.set_middle1(value);
            },
            Message::Bass1(value) => {
                state.channel1.bass = value;
                self.shared_params.inner.set_bass1(value);
            },
            Message::PostEQSelect1(value) => {
                state.channel1.post_eq = value.into();
                self.shared_params.inner.select_post_eq1(value);
            },
            Message::Bright1(active) => {
                state.channel1.bright = active;
                self.shared_params.inner.toggle_bright1(active);
            },
            Message::TrebleShift1(active) => {
                state.channel1.treble_shift = active;
                self.shared_params.inner.toggle_treble_shift1(active);
            },
            Message::BassShift1(active) => {
                state.channel1.bass_shift = active;
                self.shared_params.inner.toggle_bass_shift1(active);
            },
            Message::Gain2(value) => {
                state.channel2.gain = value;
                self.shared_params.inner.set_gain2(value);
            },
            Message::Master2(value) => {
                state.channel2.master = value;
                self.shared_params.inner.set_master2(value);
            },
            Message::Treble2(value) => {
                state.channel2.treble = value;
                self.shared_params.inner.set_treble2(value);
            },
            Message::Middle2(value) => {
                state.channel2.middle = value;
                self.shared_params.inner.set_middle2(value);
            },
            Message::Bass2(value) => {
                state.channel2.bass = value;
                self.shared_params.inner.set_bass2(value);
            },
            Message::PostEQSelect2(value) => {
                state.channel2.post_eq = value.into();
                self.shared_params.inner.select_post_eq2(value);
            },
            Message::Bright2(active) => {
                state.channel2.bright = active;
                self.shared_params.inner.toggle_bright2(active);
            },
            Message::TrebleShift2(active) => {
                state.channel2.treble_shift = active;
                self.shared_params.inner.toggle_treble_shift2(active);
            },
            Message::BassShift2(active) => {
                state.channel2.bass_shift = active;
                self.shared_params.inner.toggle_bass_shift2(active);
            },
            Message::Gain3(value) => {
                state.channel3.gain = value;
                self.shared_params.inner.set_gain3(value);
            },
            Message::Master3(value) => {
                state.channel3.master = value;
                self.shared_params.inner.set_master3(value);
            },
            Message::Treble3(value) => {
                state.channel3.treble = value;
                self.shared_params.inner.set_treble3(value);
            },
            Message::Middle3(value) => {
                state.channel3.middle = value;
                self.shared_params.inner.set_middle3(value);
            },
            Message::Bass3(value) => {
                state.channel3.bass = value;
                self.shared_params.inner.set_bass3(value);
            },
            Message::PostEQSelect3(value) => {
                state.channel3.post_eq = value.into();
                self.shared_params.inner.select_post_eq3(value);
            },
            Message::Bright3(active) => {
                state.channel3.bright = active;
                self.shared_params.inner.toggle_bright3(active);
            },
            Message::TrebleShift3(active) => {
                state.channel3.treble_shift = active;
                self.shared_params.inner.toggle_treble_shift3(active);
            },
            Message::BassShift3(active) => {
                state.channel3.bass_shift = active;
                self.shared_params.inner.toggle_bass_shift3(active);
            },
            Message::PostEQActiveA(active) => {
                state.eq1.active = active;
                self.shared_params.inner.toggle_post_eq1(active);
            },
            Message::PostEQ80A(value) => {
                state.eq1.eq_80 = value;
                self.shared_params.inner.set_80a(value);
            },
            Message::PostEQ240A(value) => {
                state.eq1.eq_240 = value;
                self.shared_params.inner.set_240a(value);
            },
            Message::PostEQ750A(value) => {
                state.eq1.eq_750 = value;
                self.shared_params.inner.set_750a(value);
            },
            Message::PostEQ2200A(value) => {
                state.eq1.eq_2200 = value;
                self.shared_params.inner.set_2200a(value);
            },
            Message::PostEQ6600A(value) => {
                state.eq1.eq_6600 = value;
                self.shared_params.inner.set_6600a(value);
            },
            Message::PostEQActiveB(active) => {
                state.eq2.active = active;
                self.shared_params.inner.toggle_post_eq2(active);
            },
            Message::PostEQ80B(value) => {
                state.eq2.eq_80 = value;
                self.shared_params.inner.set_80b(value);
            },
            Message::PostEQ240B(value) => {
                state.eq2.eq_240 = value;
                self.shared_params.inner.set_240b(value);
            },
            Message::PostEQ750B(value) => {
                state.eq2.eq_750 = value;
                self.shared_params.inner.set_750b(value);
            },
            Message::PostEQ2200B(value) => {
                state.eq2.eq_2200 = value;
                self.shared_params.inner.set_2200b(value);
            },
            Message::PostEQ6600B(value) => {
                state.eq2.eq_6600 = value;
                self.shared_params.inner.set_6600b(value);
            },
            Message::ChannelSelect(value) => {
                state.channel = value.into();
                self.shared_params.inner.set_channel(value);
            },
            Message::Output(value) => {
                state.output = value;
                self.shared_params.inner.set_output(value);
            },
        }

        Task::none()
    }

    fn view<'a>(
        &self,
        state: &'a Self::State,
        _window: iced_baseview::core::window::Id,
    ) -> Element<'a, Self::Message, Self::Theme, Self::Renderer> {
        use iced_baseview::widget::*;

        row![
            vertical_slider(0.0..=1.0, state.eq1.eq_80, Message::PostEQ80A),
            vertical_slider(0.0..=1.0, state.eq1.eq_240, Message::PostEQ240A),
            vertical_slider(0.0..=1.0, state.eq1.eq_750, Message::PostEQ750A),
            vertical_slider(0.0..=1.0, state.eq1.eq_2200, Message::PostEQ2200A),
            vertical_slider(0.0..=1.0, state.eq1.eq_6600, Message::PostEQ6600A),
        ].into()
    }
}
