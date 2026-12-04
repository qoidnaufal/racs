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
use crate::editor::{PreampGUI, WIDTH, HEIGHT};

pub struct Mk2cpMainThread<'a> {
    pub params: GUIParams,
    pub shared: &'a Mk2cpSharedParams,
    pub gui: Option<PreampGUI>,
}

impl<'a> PluginMainThread<'a, Mk2cpSharedParams> for Mk2cpMainThread<'a> {
    fn on_main_thread(&mut self) {
        if let Some(gui) = &self.gui {
            gui.request_redraw();
        }
    }
}

impl PluginAudioPortsImpl for Mk2cpMainThread<'_> {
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

impl<'a> PluginGuiImpl for Mk2cpMainThread<'a> {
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

impl PluginStateImpl for Mk2cpMainThread<'_> {
    fn save(&mut self, output: &mut OutputStream) -> Result<(), PluginError> {
        self.params.fetch_updates(&self.shared.params);
        write_params!(
            output,
            self.params.volume1,
            self.params.treble,
            self.params.bass,
            self.params.middle,
            self.params.master,
            self.params.lead_drive,
            self.params.lead_master,
            self.params.post_eq_80,
            self.params.post_eq_240,
            self.params.post_eq_750,
            self.params.post_eq_2200,
            self.params.post_eq_6600,
            self.params.oversampling.factor() as f32,
            f32::from(self.params.v1a),
            f32::from(self.params.v1b),
            f32::from(self.params.v3b),
            f32::from(self.params.v4a),
            f32::from(self.params.v2b),
            f32::from(self.params.v2a),
            self.params.bright as u8 as f32,
            self.params.treble_shift as u8 as f32,
            self.params.bass_shift as u8 as f32,
            self.params.deep as u8 as f32,
            self.params.lead as u8 as f32,
            self.params.lead_bright as u8 as f32,
            self.params.boost as u8 as f32,
            self.params.post_eq as u8 as f32,
        );

        output.flush()?;

        Ok(())
    }

    fn load(&mut self, input: &mut InputStream) -> Result<(), PluginError> {
        let mut buf = [0u8; 4];
        read_params!(
            input, buf,
            self.params.volume1,
            self.params.treble,
            self.params.bass,
            self.params.middle,
            self.params.master,
            self.params.lead_drive,
            self.params.lead_master,
            self.params.post_eq_80,
            self.params.post_eq_240,
            self.params.post_eq_750,
            self.params.post_eq_2200,
            self.params.post_eq_6600,
            self.params.oversampling => into,
            self.params.v1a => into,
            self.params.v1b => into,
            self.params.v3b => into,
            self.params.v4a => into,
            self.params.v2b => into,
            self.params.v2a => into,
            self.params.bright => 1.0,
            self.params.treble_shift => 1.0,
            self.params.bass_shift => 1.0,
            self.params.deep => 1.0,
            self.params.lead => 1.0,
            self.params.lead_bright => 1.0,
            self.params.boost => 1.0,
            self.params.post_eq => 1.0,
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

fn oversampling_info<'a>() -> ParamInfo<'a> {
    ParamInfo {
        id: Params::Oversampling.id(),
        flags: ParamInfoFlags::IS_AUTOMATABLE,
        cookie: Default::default(),
        name: b"Oversampling",
        module: b"",
        min_value: 0.0,
        max_value: 4.0,
        default_value: 0.0,
    }
}

impl PluginMainThreadParams for Mk2cpMainThread<'_> {
    fn count(&mut self) -> u32 {
        Params::MAX_COUNT
    }

    fn get_info(&mut self, param_index: u32, info: &mut ParamInfoWriter) {
        match param_index {
            0 => info.set(param_info!(Volume1, b"Volume1", DEFAULT_VOLUME1)),
            1 => info.set(param_info!(Treble, b"Treble", DEFAULT_TREBLE)),
            2 => info.set(param_info!(Bass, b"Bass", DEFAULT_BASS)),
            3 => info.set(param_info!(Middle, b"Middle", DEFAULT_MIDDLE)),
            4 => info.set(param_info!(Master, b"Master", DEFAULT_MASTER)),
            5 => info.set(param_info!(LeadDrive, b"Lead Drive", DEFAULT_LEAD_DRIVE)),
            6 => info.set(param_info!(LeadMaster, b"Lead Master", DEFAULT_LEAD_MASTER)),

            7 => info.set(param_info!(Hz80, b"80 hz", DEFAULT_EQ80)),
            8 => info.set(param_info!(Hz240, b"240 hz", DEFAULT_EQ240)),
            9 => info.set(param_info!(Hz750, b"750 hz", DEFAULT_EQ750)),
            10 => info.set(param_info!(Hz22k, b"2200 hz", DEFAULT_EQ2200)),
            11 => info.set(param_info!(Hz66k, b"6600 hz", DEFAULT_EQ6600)),

            12 => info.set(&oversampling_info()),
            13 => info.set(tube_info!(TubeV1A, b"v1a")),
            14 => info.set(tube_info!(TubeV1B, b"v1b")),
            15 => info.set(tube_info!(TubeV3B, b"v3b")),
            16 => info.set(tube_info!(TubeV4A, b"v4a")),
            17 => info.set(tube_info!(TubeV2B, b"v2b")),
            18 => info.set(tube_info!(TubeV2A, b"v2a")),

            19 => info.set(param_info!(Bright, b"Bright", DEFAULT_RHYTHM_BRIGHT as u8 as f64)),
            20 => info.set(param_info!(TrebleShift, b"Treble Shift", DEFAULT_TREBLE_SHIFT as u8 as f64)),
            21 => info.set(param_info!(BassShift, b"Bass Shift", DEFAULT_BASS_SHIFT as u8 as f64)),
            22 => info.set(param_info!(Deep, b"Deep", DEFAULT_DEEP as u8 as f64)),
            23 => info.set(param_info!(Lead, b"Lead", DEFAULT_LEAD as u8 as f64)),
            24 => info.set(param_info!(LeadBright, b"Lead Bright", DEFAULT_LEAD_BRIGHT as u8 as f64)),
            25 => info.set(param_info!(Boost, b"Boost", 0f64)),
            26 => info.set(param_info!(PostEq, b"Graphical Eq", DEFAULT_POST_EQ as u8 as f64)),
            _ => {}
        }
    }

    fn get_value(&mut self, param_id: ClapId) -> Option<f64> {
        match param_id.get() {
            0 => Some(self.params.volume1 as f64),
            1 => Some(self.params.treble as f64),
            2 => Some(self.params.bass as f64),
            3 => Some(self.params.middle as f64),
            4 => Some(self.params.master as f64),
            5 => Some(self.params.lead_drive as f64),
            6 => Some(self.params.lead_master as f64),

            7 => Some(self.params.post_eq_80 as f64),
            8 => Some(self.params.post_eq_240 as f64),
            9 => Some(self.params.post_eq_750 as f64),
            10 => Some(self.params.post_eq_2200 as f64),
            11 => Some(self.params.post_eq_6600 as f64),

            12 => Some(self.params.oversampling.factor()),
            13 => Some(self.params.v1a as u8 as f64),
            14 => Some(self.params.v1b as u8 as f64),
            15 => Some(self.params.v3b as u8 as f64),
            16 => Some(self.params.v4a as u8 as f64),
            17 => Some(self.params.v2b as u8 as f64),
            18 => Some(self.params.v2a as u8 as f64),

            19 => Some(self.params.bright as u8 as f64),
            20 => Some(self.params.treble_shift as u8 as f64),
            21 => Some(self.params.bass_shift as u8 as f64),
            22 => Some(self.params.deep as u8 as f64),
            23 => Some(self.params.lead as u8 as f64),
            24 => Some(self.params.lead_bright as u8 as f64),
            25 => Some(self.params.boost as u8 as f64),
            26 => Some(self.params.post_eq as u8 as f64),
            _ => None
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
            0..=18 => write!(writer, "{value:.3}"),

            19..=26 => write!(writer, "{active}"),

            _ => Err(core::fmt::Error)
        }
    }

    fn text_to_value(&mut self, param_id: ClapId, text: &std::ffi::CStr) -> Option<f64> {
        let text = text.to_str().ok()?;

        match param_id.get() {
            0..=18 => text.parse::<f64>().ok(),

            19..=26 => match text {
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
    ) {
        for event in input_parameter_changes {
            self.params.handle_events(event);
        }
    }
}
