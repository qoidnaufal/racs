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

pub(crate) struct Slo100MainThread<'a> {
    pub(crate) params: GUIParams,
    pub(crate) shared: &'a SharedParams,
    pub(crate) gui: Option<PreampGUI>,
}

impl<'a> PluginMainThread<'a, SharedParams> for Slo100MainThread<'a> {}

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
        if let Some(gui) = &self.gui {
            gui.request_redraw();
        }

        Ok(())
    }

    fn hide(&mut self) -> Result<(), PluginError> {
        if let Some(gui) = &self.gui {
            gui.request_redraw();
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
            f32::from(self.params.v3b),
            f32::from(self.params.v3a),
            f32::from(self.params.v4b),
            f32::from(self.params.v4a),
            self.params.od as u8 as f32,
            self.params.crunch as u8 as f32,
            self.params.bright as u8 as f32,
        );

        Ok(())
    }

    fn load(&mut self, input: &mut InputStream) -> Result<(), PluginError> {
        Ok(())
    }
}
