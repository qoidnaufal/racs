use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering::Relaxed;

use clack_plugin::events::UnknownEvent;
use clack_plugin::events::spaces::CoreEventSpace;
use clack_plugin::utils::ClapId;
use clack_plugin::plugin::PluginShared;

use gui::atomic::AtomicF32;
use mna::components::triode::TriodeModel;
use sampler::OversamplingMode;

macro_rules! create_params {
    ($($param:ident),* $(,)?) => {
        #[derive(Clone, Copy, PartialEq, Eq)]
        pub(crate) enum Params {
            $($param,)*
        }

        impl Params {
            pub(crate) const fn id(self) -> ClapId {
                ClapId::new(self as u32)
            }
        }
    };
}

create_params!(
    Gain1,
    Gain2,
    Bass,
    Mid,
    Treble,
    Master1,
    Master2,
    Presence,
    Oversampling,
    TubeV1B,
    TubeV1A,
    TubeV2A,
    TubeV2B,
    // TubeV3B,
    // TubeV3A,
    // TubeV4B,
    // TubeV4A,
    Overdrive,
    Crunch,
    Bright,
);

pub(crate) struct AtomicParams {
    pub(crate) gain1: AtomicF32,
    pub(crate) gain2: AtomicF32,
    pub(crate) bass: AtomicF32,
    pub(crate) mid: AtomicF32,
    pub(crate) treble: AtomicF32,
    pub(crate) master1: AtomicF32,
    pub(crate) master2: AtomicF32,
    pub(crate) presence: AtomicF32,

    pub(crate) oversampling: AtomicF32,

    pub(crate) v1b: AtomicF32,
    pub(crate) v1a: AtomicF32,
    pub(crate) v2a: AtomicF32,
    pub(crate) v2b: AtomicF32,
    // pub(crate) v3b: AtomicF32,
    // pub(crate) v3a: AtomicF32,
    // pub(crate) v4b: AtomicF32,
    // pub(crate) v4a: AtomicF32,

    pub(crate) od: AtomicBool,
    pub(crate) crunch: AtomicBool,
    pub(crate) bright: AtomicBool,

    pub(crate) dirty: AtomicBool,
}

unsafe impl Send for AtomicParams {}
unsafe impl Sync for AtomicParams {}

impl AtomicParams {
    pub(crate) const fn new() -> Self {
        Self {
            gain1: AtomicF32::new(0.5),
            gain2: AtomicF32::new(0.5),
            bass: AtomicF32::new(0.5),
            mid: AtomicF32::new(0.5),
            treble: AtomicF32::new(0.5),
            master1: AtomicF32::new(0.5),
            master2: AtomicF32::new(0.5),
            presence: AtomicF32::new(0.5),
            oversampling: AtomicF32::new(0.0),
            v1b: AtomicF32::new(0.0),
            v1a: AtomicF32::new(0.0),
            v2a: AtomicF32::new(0.0),
            v2b: AtomicF32::new(0.0),
            // v3b: AtomicF32::new(0.0),
            // v3a: AtomicF32::new(0.0),
            // v4b: AtomicF32::new(0.0),
            // v4a: AtomicF32::new(0.0),
            od: AtomicBool::new(true),
            crunch: AtomicBool::new(false),
            bright: AtomicBool::new(false),
            dirty: AtomicBool::new(true),
        }
    }

    pub(crate) fn set_dirty(&self) {
        self.dirty.store(true, Relaxed);
    }

    pub(crate) fn set_gain1(&self, value: f32) {
        self.gain1.store(value);
    }

    pub(crate) fn set_gain2(&self, value: f32) {
        self.gain2.store(value);
    }

    pub(crate) fn set_bass(&self, value: f32) {
        self.bass.store(value);
    }

    pub(crate) fn set_mid(&self, value: f32) {
        self.mid.store(value);
    }

    pub(crate) fn set_treble(&self, value: f32) {
        self.treble.store(value);
    }

    pub(crate) fn set_master1(&self, value: f32) {
        self.master1.store(value);
    }

    pub(crate) fn set_master2(&self, value: f32) {
        self.master2.store(value);
    }

    pub(crate) fn set_presence(&self, value: f32) {
        self.presence.store(value);
    }

    pub(crate) fn set_oversampling(&self, value: f32) {
        self.oversampling.store(value);
    }

    pub(crate) fn set_v1b(&self, value: f32) {
        self.v1b.store(value);
    }

    pub(crate) fn set_v1a(&self, value: f32) {
        self.v1a.store(value);
    }

    pub(crate) fn set_v2a(&self, value: f32) {
        self.v2a.store(value);
    }

    pub(crate) fn set_v2b(&self, value: f32) {
        self.v2b.store(value);
    }

    // pub(crate) fn set_v3b(&self, value: f32) {
    //     self.v3b.store(value);
    // }

    // pub(crate) fn set_v3a(&self, value: f32) {
    //     self.v3a.store(value);
    // }

    // pub(crate) fn set_v4b(&self, value: f32) {
    //     self.v4b.store(value);
    // }

    // pub(crate) fn set_v4a(&self, value: f32) {
    //     self.v4a.store(value);
    // }

    pub(crate) fn toggle_overdrive(&self, active: bool) {
        self.od.store(active, Relaxed);
    }

    pub(crate) fn toggle_crunch(&self, active: bool) {
        self.crunch.store(active, Relaxed);
    }

    pub(crate) fn toggle_bright(&self, active: bool) {
        self.bright.store(active, Relaxed);
    }
}

pub struct SharedParams {
    pub(crate) inner: Arc<AtomicParams>,
}

impl SharedParams {
    pub(crate) fn new() -> Self {
        Self {
            inner: Arc::new(AtomicParams::new())
        }
    }

    pub(crate) fn is_dirty(&self) -> bool {
        self.inner.dirty.swap(false, Relaxed)
    }
}

impl PluginShared<'_> for SharedParams {}

pub(crate) struct GUIParams {
    pub(crate) gain1: f32,
    pub(crate) gain2: f32,
    pub(crate) bass: f32,
    pub(crate) mid: f32,
    pub(crate) treble: f32,
    pub(crate) master1: f32,
    pub(crate) master2: f32,
    pub(crate) presence: f32,

    pub(crate) oversampling: OversamplingMode,

    pub(crate) v1b: TriodeModel,
    pub(crate) v1a: TriodeModel,
    pub(crate) v2a: TriodeModel,
    pub(crate) v2b: TriodeModel,
    // pub(crate) v3b: TriodeModel,
    // pub(crate) v3a: TriodeModel,
    // pub(crate) v4b: TriodeModel,
    // pub(crate) v4a: TriodeModel,

    pub(crate) od: bool,
    pub(crate) crunch: bool,
    pub(crate) bright: bool,
}

impl GUIParams {
    pub(crate) fn from_atomic_params(src: &AtomicParams) -> Self {
        Self {
            gain1: src.gain1.load(),
            gain2: src.gain2.load(),
            bass: src.bass.load(),
            mid: src.mid.load(),
            treble: src.treble.load(),
            master1: src.master1.load(),
            master2: src.master2.load(),
            presence: src.presence.load(),
            oversampling: src.oversampling.load().into(),
            v1b: src.v1b.load().into(),
            v1a: src.v1a.load().into(),
            v2a: src.v2a.load().into(),
            v2b: src.v2b.load().into(),
            // v3b: src.v3b.load().into(),
            // v3a: src.v3a.load().into(),
            // v4b: src.v4b.load().into(),
            // v4a: src.v4a.load().into(),
            od: src.od.load(Relaxed),
            crunch: src.crunch.load(Relaxed),
            bright: src.bright.load(Relaxed),
        }
    }

    pub(crate) fn fetch_updates(&mut self, src: &AtomicParams) {
        self.gain1 = src.gain1.load();
        self.gain2 = src.gain2.load();
        self.bass = src.bass.load();
        self.mid = src.mid.load();
        self.treble = src.treble.load();
        self.master1 = src.master1.load();
        self.master2 = src.master2.load();
        self.presence = src.presence.load();
        self.oversampling = src.oversampling.load().into();
        self.v1b = src.v1b.load().into();
        self.v1a = src.v1a.load().into();
        self.v2a = src.v2a.load().into();
        self.v2b = src.v2b.load().into();
        // self.v3b = src.v3b.load().into();
        // self.v3a = src.v3a.load().into();
        // self.v4b = src.v4b.load().into();
        // self.v4a = src.v4a.load().into();
        self.od = src.od.load(Relaxed);
        self.crunch = src.crunch.load(Relaxed);
        self.bright = src.bright.load(Relaxed);
    }

    pub(crate) fn push_updates(&self, dst: &AtomicParams) {
        dst.gain1.store(self.gain1);
        dst.gain2.store(self.gain2);
        dst.bass.store(self.bass);
        dst.mid.store(self.mid);
        dst.treble.store(self.treble);
        dst.master1.store(self.master1);
        dst.master2.store(self.master2);
        dst.presence.store(self.presence);
        dst.oversampling.store(self.oversampling.into());
        dst.v1b.store(self.v1b as u32 as f32);
        dst.v1a.store(self.v1a as u32 as f32);
        dst.v2a.store(self.v2a as u32 as f32);
        dst.v2b.store(self.v2b as u32 as f32);
        // dst.v3b.store(self.v3b as u32 as f32);
        // dst.v3a.store(self.v3a as u32 as f32);
        // dst.v4b.store(self.v4b as u32 as f32);
        // dst.v4a.store(self.v4a as u32 as f32);
        dst.od.store(self.od, Relaxed);
        dst.crunch.store(self.crunch, Relaxed);
        dst.bright.store(self.bright, Relaxed);
    }

    pub(crate) fn handle_events(&mut self, event: &UnknownEvent) {
        if let Some(CoreEventSpace::ParamValue(e)) = event.as_core_event() {
            let val = e.value() as f32;
            let active = val == 1.0;

            match e.param_id().map(ClapId::get) {
                Some(0) => self.gain1 = val,
                Some(1) => self.gain2 = val,
                Some(2) => self.bass = val,
                Some(3) => self.mid = val,
                Some(4) => self.treble = val,
                Some(5) => self.master1 = val,
                Some(6) => self.master2 = val,
                Some(7) => self.presence = val,
                Some(8) => self.oversampling = val.into(),
                Some(9) => self.v1b = val.into(),
                Some(10) => self.v1a = val.into(),
                Some(11) => self.v2a = val.into(),
                Some(12) => self.v2b = val.into(),
                // Some(13) => self.v3b = val.into(),
                // Some(14) => self.v3a = val.into(),
                // Some(15) => self.v4b = val.into(),
                // Some(16) => self.v4a = val.into(),
                Some(13) => self.od = active,
                Some(14) => self.crunch = active,
                Some(15) => self.bright = active,
                _ => {},
            }
        }
    }
}

pub(crate) struct AudioParams {
    pub(crate) gain1: f32,
    pub(crate) gain2: f32,
    pub(crate) bass: f32,
    pub(crate) mid: f32,
    pub(crate) treble: f32,
    pub(crate) master1: f32,
    pub(crate) master2: f32,
    pub(crate) presence: f32,
}

impl AudioParams {
    pub(crate) fn from_atomic_params(src: &AtomicParams) -> Self {
        Self {
            gain1: src.gain1.load(),
            gain2: src.gain2.load(),
            bass: src.bass.load(),
            mid: src.mid.load(),
            treble: src.treble.load(),
            master1: src.master1.load(),
            master2: src.master2.load(),
            presence: src.presence.load(),
        }
    }
}
