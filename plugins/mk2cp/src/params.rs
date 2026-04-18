use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering::*;
use clack_plugin::events::UnknownEvent;
use clack_plugin::events::spaces::CoreEventSpace;
use clack_plugin::plugin::PluginShared;
use clack_plugin::utils::ClapId;

use crate::atomic::AtomicF32;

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
}

unsafe impl Send for SharedParams {}
unsafe impl Sync for SharedParams {}

pub const DEFAULT_VOLUME1: f64 = 7.5;
pub const DEFAULT_TREBLE: f64 = 8.0;
pub const DEFAULT_BASS: f64 = 2.5;
pub const DEFAULT_MIDDLE: f64 = 3.3;
pub const DEFAULT_MASTER: f64 = 5.0;
pub const DEFAULT_LEAD_DRIVE: f64 = 5.0;
pub const DEFAULT_LEAD_MASTER: f64 = 5.0;

pub const DEFAULT_BASS_SHIFT: f64 = 0.0;
pub const DEFAULT_TREBLE_SHIFT: f64 = 1.0;
pub const DEFAULT_RHYTHM_BRIGHT: f64 = 0.0;
pub const DEFAULT_LEAD_BRIGHT: f64 = 1.0;
pub const DEFAULT_DEEP: f64 = 1.0;

pub const DEFAULT_LEAD: f64 = 1.0;
pub const DEFAULT_POST_EQ: f64 = 1.0;

use mk2cp_lib::post_eq::{
    DEFAULT_EQ80,
    DEFAULT_EQ240,
    DEFAULT_EQ750,
    DEFAULT_EQ2200,
    DEFAULT_EQ6600
};

impl SharedParams {
    pub const DEFAULT: Self = Self {
        volume1: AtomicF32::new(7.5),
        treble: AtomicF32::new(8.0),
        bass: AtomicF32::new(2.5),
        middle: AtomicF32::new(3.3),
        master: AtomicF32::new(5.0),
        lead_drive: AtomicF32::new(5.0),
        lead_master: AtomicF32::new(5.0),

        bass_shift: AtomicBool::new(false),
        treble_shift: AtomicBool::new(true),
        rhythm_bright: AtomicBool::new(false),
        lead_bright: AtomicBool::new(true),
        deep: AtomicBool::new(true),

        lead: AtomicBool::new(true),
        post_eq: AtomicBool::new(true),

        post_eq_80: AtomicF32::new(DEFAULT_EQ80 as f32),
        post_eq_240: AtomicF32::new(DEFAULT_EQ240 as f32),
        post_eq_750: AtomicF32::new(DEFAULT_EQ750 as f32),
        post_eq_2200: AtomicF32::new(DEFAULT_EQ2200 as f32),
        post_eq_6600: AtomicF32::new(DEFAULT_EQ6600 as f32),
    };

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

    pub fn toggle_lead(&self, active: bool) {
        self.lead.store(active, Relaxed);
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

pub struct LocalParams {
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
}

impl LocalParams {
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
        }
    }

    pub fn lead_channel(&mut self, active: bool) -> bool {
        let changed = active != self.lead;
        if changed { self.lead = active }
        changed
    }

    pub fn post_eq(&mut self, active: bool) -> bool {
        let changed = active != self.post_eq;
        if changed { self.post_eq = active }
        changed
    }

    pub fn set_volume1(&mut self, val: f32) -> bool {
        let changed = val != self.volume1;
        if changed { self.volume1 = val }
        changed
    }

    pub fn set_treble(&mut self, val: f32) -> bool {
        let changed = val != self.treble;
        if changed { self.treble = val }
        changed
    }

    pub fn set_bass(&mut self, val: f32) -> bool {
        let changed = val != self.bass;
        if changed { self.bass = val }
        changed
    }

    pub fn set_middle(&mut self, val: f32) -> bool {
        let changed = val != self.middle;
        if changed { self.middle = val }
        changed
    }

    pub fn set_lead_drive(&mut self, val: f32) -> bool {
        let changed = val != self.lead_drive;
        if changed { self.lead_drive = val }
        changed
    }

    pub fn set_lead_master(&mut self, val: f32) -> bool {
        let changed = val != self.lead_master;
        if changed { self.lead_master = val }
        changed
    }

    pub fn set_master(&mut self, val: f32) -> bool {
        let changed = val != self.master;
        if changed { self.master = val }
        changed
    }

    pub fn bass_shift(&mut self, active: bool) -> bool {
        let changed = active != self.bass_shift;
        if changed { self.bass_shift = active }
        changed
    }

    pub fn treble_shift(&mut self, active: bool) -> bool {
        let changed = active != self.treble_shift;
        if changed { self.treble_shift = active }
        changed
    }

    pub fn rhythm_bright(&mut self, active: bool) -> bool {
        let changed = active != self.rhythm_bright;
        if changed { self.rhythm_bright = active }
        changed
    }

    pub fn lead_bright(&mut self, active: bool) -> bool {
        let changed = active != self.lead_bright;
        if changed { self.lead_bright = active }
        changed
    }

    pub fn deep(&mut self, active: bool) -> bool {
        let changed = active != self.deep;
        if changed { self.deep = active }
        changed
    }

    pub fn set_80hz(&mut self, val: f32) -> bool {
        let changed = val != self.post_eq_80;
        if changed { self.post_eq_80 = val }
        changed
    }

    pub fn set_240hz(&mut self, val: f32) -> bool {
        let changed = val != self.post_eq_240;
        if changed { self.post_eq_240 = val }
        changed
    }

    pub fn set_750hz(&mut self, val: f32) -> bool {
        let changed = val != self.post_eq_750;
        if changed { self.post_eq_750 = val }
        changed
    }

    pub fn set_2200hz(&mut self, val: f32) -> bool {
        let changed = val != self.post_eq_2200;
        if changed { self.post_eq_2200 = val }
        changed
    }

    pub fn set_6600hz(&mut self, val: f32) -> bool {
        let changed = val != self.post_eq_6600;
        if changed { self.post_eq_6600 = val }
        changed
    }

    pub fn fetch_updates(&mut self, shared: &SharedParams) -> bool {
        let mut changed = false;

        changed |= self.set_volume1(shared.volume1.load());
        changed |= self.set_treble(shared.treble.load());
        changed |= self.set_bass(shared.bass.load());
        changed |= self.set_middle(shared.middle.load());
        changed |= self.set_master(shared.master.load());
        changed |= self.set_lead_drive(shared.lead_drive.load());
        changed |= self.set_lead_master(shared.lead_master.load());

        changed |= self.bass_shift(shared.bass_shift.load(Relaxed));
        changed |= self.treble_shift(shared.treble_shift.load(Relaxed));
        changed |= self.rhythm_bright(shared.rhythm_bright.load(Relaxed));
        changed |= self.lead_bright(shared.lead_bright.load(Relaxed));
        changed |= self.deep(shared.deep.load(Relaxed));

        changed |= self.lead_channel(shared.lead.load(Relaxed));
        changed |= self.post_eq(shared.post_eq.load(Relaxed));

        changed |= self.set_80hz(shared.post_eq_80.load());
        changed |= self.set_240hz(shared.post_eq_240.load());
        changed |= self.set_750hz(shared.post_eq_750.load());
        changed |= self.set_2200hz(shared.post_eq_2200.load());
        changed |= self.set_6600hz(shared.post_eq_6600.load());

        changed
    }

    #[inline]
    pub fn push_updates(&self, shared: &SharedParams) -> bool {
        let mut changed = false;

        changed |= shared.volume1.swap(self.volume1) != self.volume1;
        changed |= shared.treble.swap(self.treble) != self.treble;
        changed |= shared.bass.swap(self.bass) != self.bass;
        changed |= shared.middle.swap(self.middle) != self.middle;
        changed |= shared.master.swap(self.master) != self.master;
        changed |= shared.lead_drive.swap(self.lead_drive) != self.lead_drive;
        changed |= shared.lead_master.swap(self.lead_master) != self.lead_master;

        changed |= shared.bass_shift.swap(self.bass_shift, Relaxed) != self.bass_shift;
        changed |= shared.treble_shift.swap(self.treble_shift, Relaxed) != self.treble_shift;
        changed |= shared.rhythm_bright.swap(self.rhythm_bright, Relaxed) != self.rhythm_bright;
        changed |= shared.lead_bright.swap(self.lead_bright, Relaxed) != self.lead_bright;
        changed |= shared.deep.swap(self.deep, Relaxed) != self.deep;

        changed |= shared.lead.swap(self.lead, Relaxed) != self.lead;
        changed |= shared.post_eq.swap(self.post_eq, Relaxed) != self.post_eq;

        changed |= shared.post_eq_80.swap(self.post_eq_80) != self.post_eq_80;
        changed |= shared.post_eq_240.swap(self.post_eq_240) != self.post_eq_240;
        changed |= shared.post_eq_750.swap(self.post_eq_750) != self.post_eq_750;
        changed |= shared.post_eq_2200.swap(self.post_eq_2200) != self.post_eq_2200;
        changed |= shared.post_eq_6600.swap(self.post_eq_6600) != self.post_eq_6600;

        changed
    }

    pub fn handle_events(&mut self, event: &UnknownEvent) {
        if let Some(CoreEventSpace::ParamValue(e)) = event.as_core_event() {
            let val = e.value() as f32;
            let active = val == 1.0;

            match e.param_id().map(ClapId::get) {
                Some(0) => { self.set_volume1(val); }
                Some(1) => { self.set_treble(val); }
                Some(2) => { self.set_bass(val); }
                Some(3) => { self.set_middle(val); }
                Some(4) => { self.set_master(val); }
                Some(5) => { self.set_lead_drive(val); }
                Some(6) => { self.set_lead_master(val); }

                Some(7) => { self.bass_shift(active); }
                Some(8) => { self.treble_shift(active); }
                Some(9) => { self.rhythm_bright(active); }
                Some(10) => { self.lead_bright(active); }
                Some(11) => { self.deep(active); }

                Some(12) => { self.lead_channel(active); }
                Some(13) => { self.post_eq(active); }

                Some(14) => { self.set_80hz(val); }
                Some(15) => { self.set_240hz(val); }
                Some(16) => { self.set_750hz(val); }
                Some(17) => { self.set_2200hz(val); }
                Some(18) => { self.set_6600hz(val); }

                _ => {}
            }
        }
    }

    // pub fn send_param_events(&self, output_events: &mut OutputEvents) {
    // }
}
