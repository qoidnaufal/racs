use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering::*;

use clack_plugin::events::UnknownEvent;
use clack_plugin::events::spaces::CoreEventSpace;
use clack_plugin::plugin::PluginShared;
use clack_plugin::utils::ClapId;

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
    Attack,
    Decay,
    Sustain,
    Release,
);

pub struct SharedParams {
    pub attack: AtomicF32,
    pub decay: AtomicF32,
    pub sustain: AtomicF32,
    pub release: AtomicF32,
    pub dirty: AtomicBool,
}

unsafe impl Send for SharedParams {}
unsafe impl Sync for SharedParams {}

macro_rules! impl_shared_f32 {
    ($($update:ident, $param:ident);* $(;)?) => {
        $(
            pub(crate) fn $update(&self, value: f32) {
                self.$param.store(value);
            }
        )*
    };
}

impl SharedParams {
    pub const DEFAULT: Self = Self {
        attack: AtomicF32::new(0.5),
        decay: AtomicF32::new(0.1),
        sustain: AtomicF32::new(1.0),
        release: AtomicF32::new(0.5),
        dirty: AtomicBool::new(false)
    };

    pub fn set_dirty(&self) {
        self.dirty.store(true, Relaxed);
    }

    impl_shared_f32!(
        set_attack, attack;
        set_decay, decay;
        set_sustain, sustain;
        set_release, release;
    );

    pub fn store_events(&self, event: &UnknownEvent) {
        if let Some(CoreEventSpace::ParamValue(e)) = event.as_core_event() {
            let val = e.value() as f32;

            match e.param_id().map(ClapId::get) {
                Some(0) => self.set_attack(val),
                Some(1) => self.set_decay(val),
                Some(2) => self.set_sustain(val),
                Some(3) => self.set_release(val),

                _ => {}
            }

            self.set_dirty();
        }
    }
}

impl Default for SharedParams {
    fn default() -> Self {
        Self::DEFAULT
    }
}

pub struct AdsrSharedParams {
    pub params: Arc<SharedParams>,
}

impl AdsrSharedParams {
    pub fn new() -> Self {
        Self {
            params: Arc::new(SharedParams::DEFAULT),
        }
    }
}

impl PluginShared<'_> for AdsrSharedParams {}

#[derive(Default, Clone, Copy)]
pub struct Envelope {
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
}

impl Envelope {
    pub fn from_shared_params(shared: &SharedParams) -> Self {
        Self {
            attack: shared.attack.load(),
            decay: shared.decay.load(),
            sustain: shared.sustain.load(),
            release: shared.release.load(),
        }
    }

    pub fn fetch_updates(&mut self, shared: &SharedParams) {
        self.attack = shared.attack.load();
        self.decay = shared.decay.load();
        self.sustain = shared.sustain.load();
        self.release = shared.release.load();
    }

    pub fn push_updates(&self, shared: &SharedParams) {
        shared.attack.store(self.attack);
        shared.decay.store(self.decay);
        shared.sustain.store(self.sustain);
        shared.release.store(self.release);
    }

    pub fn handle_events(&mut self, event: &UnknownEvent) {
        if let Some(CoreEventSpace::ParamValue(e)) = event.as_core_event() {
            let val = e.value() as f32;

            match e.param_id().map(ClapId::get) {
                Some(0) => self.attack = val,
                Some(1) => self.decay = val,
                Some(2) => self.sustain = val,
                Some(3) => self.release = val,

                _ => {}
            }
        }
    }
}
