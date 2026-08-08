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

// macro_rules! create_params {
//     ($($param:ident),* $(,)?) => {
//         #[derive(Clone, Copy, PartialEq, Eq)]
//         pub(crate) enum Params {
//             $($param,)*
//         }

//         impl Params {
//             pub(crate) const fn id(self) -> ClapId {
//                 ClapId::new(self as u32)
//             }
//         }
//     };
// }

// create_params!(
//     Volume1,
//     Treble,
//     Bass,
//     Middle,
//     Master,
//     LeadDrive,
//     LeadMaster,
//     Hz80,
//     Hz240,
//     Hz750,
//     Hz22k,
//     Hz66k,
//     Presence,
//     Oversampling,
//     TubeV1A,
//     TubeV1B,
//     TubeV4A,
//     TubeV3B,
//     TubeV2B,
//     TubeV2A,
//     TrebleShift,
//     BassShift,
//     Bright,
//     LeadBright,
//     Deep,
//     Lead,
//     PostEq,
// );

pub const VOLUME_ID: ClapId = ClapId::new(0);
pub const TREBLE_ID: ClapId = ClapId::new(1);
pub const BASS_ID: ClapId = ClapId::new(2);
pub const MIDDLE_ID: ClapId = ClapId::new(3);
pub const MASTER1_ID: ClapId = ClapId::new(4);
pub const LEAD_DRIVE_ID: ClapId = ClapId::new(5);
pub const LEAD_MASTER_ID: ClapId = ClapId::new(6);

pub const BASS_SHIFT_ID: ClapId = ClapId::new(7);
pub const TREBLE_SHIFT_ID: ClapId = ClapId::new(8);
pub const RHYTHM_BRIGHT_ID: ClapId = ClapId::new(9);
pub const LEAD_BRIGHT_ID: ClapId = ClapId::new(10);
pub const DEEP_ID: ClapId = ClapId::new(11);

pub const LEAD_ID: ClapId = ClapId::new(12);
pub const POST_EQ_ID: ClapId = ClapId::new(13);

pub const POST_EQ80_ID: ClapId = ClapId::new(14);
pub const POST_EQ240_ID: ClapId = ClapId::new(15);
pub const POST_EQ750_ID: ClapId = ClapId::new(16);
pub const POST_EQ2200_ID: ClapId = ClapId::new(17);
pub const POST_EQ6600_ID: ClapId = ClapId::new(18);

pub const OVERSAMPLING_ID: ClapId = ClapId::new(19);

pub const TUBE_SWAP_V1A: ClapId = ClapId::new(20);
pub const TUBE_SWAP_V1B: ClapId = ClapId::new(21);
pub const TUBE_SWAP_V3B: ClapId = ClapId::new(22);
pub const TUBE_SWAP_V4A: ClapId = ClapId::new(23);
pub const TUBE_SWAP_V2A: ClapId = ClapId::new(24);
pub const TUBE_SWAP_V2B: ClapId = ClapId::new(25);

pub const PRESENCE: ClapId = ClapId::new(26);

pub struct SharedParams {
    pub volume1: AtomicF32,
    pub treble: AtomicF32,
    pub bass: AtomicF32,
    pub middle: AtomicF32,
    pub master: AtomicF32,
    pub lead_drive: AtomicF32,
    pub lead_master: AtomicF32,

    pub bass_shift: AtomicBool,
    pub treble_shift: AtomicBool,
    pub rhythm_bright: AtomicBool,
    pub lead_bright: AtomicBool,
    pub deep: AtomicBool,

    pub lead: AtomicBool,
    pub post_eq: AtomicBool,

    pub post_eq_80: AtomicF32,
    pub post_eq_240: AtomicF32,
    pub post_eq_750: AtomicF32,
    pub post_eq_2200: AtomicF32,
    pub post_eq_6600: AtomicF32,

    pub oversampling: AtomicF32,

    pub v1a: AtomicF32,
    pub v1b: AtomicF32,
    pub v3b: AtomicF32,
    pub v4a: AtomicF32,
    pub v2a: AtomicF32,
    pub v2b: AtomicF32,

    pub presence: AtomicF32,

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

impl SharedParams {
    pub const DEFAULT: Self = Self {
        volume1: AtomicF32::new(DEFAULT_VOLUME1 as f32),
        treble: AtomicF32::new(DEFAULT_TREBLE as f32),
        bass: AtomicF32::new(DEFAULT_BASS as f32),
        middle: AtomicF32::new(DEFAULT_MIDDLE as f32),
        master: AtomicF32::new(DEFAULT_MASTER as f32),
        lead_drive: AtomicF32::new(DEFAULT_LEAD_DRIVE as f32),
        lead_master: AtomicF32::new(DEFAULT_LEAD_MASTER as f32),

        bass_shift: AtomicBool::new(DEFAULT_BASS_SHIFT),
        treble_shift: AtomicBool::new(DEFAULT_TREBLE_SHIFT),
        rhythm_bright: AtomicBool::new(DEFAULT_RHYTHM_BRIGHT),
        lead_bright: AtomicBool::new(DEFAULT_LEAD_BRIGHT),
        deep: AtomicBool::new(DEFAULT_DEEP),

        lead: AtomicBool::new(DEFAULT_LEAD),
        post_eq: AtomicBool::new(DEFAULT_POST_EQ),

        post_eq_80: AtomicF32::new(DEFAULT_EQ80 as f32),
        post_eq_240: AtomicF32::new(DEFAULT_EQ240 as f32),
        post_eq_750: AtomicF32::new(DEFAULT_EQ750 as f32),
        post_eq_2200: AtomicF32::new(DEFAULT_EQ2200 as f32),
        post_eq_6600: AtomicF32::new(DEFAULT_EQ6600 as f32),

        oversampling: AtomicF32::new(0.0),

        v1a: AtomicF32::new(0.0),
        v1b: AtomicF32::new(0.0),
        v3b: AtomicF32::new(0.0),
        v4a: AtomicF32::new(0.0),
        v2a: AtomicF32::new(0.0),
        v2b: AtomicF32::new(0.0),

        presence: AtomicF32::new(0.5),

        dirty: AtomicBool::new(true)
    };

    pub fn set_dirty(&self) {
        self.dirty.store(true, Relaxed);
    }

    pub fn set_oversampling(&self, value: f32) {
        self.oversampling.store(value);
    }

    pub fn set_volume1(&self, value: f32) {
        self.volume1.store(value);
    }

    pub fn set_treble(&self, value: f32) {
        self.treble.store(value);
    }

    pub fn set_bass(&self, value: f32) {
        self.bass.store(value);
    }

    pub fn set_middle(&self, value: f32) {
        self.middle.store(value);
    }

    pub fn set_master(&self, value: f32) {
        self.master.store(value);
    }

    pub fn set_lead_drive(&self, value: f32) {
        self.lead_drive.store(value);
    }

    pub fn set_lead_master(&self, value: f32) {
        self.lead_master.store(value);
    }

    pub fn toggle_post_eq(&self, active: bool) {
        self.post_eq.store(active, Relaxed);
    }

    pub fn toggle_bass_shift(&self, active: bool) {
        self.bass_shift.store(active, Relaxed);
    }

    pub fn toggle_treble_shift(&self, active: bool) {
        self.treble_shift.store(active, Relaxed);
    }

    pub fn toggle_rhythm_bright(&self, active: bool) {
        self.rhythm_bright.store(active, Relaxed);
    }

    pub fn toggle_lead_bright(&self, active: bool) {
        self.lead_bright.store(active, Relaxed);
    }

    pub fn toggle_lead(&self, active: bool) {
        self.lead.store(active, Relaxed);
    }

    pub fn toggle_deep(&self, active: bool) {
        self.deep.store(active, Relaxed);
    }

    pub fn set_80hz(&self, value: f32) {
        self.post_eq_80.store(value);
    }

    pub fn set_240hz(&self, value: f32) {
        self.post_eq_240.store(value);
    }

    pub fn set_750hz(&self, value: f32) {
        self.post_eq_750.store(value);
    }

    pub fn set_2200hz(&self, value: f32) {
        self.post_eq_2200.store(value);
    }

    pub fn set_6600hz(&self, value: f32) {
        self.post_eq_6600.store(value);
    }

    pub fn set_v1a(&self, value: f32) {
        self.v1a.store(value);
    }

    pub fn set_v1b(&self, value: f32) {
        self.v1b.store(value);
    }

    pub fn set_v3b(&self, value: f32) {
        self.v3b.store(value);
    }

    pub fn set_v4a(&self, value: f32) {
        self.v4a.store(value);
    }

    pub fn set_v2a(&self, value: f32) {
        self.v2a.store(value);
    }

    pub fn set_v2b(&self, value: f32) {
        self.v2b.store(value);
    }

    pub fn set_presence(&self, value: f32) {
        self.presence.store(value);
    }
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

    pub presence: f32,
}

impl GUIParams {
    pub fn from_shared_params(shared: &SharedParams) -> Self {
        Self {
            volume1: shared.volume1.load(),
            treble: shared.treble.load(),
            bass: shared.bass.load(),
            middle: shared.middle.load(),
            master: shared.master.load(),
            lead_drive: shared.lead_drive.load(),
            lead_master: shared.lead_master.load(),
            bass_shift: shared.bass_shift.load(Relaxed),
            treble_shift: shared.treble_shift.load(Relaxed),
            rhythm_bright: shared.rhythm_bright.load(Relaxed),
            lead_bright: shared.lead_bright.load(Relaxed),
            deep: shared.deep.load(Relaxed),

            lead: shared.lead.load(Relaxed),
            post_eq: shared.post_eq.load(Relaxed),

            post_eq_80: shared.post_eq_80.load(),
            post_eq_240: shared.post_eq_240.load(),
            post_eq_750: shared.post_eq_750.load(),
            post_eq_2200: shared.post_eq_2200.load(),
            post_eq_6600: shared.post_eq_6600.load(),

            oversampling: shared.oversampling.load().into(),

            v1a: shared.v1a.load().into(),
            v1b: shared.v1b.load().into(),
            v3b: shared.v3b.load().into(),
            v4a: shared.v4a.load().into(),
            v2a: shared.v2a.load().into(),
            v2b: shared.v2b.load().into(),

            presence: shared.presence.load(),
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

        self.bass_shift = shared.bass_shift.load(Relaxed);
        self.treble_shift = shared.treble_shift.load(Relaxed);
        self.rhythm_bright = shared.rhythm_bright.load(Relaxed);
        self.lead_bright = shared.lead_bright.load(Relaxed);
        self.deep = shared.deep.load(Relaxed);

        self.lead = shared.lead.load(Relaxed);
        self.post_eq = shared.post_eq.load(Relaxed);

        self.post_eq_80 = shared.post_eq_80.load();
        self.post_eq_240 = shared.post_eq_240.load();
        self.post_eq_750 = shared.post_eq_750.load();
        self.post_eq_2200 = shared.post_eq_2200.load();
        self.post_eq_6600 = shared.post_eq_6600.load();

        self.oversampling = shared.oversampling.load().into();

        self.v1a = shared.v1a.load().into();
        self.v1b = shared.v1b.load().into();
        self.v3b = shared.v3b.load().into();
        self.v4a = shared.v4a.load().into();
        self.v2a = shared.v2a.load().into();
        self.v2b = shared.v2b.load().into();

        self.presence = shared.presence.load();
    }

    pub fn push_updates(&self, shared: &SharedParams) {
        shared.volume1.store(self.volume1);
        shared.treble.store(self.treble);
        shared.bass.store(self.bass);
        shared.middle.store(self.middle);
        shared.master.store(self.master);
        shared.lead_drive.store(self.lead_drive);
        shared.lead_master.store(self.lead_master);

        shared.bass_shift.store(self.bass_shift, Relaxed);
        shared.treble_shift.store(self.treble_shift, Relaxed);
        shared.rhythm_bright.store(self.rhythm_bright, Relaxed);
        shared.lead_bright.store(self.lead_bright, Relaxed);
        shared.deep.store(self.deep, Relaxed);

        shared.lead.store(self.lead, Relaxed);
        shared.post_eq.store(self.post_eq, Relaxed);

        shared.post_eq_80.store(self.post_eq_80);
        shared.post_eq_240.store(self.post_eq_240);
        shared.post_eq_750.store(self.post_eq_750);
        shared.post_eq_2200.store(self.post_eq_2200);
        shared.post_eq_6600.store(self.post_eq_6600);

        shared.oversampling.store(self.oversampling.into());

        shared.v1a.store(self.v1a as u32 as f32);
        shared.v1b.store(self.v1b as u32 as f32);
        shared.v3b.store(self.v3b as u32 as f32);
        shared.v4a.store(self.v4a as u32 as f32);
        shared.v2a.store(self.v2a as u32 as f32);
        shared.v2b.store(self.v2b as u32 as f32);

        shared.presence.store(self.presence);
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

                Some(7) => self.bass_shift = active,
                Some(8) => self.treble_shift = active,
                Some(9) => self.rhythm_bright = active,
                Some(10) => self.lead_bright = active,
                Some(11) => self.deep = active,

                Some(12) => self.lead = active,
                Some(13) => self.post_eq = active,

                Some(14) => self.post_eq_80 = val,
                Some(15) => self.post_eq_240 = val,
                Some(16) => self.post_eq_750 = val,
                Some(17) => self.post_eq_2200 = val,
                Some(18) => self.post_eq_6600 = val,

                Some(19) => self.oversampling = val.into(),

                Some(20) => self.v1a = val.into(),
                Some(21) => self.v1b = val.into(),
                Some(22) => self.v3b = val.into(),
                Some(23) => self.v4a = val.into(),
                Some(24) => self.v2a = val.into(),
                Some(25) => self.v2b = val.into(),

                Some(26) => self.presence = val,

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
