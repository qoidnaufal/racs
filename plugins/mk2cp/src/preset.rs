use std::io::Read;

use clack_extensions::preset_discovery::prelude::*;
use mna::components::triode::TriodeModel;
use sampler::OversamplingMode;
use mk2cp_lib::post_eq_2::{
    DEFAULT_EQ80,
    DEFAULT_EQ240,
    DEFAULT_EQ750,
    DEFAULT_EQ2200,
    DEFAULT_EQ6600
};

use crate::params::*;

pub(crate) enum Mk2cpError {
    InvalidPreset,
    InvalidDirectory,
    FailedToWriteFile,
}

impl core::fmt::Display for Mk2cpError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let msg = match self {
            Self::InvalidPreset => "Invalid Preset",
            Self::InvalidDirectory => "Invalid Directory",
            Self::FailedToWriteFile => " Failed to Write into a File"
        };
        write!(f, "{msg}")
    }
}

impl core::fmt::Debug for Mk2cpError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(self, f)
    }
}

impl core::error::Error for Mk2cpError {}

const IDENTIFIER: &'static [u8] = crate::IDENTIFIER.as_bytes();
const IDENTIFIER_LEN: usize = IDENTIFIER.len();
const PARAM_SIZE: usize = size_of::<GUIParams>();
const SIZE: usize = PARAM_SIZE + IDENTIFIER_LEN;

const DEFAULT_PRESETS: [Mk2cpPreset; 2] = [
    Mk2cpPreset::LEAD,
    Mk2cpPreset::CLEAN,
];

#[derive(Clone, Copy)]
pub struct Mk2cpPreset {
    pub name: &'static std::ffi::CStr,
    pub volume1: f32,
    pub treble: f32,
    pub bass: f32,
    pub middle: f32,
    pub master: f32,
    pub lead_drive: f32,
    pub lead_master: f32,

    pub bass_shift: bool,
    pub treble_shift: bool,
    pub rhythm_bright: bool,
    pub lead_bright: bool,
    pub deep: bool,

    pub lead: bool,
    pub post_eq: bool,

    pub post_eq_80: f32,
    pub post_eq_240: f32,
    pub post_eq_750: f32,
    pub post_eq_2200: f32,
    pub post_eq_6600: f32,

    pub oversampling: OversamplingMode,

    pub v1a: TriodeModel,
    pub v1b: TriodeModel,
    pub v3b: TriodeModel,
    pub v4a: TriodeModel,
    pub v2a: TriodeModel,
    pub v2b: TriodeModel,
}

impl Mk2cpPreset {
    pub(crate) const LEAD: Self = Self {
        name: c"Lead",
        volume1: DEFAULT_VOLUME1 as f32,
        treble: DEFAULT_TREBLE as f32,
        bass: DEFAULT_BASS as f32,
        middle: DEFAULT_MIDDLE as f32,
        master: 0.86,
        lead_drive: DEFAULT_LEAD_DRIVE as f32,
        lead_master: DEFAULT_LEAD_MASTER as f32,
        bass_shift: DEFAULT_BASS_SHIFT,
        treble_shift: DEFAULT_TREBLE_SHIFT,
        rhythm_bright: DEFAULT_RHYTHM_BRIGHT,
        lead_bright: DEFAULT_LEAD_BRIGHT,
        deep: DEFAULT_DEEP,
        lead: DEFAULT_LEAD,
        post_eq: DEFAULT_POST_EQ,
        post_eq_80: DEFAULT_EQ80 as f32,
        post_eq_240: DEFAULT_EQ240 as f32,
        post_eq_750: DEFAULT_EQ750 as f32,
        post_eq_2200: DEFAULT_EQ2200 as f32,
        post_eq_6600: DEFAULT_EQ6600 as f32,
        oversampling: OversamplingMode::None,
        v1a: TriodeModel::Rsd1,
        v1b: TriodeModel::Rsd1,
        v3b: TriodeModel::Rsd1,
        v4a: TriodeModel::Rsd1,
        v2a: TriodeModel::Rsd1,
        v2b: TriodeModel::Rsd1,
    };

    pub(crate) const CLEAN: Self = Self {
        name: c"Clean",
        volume1: 0.47,
        treble: 0.6,
        bass: DEFAULT_BASS as f32,
        middle: 0.4,
        master: 0.8,
        lead_drive: 0.5,
        lead_master: 0.5,
        bass_shift: true,
        treble_shift: false,
        rhythm_bright: true,
        lead_bright: false,
        deep: true,
        lead: false,
        post_eq: false,
        post_eq_80: DEFAULT_EQ80 as f32,
        post_eq_240: DEFAULT_EQ240 as f32,
        post_eq_750: DEFAULT_EQ750 as f32,
        post_eq_2200: DEFAULT_EQ2200 as f32,
        post_eq_6600: DEFAULT_EQ6600 as f32,
        oversampling: OversamplingMode::None,
        v1a: TriodeModel::Rsd1,
        v1b: TriodeModel::Rsd1,
        v3b: TriodeModel::Rsd1,
        v4a: TriodeModel::Rsd1,
        v2a: TriodeModel::Rsd1,
        v2b: TriodeModel::Rsd1,
    };

    pub(crate) fn as_bytes(&self) -> [u8; SIZE] {
        let mut buffer = [0u8; SIZE];
        unsafe {
            core::ptr::copy_nonoverlapping(
                IDENTIFIER.as_ptr(),
                buffer.as_mut_ptr(),
                IDENTIFIER_LEN
            );
        }
        unsafe {
            core::ptr::copy_nonoverlapping(
                self as *const Self as *const u8,
                buffer.as_mut_ptr().add(IDENTIFIER_LEN),
                PARAM_SIZE
            );
        }
        buffer
    }

    pub(crate) fn write_into_file(&self, path: &std::path::Path) -> Result<(), Mk2cpError> {
        use std::io::Write;
        let Ok(mut file) = std::fs::File::create(path) else {
            return Err(Mk2cpError::InvalidDirectory)
        };
        match file.write_all(self.as_bytes().as_slice()) {
            Ok(_) => Ok(()),
            Err(_) => Err(Mk2cpError::FailedToWriteFile)
        }
    }

    pub(crate) fn from_bytes(bytes: &[u8]) -> Result<Self, Mk2cpError> {
        let identifier = &bytes[0..IDENTIFIER_LEN];
        if bytes.len() != SIZE || identifier != IDENTIFIER {
            return Err(Mk2cpError::InvalidPreset)
        }
        unsafe {
            let ptr = bytes.as_ptr().add(IDENTIFIER_LEN) as *const Self;
            Ok(*ptr)
        }
    }
}

pub(crate) struct PresetDiscoveryFactory {
    desc: ProviderDescriptor,
}

impl PresetDiscoveryFactory {
    pub(crate) fn new() -> Self {
        Self {
            desc: ProviderDescriptor::new(
                "com.qnaa.mk2cp.preset-provider",
                "Provider for mk2cp plugin"
            )
        }
    }
}

impl PresetDiscoveryFactoryImpl for PresetDiscoveryFactory {
    fn provider_count(&self) -> u32 { 1 }

    fn provider_descriptor(&self, index: u32) -> Option<&ProviderDescriptor> {
        (index == 0).then_some(&self.desc)
    }

    fn create_provider<'a>(
        &'a self,
        host_info: IndexerInfo<'a>,
        provider_id: &std::ffi::CStr,
    ) -> Option<ProviderInstance<'a>> {
        self.desc.id()
            .is_some_and(|id| id == provider_id)
            .then_some(
                ProviderInstance::new(
                    host_info,
                    &self.desc,
                    |mut indexer| {
                        indexer.declare_location(LocationInfo {
                            name: c"Default",
                            flags: Flags::IS_FACTORY_CONTENT,
                            location: Location::Plugin,
                        })?;
                        indexer.declare_location(LocationInfo {
                            name: c"User",
                            flags: Flags::IS_USER_CONTENT,
                            location: Location::File { path: c"" },
                        })?;
                        Ok(Mk2cpPresetProvider)
                    }
                )
            )
    }
}

pub(crate) struct Mk2cpPresetProvider;

impl<'a> ProviderImpl<'a> for Mk2cpPresetProvider {
    fn get_metadata(
        &mut self,
        location: Location,
        receiver: &mut MetadataReceiver,
    ) -> Result<(), clack_plugin::prelude::PluginError> {
        match location {
            Location::Plugin => {
                for (i, preset) in DEFAULT_PRESETS.iter().enumerate() {
                    let load_key = std::ffi::CString::new(i.to_string())?;
                    receiver
                        .begin_preset(Some(preset.name), Some(&load_key))?
                        .add_plugin_id(UniversalPluginId::clap(c"com.qnaa.mk2cp.preset"))
                        .add_creator(c"qnaa");
                }
            },
            Location::File { path } => {
                let mut buffer = [0u8; SIZE];
                let mut file = std::fs::File::open(path.to_str()?)?;
                file.read_exact(&mut buffer)?;
            },
        }

        Ok(())
    }
}
