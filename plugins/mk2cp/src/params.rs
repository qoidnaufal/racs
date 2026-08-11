use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering::*;

use clack_plugin::events::UnknownEvent;
use clack_plugin::events::spaces::CoreEventSpace;
use clack_plugin::plugin::PluginShared;
use clack_plugin::utils::ClapId;

use mna::components::triode::TriodeModel;
use sampler::OversamplingMode;
use gui::atomic::AtomicF32;

macro_rules! create_params {
    ($($param:ident),* $(,)?) => {
        #[derive(Clone, Copy, PartialEq, Eq)]
        pub(crate) enum Params {
            $($param,)*
        }

        impl Params {
            pub(crate) const MAX_COUNT: u32 = {{
                use Params::*;
                let mut i = 0;
                $(
                    let _ = $param;
                    i += 1;
                )*
                i
            }};

            pub(crate) const fn id(self) -> ClapId {
                ClapId::new(self as u32)
            }
        }
    };
}

create_params!(
    Volume1,
    Treble,
    Bass,
    Middle,
    Master,
    LeadDrive,
    LeadMaster,
    Hz80,
    Hz240,
    Hz750,
    Hz22k,
    Hz66k,
    Presence,
    Oversampling,
    TubeV1A,
    TubeV1B,
    TubeV3B,
    TubeV4A,
    TubeV2B,
    TubeV2A,
    Bright,
    TrebleShift,
    BassShift,
    Deep,
    Lead,
    LeadBright,
    PostEq,
);

pub struct SharedParams {
    pub volume1: AtomicF32,
    pub treble: AtomicF32,
    pub bass: AtomicF32,
    pub middle: AtomicF32,
    pub master: AtomicF32,
    pub lead_drive: AtomicF32,
    pub lead_master: AtomicF32,

    pub post_eq_80: AtomicF32,
    pub post_eq_240: AtomicF32,
    pub post_eq_750: AtomicF32,
    pub post_eq_2200: AtomicF32,
    pub post_eq_6600: AtomicF32,

    pub presence: AtomicF32,

    pub oversampling: AtomicF32,

    pub v1a: AtomicF32,
    pub v1b: AtomicF32,
    pub v4a: AtomicF32,
    pub v3b: AtomicF32,
    pub v2b: AtomicF32,
    pub v2a: AtomicF32,

    pub treble_shift: AtomicBool,
    pub bass_shift: AtomicBool,
    pub bright: AtomicBool,
    pub lead_bright: AtomicBool,
    pub deep: AtomicBool,
    pub lead: AtomicBool,
    pub post_eq: AtomicBool,

    pub dirty: AtomicBool,
}

unsafe impl Send for SharedParams {}
unsafe impl Sync for SharedParams {}

pub const DEFAULT_VOLUME1: f64 = 0.702;
pub const DEFAULT_TREBLE: f64 = 0.743;
pub const DEFAULT_BASS: f64 = 0.197;
pub const DEFAULT_MIDDLE: f64 = 0.331;
pub const DEFAULT_MASTER: f64 = 0.318;
pub const DEFAULT_LEAD_DRIVE: f64 = 0.63;
pub const DEFAULT_LEAD_MASTER: f64 = 0.291;

pub const DEFAULT_BASS_SHIFT: bool = false;
pub const DEFAULT_TREBLE_SHIFT: bool = true;
pub const DEFAULT_RHYTHM_BRIGHT: bool = true;
pub const DEFAULT_LEAD_BRIGHT: bool = true;
pub const DEFAULT_DEEP: bool = true;
pub const DEFAULT_LEAD: bool = true;

pub const DEFAULT_POST_EQ: bool = true;

pub const DEFAULT_EQ80: f64 = 0.87;
pub const DEFAULT_EQ240: f64 = 0.6;
pub const DEFAULT_EQ750: f64 = 0.06;
pub const DEFAULT_EQ2200: f64 = 0.52;
pub const DEFAULT_EQ6600: f64 = 0.73;

macro_rules! impl_shared_f32 {
    ($($update:ident, $param:ident);* $(;)?) => {
        $(
            pub(crate) fn $update(&self, value: f32) {
                self.$param.store(value);
            }
        )*
    };
}

macro_rules! impl_shared_bool {
    ($($update:ident, $param:ident);* $(;)?) => {
        $(
            pub(crate) fn $update(&self, value: bool) {
                self.$param.store(value, Relaxed);
            }
        )*
    };
}

impl SharedParams {
    pub const DEFAULT: Self = Self {
        volume1: AtomicF32::new(DEFAULT_VOLUME1 as f32),
        treble: AtomicF32::new(DEFAULT_TREBLE as f32),
        bass: AtomicF32::new(DEFAULT_BASS as f32),
        middle: AtomicF32::new(DEFAULT_MIDDLE as f32),
        master: AtomicF32::new(DEFAULT_MASTER as f32),
        lead_drive: AtomicF32::new(DEFAULT_LEAD_DRIVE as f32),
        lead_master: AtomicF32::new(DEFAULT_LEAD_MASTER as f32),

        post_eq_80: AtomicF32::new(DEFAULT_EQ80 as f32),
        post_eq_240: AtomicF32::new(DEFAULT_EQ240 as f32),
        post_eq_750: AtomicF32::new(DEFAULT_EQ750 as f32),
        post_eq_2200: AtomicF32::new(DEFAULT_EQ2200 as f32),
        post_eq_6600: AtomicF32::new(DEFAULT_EQ6600 as f32),

        presence: AtomicF32::new(0.5),

        oversampling: AtomicF32::new(0.0),

        v1a: AtomicF32::new(0.0),
        v1b: AtomicF32::new(0.0),
        v3b: AtomicF32::new(0.0),
        v4a: AtomicF32::new(0.0),
        v2b: AtomicF32::new(0.0),
        v2a: AtomicF32::new(0.0),

        bright: AtomicBool::new(DEFAULT_RHYTHM_BRIGHT),
        treble_shift: AtomicBool::new(DEFAULT_TREBLE_SHIFT),
        bass_shift: AtomicBool::new(DEFAULT_BASS_SHIFT),
        deep: AtomicBool::new(DEFAULT_DEEP),
        lead: AtomicBool::new(DEFAULT_LEAD),
        lead_bright: AtomicBool::new(DEFAULT_LEAD_BRIGHT),
        post_eq: AtomicBool::new(DEFAULT_POST_EQ),

        dirty: AtomicBool::new(true)
    };

    pub fn set_dirty(&self) {
        self.dirty.store(true, Relaxed);
    }

    impl_shared_f32!(
        set_volume1, volume1;
        set_treble, treble;
        set_bass, bass;
        set_middle, middle;
        set_master, master;
        set_lead_drive, lead_drive;
        set_lead_master, lead_master;

        set_80hz, post_eq_80;
        set_240hz, post_eq_240;
        set_750hz, post_eq_750;
        set_2200hz, post_eq_2200;
        set_6600hz, post_eq_6600;

        set_presence, presence;
        set_oversampling, oversampling;

        set_v1a, v1a;
        set_v1b, v1b;
        set_v3b, v3b;
        set_v4a, v4a;
        set_v2b, v2b;
        set_v2a, v2a;
    );

    impl_shared_bool!(
        toggle_bright, bright;
        toggle_treble_shift, treble_shift;
        toggle_bass_shift, bass_shift;
        toggle_deep, deep;
        toggle_lead, lead;
        toggle_lead_bright, lead_bright;
        toggle_post_eq, post_eq;
    );
}

impl Default for SharedParams {
    fn default() -> Self {
        Self::DEFAULT
    }
}

pub struct Mk2cpSharedParams {
    pub params: Arc<SharedParams>,
}

impl Mk2cpSharedParams {
    pub fn new() -> Self {
        Self {
            params: Arc::new(SharedParams::DEFAULT),
        }
    }
}

impl PluginShared<'_> for Mk2cpSharedParams {}

#[derive(Clone, Copy)]
pub struct GUIParams {
    pub volume1: f32,
    pub treble: f32,
    pub bass: f32,
    pub middle: f32,
    pub master: f32,
    pub lead_drive: f32,
    pub lead_master: f32,

    pub post_eq_80: f32,
    pub post_eq_240: f32,
    pub post_eq_750: f32,
    pub post_eq_2200: f32,
    pub post_eq_6600: f32,

    pub presence: f32,

    pub oversampling: OversamplingMode,

    pub v1a: TriodeModel,
    pub v1b: TriodeModel,
    pub v3b: TriodeModel,
    pub v4a: TriodeModel,
    pub v2b: TriodeModel,
    pub v2a: TriodeModel,

    pub bass_shift: bool,
    pub treble_shift: bool,
    pub bright: bool,
    pub lead_bright: bool,
    pub deep: bool,
    pub lead: bool,
    pub post_eq: bool,
}

impl GUIParams {
    pub(crate) const RHYTHM1: Self = Self {
        volume1: 0.65,
        treble: 0.65,
        bass: 0.2,
        middle: 0.33,
        master: 0.3,
        lead_drive: 0.55,
        lead_master: 0.3,

        post_eq_80: 0.8,
        post_eq_240: 0.65,
        post_eq_750: 0.06,
        post_eq_2200: 0.5,
        post_eq_6600: 0.57,

        presence: 0.3,

        oversampling: OversamplingMode::None,

        v1a: TriodeModel::Rsd1,
        v1b: TriodeModel::Rsd1,
        v3b: TriodeModel::Rsd1,
        v4a: TriodeModel::Rsd1,
        v2b: TriodeModel::Rsd1,
        v2a: TriodeModel::Rsd1,

        bright: true,
        treble_shift: true,
        bass_shift: false,
        deep: true,
        lead: true,
        lead_bright: true,
        post_eq: true,
    };

    pub(crate) const RHYTHM2: Self = Self {
        volume1: 0.8,
        treble: 0.6,
        bass: 0.15,
        middle: 0.2,
        master: 0.3,
        lead_drive: 0.75,
        lead_master: 0.3,

        post_eq_80: 0.8,
        post_eq_240: 0.73,
        post_eq_750: 0.06,
        post_eq_2200: 0.5,
        post_eq_6600: 0.57,

        presence: 0.3,

        oversampling: OversamplingMode::None,

        v1a: TriodeModel::Rsd1,
        v1b: TriodeModel::Rsd1,
        v3b: TriodeModel::Rsd1,
        v4a: TriodeModel::Rsd1,
        v2b: TriodeModel::Rsd1,
        v2a: TriodeModel::Rsd1,

        bright: true,
        treble_shift: true,
        bass_shift: false,
        deep: true,
        lead: true,
        lead_bright: true,
        post_eq: true,
    };

    pub(crate) const LEAD: Self = Self {
        volume1: 0.8,
        treble: 0.55,
        bass: 0.3,
        middle: 0.3,
        master: 0.3,
        lead_drive: 0.6,
        lead_master: 0.3,

        post_eq_80: 0.8,
        post_eq_240: 0.6,
        post_eq_750: 0.12,
        post_eq_2200: 0.6,
        post_eq_6600: 0.72,

        presence: 0.5,

        oversampling: OversamplingMode::None,

        v1a: TriodeModel::Rsd1,
        v1b: TriodeModel::Rsd1,
        v3b: TriodeModel::Rsd1,
        v4a: TriodeModel::Rsd1,
        v2b: TriodeModel::Rsd1,
        v2a: TriodeModel::Rsd1,

        bright: true,
        treble_shift: true,
        bass_shift: false,
        deep: true,
        lead: true,
        lead_bright: true,
        post_eq: true,
    };

    pub(crate) const CRUNCH: Self = Self {
        volume1: 0.4,
        treble: 0.55,
        bass: 0.5,
        middle: 0.6,
        master: 0.3,
        lead_drive: 0.3,
        lead_master: 0.25,

        post_eq_80: 0.5,
        post_eq_240: 0.5,
        post_eq_750: 0.5,
        post_eq_2200: 0.5,
        post_eq_6600: 0.5,

        presence: 0.6,

        oversampling: OversamplingMode::None,

        v1a: TriodeModel::Ehx,
        v1b: TriodeModel::Ehx,
        v3b: TriodeModel::Rsd1,
        v4a: TriodeModel::Rsd1,
        v2b: TriodeModel::Ehx,
        v2a: TriodeModel::Ehx,

        bright: true,
        treble_shift: false,
        bass_shift: false,
        deep: true,
        lead: true,
        lead_bright: false,
        post_eq: false,
    };

    pub(crate) const CLEAN: Self = Self {
        volume1: 0.55,
        treble: 0.55,
        bass: 0.4,
        middle: 0.35,
        master: 0.5,
        lead_drive: 0.5,
        lead_master: 0.5,

        post_eq_80: 0.7,
        post_eq_240: 0.55,
        post_eq_750: 0.06,
        post_eq_2200: 0.6,
        post_eq_6600: 0.8,

        presence: 0.7,

        oversampling: OversamplingMode::None,

        v1a: TriodeModel::Ehx,
        v1b: TriodeModel::Ehx,
        v3b: TriodeModel::Rsd1,
        v4a: TriodeModel::Rsd1,
        v2b: TriodeModel::Ehx,
        v2a: TriodeModel::Ehx,

        bright: true,
        treble_shift: false,
        bass_shift: true,
        deep: true,
        lead: false,
        lead_bright: false,
        post_eq: true,
    };

    pub fn from_shared_params(shared: &SharedParams) -> Self {
        Self {
            volume1: shared.volume1.load(),
            treble: shared.treble.load(),
            bass: shared.bass.load(),
            middle: shared.middle.load(),
            master: shared.master.load(),
            lead_drive: shared.lead_drive.load(),
            lead_master: shared.lead_master.load(),

            post_eq_80: shared.post_eq_80.load(),
            post_eq_240: shared.post_eq_240.load(),
            post_eq_750: shared.post_eq_750.load(),
            post_eq_2200: shared.post_eq_2200.load(),
            post_eq_6600: shared.post_eq_6600.load(),

            presence: shared.presence.load(),

            oversampling: shared.oversampling.load().into(),

            v1a: shared.v1a.load().into(),
            v1b: shared.v1b.load().into(),
            v3b: shared.v3b.load().into(),
            v4a: shared.v4a.load().into(),
            v2b: shared.v2b.load().into(),
            v2a: shared.v2a.load().into(),

            bright: shared.bright.load(Relaxed),
            treble_shift: shared.treble_shift.load(Relaxed),
            bass_shift: shared.bass_shift.load(Relaxed),
            deep: shared.deep.load(Relaxed),
            lead: shared.lead.load(Relaxed),
            lead_bright: shared.lead_bright.load(Relaxed),
            post_eq: shared.post_eq.load(Relaxed),
        }
    }

    pub fn fetch_updates(&mut self, shared: &SharedParams) {
        self.volume1 = shared.volume1.load();
        self.treble = shared.treble.load();
        self.bass = shared.bass.load();
        self.middle = shared.middle.load();
        self.master = shared.master.load();
        self.lead_drive = shared.lead_drive.load();
        self.lead_master = shared.lead_master.load();

        self.post_eq_80 = shared.post_eq_80.load();
        self.post_eq_240 = shared.post_eq_240.load();
        self.post_eq_750 = shared.post_eq_750.load();
        self.post_eq_2200 = shared.post_eq_2200.load();
        self.post_eq_6600 = shared.post_eq_6600.load();

        self.presence = shared.presence.load();

        self.oversampling = shared.oversampling.load().into();

        self.v1a = shared.v1a.load().into();
        self.v1b = shared.v1b.load().into();
        self.v3b = shared.v3b.load().into();
        self.v4a = shared.v4a.load().into();
        self.v2b = shared.v2b.load().into();
        self.v2a = shared.v2a.load().into();

        self.bright = shared.bright.load(Relaxed);
        self.treble_shift = shared.treble_shift.load(Relaxed);
        self.bass_shift = shared.bass_shift.load(Relaxed);
        self.deep = shared.deep.load(Relaxed);
        self.lead = shared.lead.load(Relaxed);
        self.lead_bright = shared.lead_bright.load(Relaxed);
        self.post_eq = shared.post_eq.load(Relaxed);
    }

    pub fn push_updates(&self, shared: &SharedParams) {
        shared.volume1.store(self.volume1);
        shared.treble.store(self.treble);
        shared.bass.store(self.bass);
        shared.middle.store(self.middle);
        shared.master.store(self.master);
        shared.lead_drive.store(self.lead_drive);
        shared.lead_master.store(self.lead_master);

        shared.post_eq_80.store(self.post_eq_80);
        shared.post_eq_240.store(self.post_eq_240);
        shared.post_eq_750.store(self.post_eq_750);
        shared.post_eq_2200.store(self.post_eq_2200);
        shared.post_eq_6600.store(self.post_eq_6600);

        shared.presence.store(self.presence);

        shared.oversampling.store(self.oversampling.into());

        shared.v1a.store(self.v1a as u32 as f32);
        shared.v1b.store(self.v1b as u32 as f32);
        shared.v3b.store(self.v3b as u32 as f32);
        shared.v4a.store(self.v4a as u32 as f32);
        shared.v2b.store(self.v2b as u32 as f32);
        shared.v2a.store(self.v2a as u32 as f32);

        shared.bright.store(self.bright, Relaxed);
        shared.treble_shift.store(self.treble_shift, Relaxed);
        shared.bass_shift.store(self.bass_shift, Relaxed);
        shared.deep.store(self.deep, Relaxed);
        shared.lead.store(self.lead, Relaxed);
        shared.lead_bright.store(self.lead_bright, Relaxed);
        shared.post_eq.store(self.post_eq, Relaxed);
    }

    pub fn handle_events(&mut self, event: &UnknownEvent) {
        if let Some(CoreEventSpace::ParamValue(e)) = event.as_core_event() {
            let val = e.value() as f32;
            let active = val == 1.0;

            match e.param_id().map(ClapId::get) {
                Some(0) => self.volume1 = val,
                Some(1) => self.treble = val,
                Some(2) => self.bass = val,
                Some(3) => self.middle = val,
                Some(4) => self.master = val,
                Some(5) => self.lead_drive = val,
                Some(6) => self.lead_master = val,

                Some(7) => self.post_eq_80 = val,
                Some(8) => self.post_eq_240 = val,
                Some(9) => self.post_eq_750 = val,
                Some(10) => self.post_eq_2200 = val,
                Some(11) => self.post_eq_6600 = val,

                Some(12) => self.presence = val,

                Some(13) => self.oversampling = val.into(),

                Some(14) => self.v1a = val.into(),
                Some(15) => self.v1b = val.into(),
                Some(16) => self.v3b = val.into(),
                Some(17) => self.v4a = val.into(),
                Some(18) => self.v2b = val.into(),
                Some(19) => self.v2a = val.into(),

                Some(20) => self.bright = active,
                Some(21) => self.treble_shift = active,
                Some(22) => self.bass_shift = active,
                Some(23) => self.deep = active,
                Some(24) => self.lead = active,
                Some(25) => self.lead_bright = active,
                Some(26) => self.post_eq = active,

                _ => {}
            }
        }
    }
}

pub struct AudioParams {
    pub volume1: f32,
    pub treble: f32,
    pub bass: f32,
    pub middle: f32,
    pub master: f32,
    pub lead_drive: f32,
    pub lead_master: f32,

    pub post_eq_80: f32,
    pub post_eq_240: f32,
    pub post_eq_750: f32,
    pub post_eq_2200: f32,
    pub post_eq_6600: f32,

    pub presence: f32,
}

impl AudioParams {
    pub fn from_shared_params(shared: &SharedParams) -> Self {
        Self {
            volume1: shared.volume1.load(),
            treble: shared.treble.load(),
            bass: shared.bass.load(),
            middle: shared.middle.load(),
            master: shared.master.load(),
            lead_drive: shared.lead_drive.load(),
            lead_master: shared.lead_master.load(),
            post_eq_80: shared.post_eq_80.load(),
            post_eq_240: shared.post_eq_240.load(),
            post_eq_750: shared.post_eq_750.load(),
            post_eq_2200: shared.post_eq_2200.load(),
            post_eq_6600: shared.post_eq_6600.load(),
            presence: shared.presence.load(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Preset {
    User,
    Clean,
    Crunch,
    Rhythm1,
    Rhythm2,
    Lead,
}

impl Preset {
    pub(crate) fn as_str<'a>(&'a self) -> &'a str {
        match self {
            Preset::User => "User",
            Preset::Clean => "Clean",
            Preset::Crunch => "Crunch",
            Preset::Rhythm1 => "Rhythm1",
            Preset::Rhythm2 => "Rhythm2",
            Preset::Lead => "Lead",
        }
    }

    pub(crate) fn get_params<'a>(&'a self) -> Option<&'a GUIParams> {
        match self {
            Preset::User => None,
            Preset::Clean => Some(&GUIParams::CLEAN),
            Preset::Crunch => Some(&GUIParams::CRUNCH),
            Preset::Rhythm1 => Some(&GUIParams::RHYTHM1),
            Preset::Rhythm2 => Some(&GUIParams::RHYTHM2),
            Preset::Lead => Some(&GUIParams::LEAD),
        }
    }
}

impl From<f32> for Preset {
    fn from(value: f32) -> Self {
        let value = value as u8;
        match value {
            0 => Self::User,
            1 => Self::Clean,
            2 => Self::Crunch,
            3 => Self::Rhythm1,
            4 => Self::Rhythm2,
            5 => Self::Lead,
            _ => Self::Rhythm1,
        }
    }
}

impl core::fmt::Display for Preset {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
