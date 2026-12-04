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
use crate::editor::{AdsrGUI, WIDTH, HEIGHT};

pub struct AdsrMainThread<'a> {
    pub params: Envelope,
    pub shared: &'a AdsrSharedParams,
    pub gui: Option<AdsrGUI>,
}

impl<'a> PluginMainThread<'a, AdsrSharedParams> for AdsrMainThread<'a> {
    fn on_main_thread(&mut self) {
        if let Some(gui) = &self.gui {
            gui.request_redraw();
        }
    }
}

impl PluginAudioPortsImpl for AdsrMainThread<'_> {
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

impl<'a> PluginGuiImpl for AdsrMainThread<'a> {
    fn is_api_supported(&mut self, configuration: GuiConfiguration) -> bool {
        GuiApiType::default_for_current_platform()
            .is_some_and(|c| c == configuration.api_type)
            && !configuration.is_floating
    }

    fn get_preferred_api(&mut self) -> Option<GuiConfiguration<'_>> {
        Some(GuiConfiguration {
            api_type: GuiApiType::default_for_current_platform()?,
            is_floating: false,
        })
    }

    fn create(&mut self, configuration: GuiConfiguration) -> Result<(), PluginError> {
        if !self.is_api_supported(configuration) {
            return Err(PluginError::Message("Unsupported platform & configuration"))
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
        self.gui = Some(AdsrGUI::new(&window, &self.shared));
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
    ($input:ident, $buf:ident, $($param:expr),* $(,)?) => {
        $(
            $input.read_exact(&mut $buf)?;
            $param = f32::from_le_bytes($buf);
        )*
    };
}

impl PluginStateImpl for AdsrMainThread<'_> {
    fn save(&mut self, output: &mut OutputStream) -> Result<(), PluginError> {
        self.params.fetch_updates(&self.shared.params);
        write_params!(
            output,
            self.params.attack,
            self.params.decay,
            self.params.sustain,
            self.params.release,
        );

        output.flush()?;

        Ok(())
    }

    fn load(&mut self, input: &mut InputStream) -> Result<(), PluginError> {
        let mut buf = [0u8; 4];
        read_params!(
            input, buf,
            self.params.attack,
            self.params.decay,
            self.params.sustain,
            self.params.release,
        );

        self.params.push_updates(&self.shared.params);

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

impl PluginMainThreadParams for AdsrMainThread<'_> {
    fn count(&mut self) -> u32 {
        Params::MAX_COUNT
    }

    fn get_info(&mut self, param_index: u32, info: &mut ParamInfoWriter) {
        match param_index {
            0 => info.set(param_info!(Attack, b"Attack", 0.5)),
            1 => info.set(param_info!(Decay, b"Decay", 0.1)),
            2 => info.set(param_info!(Sustain, b"Sustain", 1.0)),
            3 => info.set(param_info!(Release, b"Release", 0.5)),
            _ => {}
        }
    }

    fn get_value(&mut self, param_id: ClapId) -> Option<f64> {
        match param_id.get() {
            0 => Some(self.shared.params.attack.load() as f64),
            1 => Some(self.shared.params.decay.load() as f64),
            2 => Some(self.shared.params.sustain.load() as f64),
            3 => Some(self.shared.params.release.load() as f64),
            _ => None
        }
    }

    fn value_to_text(
        &mut self,
        param_id: ClapId,
        value: f64,
        writer: &mut ParamDisplayWriter,
    ) -> core::fmt::Result {
        match param_id.get() {
            0 | 1 | 3 => write!(writer, "{:.3} s", value),
            2 => write!(writer, "{value:.2}"),

            _ => Err(core::fmt::Error)
        }
    }

    fn text_to_value(&mut self, param_id: ClapId, text: &std::ffi::CStr) -> Option<f64> {
        let v = text.to_str().ok()?.trim().trim_end_matches('s').trim().parse::<f64>().ok()?;

        match param_id.get() {
            0..=3 => Some(v.clamp(0.0, 1.0)),

            _ => None
        }
    }

    fn flush(
        &mut self,
        input_parameter_changes: &InputEvents,
        _output_parameter_changes: &mut OutputEvents,
    ) {
        for event in input_parameter_changes {
            self.shared.params.store_events(event);
        }
    }
}

