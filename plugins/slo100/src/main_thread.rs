use std::fmt::Write as _;
use std::io::Read;
use std::io::Write;

use clack_extensions::audio_ports::*;
use clack_extensions::gui::*;
use clack_extensions::params::*;
use clack_extensions::state::PluginStateImpl;
use clack_plugin::prelude::*;
use clack_plugin::stream::*;
use clack_plugin::utils::ClapId;

use crate::params::*;
use crate::editor::*;

pub struct Slo100MainThread<'a> {
    pub(crate) params: GUIParams,
    pub(crate) shared: &'a SharedParams,
    pub(crate) gui: Option<PreampGUI>,
}

impl<'a> PluginMainThread<'a, SharedParams> for Slo100MainThread<'a> {
    fn on_main_thread(&mut self) {
        if let Some(gui) = &self.gui {
            gui.request_redraw();
        }
    }
}

impl PluginAudioPortsImpl for Slo100MainThread<'_> {
    fn count(&mut self, _is_input: bool) -> u32 {
        1
    }

    fn get(&mut self, index: u32, is_input: bool, writer: &mut AudioPortInfoWriter) {
        if index != 0 { return }
        if is_input {
            writer.set(&AudioPortInfo {
                id: ClapId::new(1),
                name: b"InputPort",
                channel_count: 2,
                flags: AudioPortFlags::IS_MAIN,
                port_type: Some(AudioPortType::STEREO),
                in_place_pair: None,
            })
        } else {
            writer.set(&AudioPortInfo {
                id: ClapId::new(1),
                name: b"OutputPort",
                channel_count: 2,
                flags: AudioPortFlags::IS_MAIN,
                port_type: Some(AudioPortType::STEREO),
                in_place_pair: None,
            })
        }
    }
}

impl<'a> PluginGuiImpl for Slo100MainThread<'a> {
    fn is_api_supported(&mut self, configuration: GuiConfiguration) -> bool {
        configuration.api_type == GuiApiType::default_for_current_platform()
            .expect("Unsupported platform") && !configuration.is_floating
    }

    fn get_preferred_api(&mut self) -> Option<GuiConfiguration<'_>> {
        Some(GuiConfiguration {
            api_type: GuiApiType::default_for_current_platform().expect("Unsupported platform"),
            is_floating: false,
        })
    }

    fn create(&mut self, configuration: GuiConfiguration) -> Result<(), PluginError> {
        if configuration.is_floating {
            return Err(PluginError::Message(
                "Invalid GUI configuration: this plugin does not support floating mode",
            ));
        }

        let supported_type = GuiApiType::default_for_current_platform().expect("Unsupported platform");

        if configuration.api_type != supported_type {
            return Err(PluginError::Message(
                "Invalid GUI configuration: unsupported API type",
            ));
        }

        Ok(())
    }

    fn destroy(&mut self) {
        let _ = self.gui.take();
    }

    fn set_scale(&mut self, _scale: f64) -> Result<(), PluginError> {
        Ok(())
    }

    fn get_size(&mut self) -> Option<GuiSize> {
        Some(GuiSize {
            width: WIDTH as u32,
            height: HEIGHT as u32,
        })
    }

    fn set_size(&mut self, _size: GuiSize) -> Result<(), PluginError> {
        Ok(())
    }

    fn set_parent(&mut self, window: Window) -> Result<(), PluginError> {
        self.gui = Some(PreampGUI::new(&window, &self.shared));
        Ok(())
    }

    fn set_transient(&mut self, _window: Window) -> Result<(), PluginError> {
        Ok(())
    }

    fn show(&mut self) -> Result<(), PluginError> {
        if let Some(gui) = &self.gui && gui.handle.is_open() {
            gui.request_redraw();
        }

        Ok(())
    }

    fn hide(&mut self) -> Result<(), PluginError> {
        if let Some(gui) = self.gui.as_mut() && gui.handle.is_open() {
            gui.handle.close();
            // gui.request_redraw();
        }

        Ok(())
    }
}

macro_rules! write_params {
    ($output:ident, $($param:expr),* $(,)?) => {
        $($output.write_all(&$param.to_le_bytes())?;)*
    };
}

macro_rules! read_params {
    ($input:ident, $buf:ident, $($param:expr $(=> $val:literal)? $(=> $into:ident)?),* $(,)?) => {
        $(
            $input.read_exact(&mut $buf)?;
            $param = f32::from_le_bytes($buf) $(== $val)? $(.$into())?;
        )*
    };
}

impl PluginStateImpl for Slo100MainThread<'_> {
    fn save(&mut self, output: &mut OutputStream) -> Result<(), PluginError> {
        self.params.fetch_updates(&self.shared.inner);

        write_params!(
            output,
            self.params.gain1,
            self.params.gain2,
            self.params.bass,
            self.params.mid,
            self.params.treble,
            self.params.master1,
            self.params.master2,
            self.params.presence,
            f32::from(self.params.oversampling),
            f32::from(self.params.v1b),
            f32::from(self.params.v1a),
            f32::from(self.params.v2a),
            f32::from(self.params.v2b),
            // f32::from(self.params.v3b),
            // f32::from(self.params.v3a),
            // f32::from(self.params.v4b),
            // f32::from(self.params.v4a),
            self.params.od as u8 as f32,
            self.params.crunch as u8 as f32,
            self.params.bright as u8 as f32,
        );

        Ok(())
    }

    fn load(&mut self, input: &mut InputStream) -> Result<(), PluginError> {
        let mut buf = [0u8; 4];
        read_params!(
            input,
            buf,
            self.params.gain1,
            self.params.gain2,
            self.params.bass,
            self.params.mid,
            self.params.treble,
            self.params.master1,
            self.params.master2,
            self.params.presence,
            self.params.oversampling => into,
            self.params.v1b => into,
            self.params.v1a => into,
            self.params.v2a => into,
            self.params.v2b => into,
            // self.params.v3b => into,
            // self.params.v3a => into,
            // self.params.v4b => into,
            // self.params.v4a => into,
            self.params.od => 1.0,
            self.params.crunch => 1.0,
            self.params.bright => 1.0,
        );

        self.params.push_updates(&self.shared.inner);

        Ok(())
    }
}

macro_rules! param_info {
    ($id:ident, $name:expr, $default:expr) => {
       &ParamInfo {
            id: Params::$id.id(),
            flags: ParamInfoFlags::IS_AUTOMATABLE,
            cookie: Default::default(),
            name: $name,
            module: b"",
            min_value: 0.0,
            max_value: 1.0,
            default_value: $default,
       } 
    };
}

macro_rules! tube_info {
    ($id:ident, $name:expr) => {
       &ParamInfo {
            id: Params::$id.id(),
            flags: ParamInfoFlags::IS_AUTOMATABLE,
            cookie: Default::default(),
            name: $name,
            module: b"",
            min_value: 0.0,
            max_value: 2.0,
            default_value: 0.0,
       } 
    };
}

impl PluginMainThreadParams for Slo100MainThread<'_> {
    fn count(&mut self) -> u32 {
        16
    }

    fn get_info(&mut self, param_index: u32, info: &mut ParamInfoWriter) {
        match param_index {
            0 => info.set(param_info!(Gain1, b"Gain1", 0.5)),
            1 => info.set(param_info!(Gain2, b"Gain2", 0.5)),
            2 => info.set(param_info!(Bass, b"Bass", 0.5)),
            3 => info.set(param_info!(Mid, b"Middle", 0.5)),
            4 => info.set(param_info!(Treble, b"Treble", 0.5)),
            5 => info.set(param_info!(Master1, b"Master1", 0.5)),
            6 => info.set(param_info!(Master2, b"Master2", 0.5)),
            7 => info.set(param_info!(Presence, b"Presence", 0.5)),
            8 => info.set(&ParamInfo {
                id: Params::Oversampling.id(),
                flags: ParamInfoFlags::IS_AUTOMATABLE,
                cookie: Default::default(),
                name: b"Oversampling",
                module: b"",
                min_value: 0.0,
                max_value: 4.0,
                default_value: 0.0,
            }),
            9 => info.set(tube_info!(TubeV1B, b"v1b")),
            10 => info.set(tube_info!(TubeV1A, b"v1a")),
            11 => info.set(tube_info!(TubeV2A, b"v2a")),
            12 => info.set(tube_info!(TubeV2B, b"v2b")),
            // 13 => info.set(tube_info!(TubeV3B, b"v3b")),
            // 14 => info.set(tube_info!(TubeV3A, b"v3a")),
            // 15 => info.set(tube_info!(TubeV4B, b"v4b")),
            // 16 => info.set(tube_info!(TubeV4A, b"v4a")),
            13 => info.set(param_info!(Overdrive, b"Overdrive", 1.0)),
            14 => info.set(param_info!(Crunch, b"Crunch", 0.0)),
            15 => info.set(param_info!(Bright, b"Bright", 0.0)),
            _ => {}
        }
    }

    fn get_value(&mut self, param_id: ClapId) -> Option<f64> {
        match param_id.get() {
            0 => Some(self.params.gain1 as f64),
            1 => Some(self.params.gain2 as f64),
            2 => Some(self.params.bass as f64),
            3 => Some(self.params.mid as f64),
            4 => Some(self.params.treble as f64),
            5 => Some(self.params.master1 as f64),
            6 => Some(self.params.master2 as f64),
            7 => Some(self.params.presence as f64),
            8 => Some(self.params.oversampling.factor()),
            9 => Some(self.params.v1b as u8 as f64),
            10 => Some(self.params.v1a as u8 as f64),
            11 => Some(self.params.v2a as u8 as f64),
            12 => Some(self.params.v2b as u8 as f64),
            // 13 => Some(self.params.v3b as u8 as f64),
            // 14 => Some(self.params.v3a as u8 as f64),
            // 15 => Some(self.params.v4b as u8 as f64),
            // 16 => Some(self.params.v4a as u8 as f64),
            13 => Some(self.params.od as u8 as f64),
            14 => Some(self.params.crunch as u8 as f64),
            15 => Some(self.params.bright as u8 as f64),
            _ => None,
        }
    }

    fn value_to_text(
        &mut self,
        param_id: ClapId,
        value: f64,
        writer: &mut ParamDisplayWriter,
    ) -> core::fmt::Result {
        let active = if value == 1.0 { "on" } else { "off" };
        match param_id.get() {
            0..=7 => write!(writer, "{value:.3}"),

            8..=12 => write!(writer, "{value:.1}"),

            13..=15 => write!(writer, "{active}"),

            _ => Err(core::fmt::Error)
        }
    }

    fn text_to_value(&mut self, param_id: ClapId, text: &std::ffi::CStr) -> Option<f64> {
        let text = text.to_str().ok()?;

        match param_id.get() {
            0..=12 => text.parse::<f64>().ok(),
            13..=15 => match text {
                "on" => Some(1.0),
                "off" => Some(0.0),
                _ => None
            }
            _ => None
        }
    }

    fn flush(
        &mut self,
        input_parameter_changes: &InputEvents,
        _output_parameter_changes: &mut OutputEvents,
    )
    {
        for event in input_parameter_changes {
            self.params.handle_events(event);
        }
    }
}
