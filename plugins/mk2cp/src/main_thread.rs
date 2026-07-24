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

use mk2cp_lib::post_eq_2::{
    DEFAULT_EQ80,
    DEFAULT_EQ240,
    DEFAULT_EQ750,
    DEFAULT_EQ2200,
    DEFAULT_EQ6600
};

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
        configuration.api_type == GuiApiType::default_for_current_platform().expect("Unsupported platform")
            && !configuration.is_floating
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

impl PluginStateImpl for Mk2cpMainThread<'_> {
    fn save(&mut self, output: &mut OutputStream) -> Result<(), PluginError> {
        self.params.fetch_updates(&self.shared.params);

        output.write_all(&self.params.volume1.to_le_bytes())?;
        output.write_all(&self.params.treble.to_le_bytes())?;
        output.write_all(&self.params.bass.to_le_bytes())?;
        output.write_all(&self.params.middle.to_le_bytes())?;
        output.write_all(&self.params.master.to_le_bytes())?;
        output.write_all(&self.params.lead_drive.to_le_bytes())?;
        output.write_all(&self.params.lead_master.to_le_bytes())?;

        output.write_all(&(self.params.bass_shift as u8 as f32).to_le_bytes())?;
        output.write_all(&(self.params.treble_shift as u8 as f32).to_le_bytes())?;
        output.write_all(&(self.params.rhythm_bright as u8 as f32).to_le_bytes())?;
        output.write_all(&(self.params.lead_bright as u8 as f32).to_le_bytes())?;
        output.write_all(&(self.params.deep as u8 as f32).to_le_bytes())?;

        output.write_all(&(self.params.lead as u8 as f32).to_le_bytes())?;
        output.write_all(&(self.params.post_eq as u8 as f32).to_le_bytes())?;

        output.write_all(&self.params.post_eq_80.to_le_bytes())?;
        output.write_all(&self.params.post_eq_240.to_le_bytes())?;
        output.write_all(&self.params.post_eq_750.to_le_bytes())?;
        output.write_all(&self.params.post_eq_2200.to_le_bytes())?;
        output.write_all(&self.params.post_eq_6600.to_le_bytes())?;

        output.write_all(&f32::from(self.params.oversampling).to_le_bytes())?;

        output.write_all(&f32::from(self.params.v1a).to_le_bytes())?;
        output.write_all(&f32::from(self.params.v1b).to_le_bytes())?;
        output.write_all(&f32::from(self.params.v3b).to_le_bytes())?;
        output.write_all(&f32::from(self.params.v4a).to_le_bytes())?;
        output.write_all(&f32::from(self.params.v2a).to_le_bytes())?;
        output.write_all(&f32::from(self.params.v2b).to_le_bytes())?;

        output.write_all(&self.params.presence.to_le_bytes())?;

        Ok(())
    }

    fn load(&mut self, input: &mut InputStream) -> Result<(), PluginError> {
        let mut buf = [0u8; 4];

        input.read_exact(&mut buf)?;
        self.params.volume1 = f32::from_le_bytes(buf);
        input.read_exact(&mut buf)?;
        self.params.treble = f32::from_le_bytes(buf);
        input.read_exact(&mut buf)?;
        self.params.bass = f32::from_le_bytes(buf);
        input.read_exact(&mut buf)?;
        self.params.middle = f32::from_le_bytes(buf);
        input.read_exact(&mut buf)?;
        self.params.master = f32::from_le_bytes(buf);
        input.read_exact(&mut buf)?;
        self.params.lead_drive = f32::from_le_bytes(buf);
        input.read_exact(&mut buf)?;
        self.params.lead_master = f32::from_le_bytes(buf);

        input.read_exact(&mut buf)?;
        self.params.bass_shift = f32::from_le_bytes(buf) == 1.0;
        input.read_exact(&mut buf)?;
        self.params.treble_shift = f32::from_le_bytes(buf) == 1.0;
        input.read_exact(&mut buf)?;
        self.params.rhythm_bright = f32::from_le_bytes(buf) == 1.0;
        input.read_exact(&mut buf)?;
        self.params.lead_bright = f32::from_le_bytes(buf) == 1.0;
        input.read_exact(&mut buf)?;
        self.params.deep = f32::from_le_bytes(buf) == 1.0;

        input.read_exact(&mut buf)?;
        self.params.lead = f32::from_le_bytes(buf) == 1.0;
        input.read_exact(&mut buf)?;
        self.params.post_eq = f32::from_le_bytes(buf) == 1.0;

        input.read_exact(&mut buf)?;
        self.params.post_eq_80 = f32::from_le_bytes(buf);
        input.read_exact(&mut buf)?;
        self.params.post_eq_240 = f32::from_le_bytes(buf);
        input.read_exact(&mut buf)?;
        self.params.post_eq_750 = f32::from_le_bytes(buf);
        input.read_exact(&mut buf)?;
        self.params.post_eq_2200 = f32::from_le_bytes(buf);
        input.read_exact(&mut buf)?;
        self.params.post_eq_6600 = f32::from_le_bytes(buf);

        input.read_exact(&mut buf)?;
        self.params.oversampling = f32::from_le_bytes(buf).into();

        input.read_exact(&mut buf)?;
        self.params.v1a = f32::from_le_bytes(buf).into();
        input.read_exact(&mut buf)?;
        self.params.v1b = f32::from_le_bytes(buf).into();
        input.read_exact(&mut buf)?;
        self.params.v3b = f32::from_le_bytes(buf).into();
        input.read_exact(&mut buf)?;
        self.params.v4a = f32::from_le_bytes(buf).into();
        input.read_exact(&mut buf)?;
        self.params.v2a = f32::from_le_bytes(buf).into();
        input.read_exact(&mut buf)?;
        self.params.v2b = f32::from_le_bytes(buf).into();

        input.read_exact(&mut buf)?;
        self.params.presence = f32::from_le_bytes(buf);

        self.params.push_updates(&self.shared.params);

        Ok(())
    }
}

macro_rules! pot_info {
    ($id:ident, $name:expr, $default:expr) => {
       &ParamInfo {
            id: $id,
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

macro_rules! bool_info {
    ($id:ident, $name:expr, $default:ident) => {
       &ParamInfo {
            id: $id,
            flags: ParamInfoFlags::IS_AUTOMATABLE,
            cookie: Default::default(),
            name: $name,
            module: b"",
            min_value: 0.0,
            max_value: 1.0,
            default_value: $default as u8 as f64,
       } 
    }
}

macro_rules! tube_info {
    ($id:ident, $name:expr) => {
       &ParamInfo {
            id: $id,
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

impl PluginMainThreadParams for Mk2cpMainThread<'_> {
    fn count(&mut self) -> u32 {
        27
    }

    fn get_info(&mut self, param_index: u32, info: &mut ParamInfoWriter) {
        match param_index {
            0 => info.set(pot_info!(VOLUME_ID, b"Volume1", DEFAULT_VOLUME1)),
            1 => info.set(pot_info!(TREBLE_ID, b"Treble", DEFAULT_TREBLE)),
            2 => info.set(pot_info!(BASS_ID, b"Bass", DEFAULT_BASS)),
            3 => info.set(pot_info!(MIDDLE_ID, b"Middle", DEFAULT_MIDDLE)),
            4 => info.set(pot_info!(MASTER1_ID, b"Master1", DEFAULT_MASTER)),
            5 => info.set(pot_info!(LEAD_DRIVE_ID, b"Lead Drive", DEFAULT_LEAD_DRIVE)),
            6 => info.set(pot_info!(LEAD_MASTER_ID, b"Lead Master", DEFAULT_LEAD_MASTER)),

            7 => info.set(bool_info!(BASS_SHIFT_ID, b"Bass Shift", DEFAULT_BASS_SHIFT)),
            8 => info.set(bool_info!(TREBLE_SHIFT_ID, b"Treble Shift", DEFAULT_TREBLE_SHIFT)),
            9 => info.set(bool_info!(RHYTHM_BRIGHT_ID, b"Rhythm Bright", DEFAULT_RHYTHM_BRIGHT)),
            10 => info.set(bool_info!(LEAD_BRIGHT_ID, b"Lead Bright", DEFAULT_LEAD_BRIGHT)),
            11 => info.set(bool_info!(DEEP_ID, b"Deep", DEFAULT_DEEP)),

            12 => info.set(bool_info!(LEAD_ID, b"Lead", DEFAULT_LEAD)),
            13 => info.set(bool_info!(POST_EQ_ID, b"Graphical Eq", DEFAULT_POST_EQ)),

            14 => info.set(pot_info!(POST_EQ80_ID, b"80 hz", DEFAULT_EQ80)),
            15 => info.set(pot_info!(POST_EQ240_ID, b"240 hz", DEFAULT_EQ240)),
            16 => info.set(pot_info!(POST_EQ750_ID, b"750 hz", DEFAULT_EQ750)),
            17 => info.set(pot_info!(POST_EQ2200_ID, b"2200 hz", DEFAULT_EQ2200)),
            18 => info.set(pot_info!(POST_EQ6600_ID, b"6600 hz", DEFAULT_EQ6600)),

            19 => info.set(&ParamInfo {
                id: OVERSAMPLING_ID,
                flags: ParamInfoFlags::IS_AUTOMATABLE,
                cookie: Default::default(),
                name: b"Oversampling",
                module: b"",
                min_value: 0.0,
                max_value: 4.0,
                default_value: 0.0,
            }),

            20 => info.set(tube_info!(TUBE_SWAP_V1A, b"v1a")),
            21 => info.set(tube_info!(TUBE_SWAP_V1B, b"v1b")),
            22 => info.set(tube_info!(TUBE_SWAP_V3B, b"v3b")),
            23 => info.set(tube_info!(TUBE_SWAP_V4A, b"v4a")),
            24 => info.set(tube_info!(TUBE_SWAP_V2A, b"v2a")),
            25 => info.set(tube_info!(TUBE_SWAP_V2B, b"v2b")),

            26 => info.set(pot_info!(PRESENCE, b"Presence", 0.5)),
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

            7 => Some(self.params.bass_shift as u8 as f64),
            8 => Some(self.params.treble_shift as u8 as f64),
            9 => Some(self.params.rhythm_bright as u8 as f64),
            10 => Some(self.params.lead_bright as u8 as f64),
            11 => Some(self.params.deep as u8 as f64),

            12 => Some(self.params.lead as u8 as f64),
            13 => Some(self.params.post_eq as u8 as f64),

            14 => Some(self.params.post_eq_80 as f64),
            15 => Some(self.params.post_eq_240 as f64),
            16 => Some(self.params.post_eq_750 as f64),
            17 => Some(self.params.post_eq_2200 as f64),
            18 => Some(self.params.post_eq_6600 as f64),

            19 => Some(self.params.oversampling as u8 as f64),

            20 => Some(self.params.v1a as u8 as f64),
            21 => Some(self.params.v1b as u8 as f64),
            22 => Some(self.params.v3b as u8 as f64),
            23 => Some(self.params.v4a as u8 as f64),
            24 => Some(self.params.v2a as u8 as f64),
            25 => Some(self.params.v2b as u8 as f64),

            26 => Some(self.params.presence as f64),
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
            0 | 1 | 2 | 3 | 4 | 5 | 6 | 26 => write!(writer, "{:.3}", value),

            7 | 8 | 9 | 10 | 11 | 12 | 13 => write!(writer, "{active}"),

            14 | 15 | 16 | 17 | 18 => write!(writer, "{:.2}", value),

            19 => write!(writer, "{:.1}", value),

            20 | 21 | 22 | 23 | 24 | 25 => write!(writer, "{:.1}", value),

            _ => Err(std::fmt::Error)
        }
    }

    fn text_to_value(&mut self, param_id: ClapId, text: &std::ffi::CStr) -> Option<f64> {
        let text = text.to_str().ok()?;

        match param_id.get() {
            0 | 1 | 2 | 3 | 4 | 5 | 6
            | 14 | 15 | 16 | 17 | 18
            | 19 | 20 | 21 | 22 | 23 | 24 | 25 | 26 => { text.parse::<f64>().ok() }

            7 | 8 | 9 | 10 | 11 | 12 | 13 => match text {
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
