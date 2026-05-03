use std::sync::Arc;
use core::sync::atomic::AtomicBool;
use core::sync::atomic::Ordering::Relaxed;
use clack_plugin::utils::ClapId;
use mocca_lib::Channel;

use crate::atomic::AtomicF32;

pub const GAIN1_ID: ClapId = ClapId::new(0);
pub const MASTER1_ID: ClapId = ClapId::new(1);
pub const TREBLE1_ID: ClapId = ClapId::new(2);
pub const MIDDLE1_ID: ClapId = ClapId::new(3);
pub const BASS1_ID: ClapId = ClapId::new(4);
pub const POST_EQ_SELECT1_ID: ClapId = ClapId::new(5);
pub const BRIGHT1_ID: ClapId = ClapId::new(6);
pub const TREBLE_SHIFT1_ID: ClapId = ClapId::new(7);
pub const BASS_SHIFT1_ID: ClapId = ClapId::new(8);

pub const GAIN2_ID: ClapId = ClapId::new(9);
pub const MASTER2_ID: ClapId = ClapId::new(10);
pub const TREBLE2_ID: ClapId = ClapId::new(11);
pub const MIDDLE2_ID: ClapId = ClapId::new(12);
pub const BASS2_ID: ClapId = ClapId::new(13);
pub const POST_EQ_SELECT2_ID: ClapId = ClapId::new(14);
pub const BRIGHT2_ID: ClapId = ClapId::new(15);
pub const TREBLE_SHIFT2_ID: ClapId = ClapId::new(16);
pub const BASS_SHIFT2_ID: ClapId = ClapId::new(17);

pub const GAIN3_ID: ClapId = ClapId::new(18);
pub const MASTER3_ID: ClapId = ClapId::new(19);
pub const TREBLE3_ID: ClapId = ClapId::new(20);
pub const MIDDLE3_ID: ClapId = ClapId::new(21);
pub const BASS3_ID: ClapId = ClapId::new(22);
pub const POST_EQ_SELECT3_ID: ClapId = ClapId::new(23);
pub const BRIGHT3_ID: ClapId = ClapId::new(24);
pub const TREBLE_SHIFT3_ID: ClapId = ClapId::new(25);
pub const BASS_SHIFT3_ID: ClapId = ClapId::new(26);

pub const POST_EQ1_ACTIVE_ID: ClapId = ClapId::new(27);
pub const EQ1_80_ID: ClapId = ClapId::new(28);
pub const EQ1_240_ID: ClapId = ClapId::new(29);
pub const EQ1_750_ID: ClapId = ClapId::new(30);
pub const EQ1_2200_ID: ClapId = ClapId::new(31);
pub const EQ1_6600_ID: ClapId = ClapId::new(32);

pub const POST_EQ2_ACTIVE_ID: ClapId = ClapId::new(33);
pub const EQ2_80_ID: ClapId = ClapId::new(34);
pub const EQ2_240_ID: ClapId = ClapId::new(35);
pub const EQ2_750_ID: ClapId = ClapId::new(36);
pub const EQ2_2200_ID: ClapId = ClapId::new(37);
pub const EQ2_6600_ID: ClapId = ClapId::new(38);

pub const ACTIVE_CHANNEL_ID: ClapId = ClapId::new(39);
pub const OUTPUT_ID: ClapId = ClapId::new(40);

pub struct ChannelSharedParams {
    pub gain: AtomicF32,
    pub master: AtomicF32,
    pub treble: AtomicF32,
    pub middle: AtomicF32,
    pub bass: AtomicF32,
    pub bright: AtomicBool,
    pub treble_shift: AtomicBool,
    pub bass_shift: AtomicBool,
    /// which PostEQ being used (0 or 1)
    pub post_eq: AtomicF32,
}

pub struct EQSharedParams {
    pub active: AtomicBool,
    pub eq_80: AtomicF32,
    pub eq_240: AtomicF32,
    pub eq_750: AtomicF32,
    pub eq_2200: AtomicF32,
    pub eq_6600: AtomicF32,
}

pub struct SharedParams {
    pub channel1: ChannelSharedParams,
    pub channel2: ChannelSharedParams,
    pub channel3: ChannelSharedParams,
    pub eq1: EQSharedParams,
    pub eq2: EQSharedParams,
    pub active_channel: AtomicF32,
    pub output: AtomicF32,
}

#[derive(Clone)]
pub struct PluginSharedParams {
    pub inner: Arc<SharedParams>
}

unsafe impl Send for ChannelSharedParams {}
unsafe impl Sync for ChannelSharedParams {}
unsafe impl Send for EQSharedParams {}
unsafe impl Sync for EQSharedParams {}
unsafe impl Send for SharedParams {}
unsafe impl Sync for SharedParams {}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PostEQSelect {
    PostEQ1 = 0,
    PostEQ2 = 1,
}

impl From<f32> for PostEQSelect {
    fn from(value: f32) -> Self {
        match value {
            0.0 => Self::PostEQ1,
            1.0 => Self::PostEQ2,
            _ => unreachable!()
        }
    }
}

#[derive(Clone)]
pub struct ChannelLocalParams {
    pub gain: f32,
    pub master: f32,
    pub treble: f32,
    pub middle: f32,
    pub bass: f32,
    pub post_eq: PostEQSelect,
    pub treble_shift: bool,
    pub bass_shift: bool,
    pub bright: bool,
}

#[derive(Clone)]
pub struct EQLocalParams {
    pub active: bool,
    pub eq_80: f32,
    pub eq_240: f32,
    pub eq_750: f32,
    pub eq_2200: f32,
    pub eq_6600: f32,
}

#[derive(Clone)]
pub struct LocalParams {
    pub channel1: ChannelLocalParams,
    pub channel2: ChannelLocalParams,
    pub channel3: ChannelLocalParams,
    pub eq1: EQLocalParams,
    pub eq2: EQLocalParams,
    pub output: f32,
    pub channel: Channel,
}

pub struct CachedParams {
    /// 0: gain, 1: master,
    /// 2: treble, 3: middle, 4: bass,
    pub channel1: [f32; 5],
    /// 0: gain, 1: master,
    /// 2: treble, 3: middle, 4: bass,
    pub channel2: [f32; 5],
    /// 0: gain, 1: master,
    /// 2: treble, 3: middle, 4: bass,
    pub channel3: [f32; 5],
    pub eq_select: [PostEQSelect; 3],
    pub eq1: [f32; 5],
    pub eq2: [f32; 5],
    pub output: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChannelDirtyParams {
    None,
    Gain,
    Master,
    Treble,
    Middle,
    Bass,
    PostEQSelect,
    Bright,
    TrebleShift,
    BassShift,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PostEQDirtyParams {
    None,
    PostEQActive,
    PostEQ80,
    PostEQ240,
    PostEQ750,
    PostEQ2200,
    PostEQ6600,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OtherDirtyParams {
    None,
    ChannelSelect,
    Output,
}

impl ChannelSharedParams {
    pub const DEFAULT: Self = Self {
        gain: AtomicF32::new(0.75),
        master: AtomicF32::new(0.5),
        treble: AtomicF32::new(0.8),
        middle: AtomicF32::new(0.33),
        bass: AtomicF32::new(0.25),
        treble_shift: AtomicBool::new(false),
        bass_shift: AtomicBool::new(false),
        bright: AtomicBool::new(false),
        post_eq: AtomicF32::new(0.0),
    };
}

impl SharedParams {
    pub const DEFAULT: Self = Self {
        channel1: ChannelSharedParams::DEFAULT,
        channel2: ChannelSharedParams::DEFAULT,
        channel3: ChannelSharedParams {
            gain: AtomicF32::new(0.5),
            treble_shift: AtomicBool::new(true),
            bright: AtomicBool::new(false),
            post_eq: AtomicF32::new(2.0),
            ..ChannelSharedParams::DEFAULT
        },
        eq1: EQSharedParams {
            active: AtomicBool::new(false),
            eq_80: AtomicF32::new(0.5),
            eq_240: AtomicF32::new(0.5),
            eq_750: AtomicF32::new(0.5),
            eq_2200: AtomicF32::new(0.5),
            eq_6600: AtomicF32::new(0.5),
        },
        eq2: EQSharedParams {
            active: AtomicBool::new(true),
            eq_80: AtomicF32::new(0.75),
            eq_240: AtomicF32::new(0.5),
            eq_750: AtomicF32::new(0.208),
            eq_2200: AtomicF32::new(0.625),
            eq_6600: AtomicF32::new(0.68),
        },
        active_channel: AtomicF32::new(2.0),
        output: AtomicF32::new(0.5),
    };

    #[inline]
    pub fn set_channel(&self, value: f32) {
        self.active_channel.store(value);
    }

    #[inline]
    pub fn set_output(&self, value: f32) {
        self.output.store(value);
    }

    // ================================================================
    // Channel1
    // ================================================================

    #[inline]
    pub fn set_gain1(&self, value: f32) {
        self.channel1.gain.store(value);
    }

    #[inline]
    pub fn set_master1(&self, value: f32) {
        self.channel1.master.store(value);
    }

    #[inline]
    pub fn set_treble1(&self, value: f32) {
        self.channel1.treble.store(value);
    }

    #[inline]
    pub fn set_middle1(&self, value: f32) {
        self.channel1.middle.store(value);
    }

    #[inline]
    pub fn set_bass1(&self, value: f32) {
        self.channel1.bass.store(value);
    }

    #[inline]
    pub fn toggle_bright1(&self, active: bool) {
        self.channel1.bright.store(active, Relaxed);
    }

    #[inline]
    pub fn toggle_treble_shift1(&self, active: bool) {
        self.channel1.treble_shift.store(active, Relaxed);
    }

    #[inline]
    pub fn toggle_bass_shift1(&self, active: bool) {
        self.channel1.bass_shift.store(active, Relaxed);
    }

    #[inline]
    pub fn select_post_eq1(&self, value: f32) {
        self.channel1.post_eq.store(value);
    }

    // ================================================================
    // Channel2
    // ================================================================

    #[inline]
    pub fn set_gain2(&self, value: f32) {
        self.channel2.gain.store(value);
    }

    #[inline]
    pub fn set_master2(&self, value: f32) {
        self.channel2.master.store(value);
    }

    #[inline]
    pub fn set_treble2(&self, value: f32) {
        self.channel2.treble.store(value);
    }

    #[inline]
    pub fn set_middle2(&self, value: f32) {
        self.channel2.middle.store(value);
    }

    #[inline]
    pub fn set_bass2(&self, value: f32) {
        self.channel2.bass.store(value);
    }

    #[inline]
    pub fn toggle_bright2(&self, active: bool) {
        self.channel2.bright.store(active, Relaxed);
    }

    #[inline]
    pub fn toggle_treble_shift2(&self, active: bool) {
        self.channel2.treble_shift.store(active, Relaxed);
    }

    #[inline]
    pub fn toggle_bass_shift2(&self, active: bool) {
        self.channel2.bass_shift.store(active, Relaxed);
    }

    #[inline]
    pub fn select_post_eq2(&self, value: f32) {
        self.channel2.post_eq.store(value);
    }

    // ================================================================
    // Channel3
    // ================================================================

    #[inline]
    pub fn set_gain3(&self, value: f32) {
        self.channel3.gain.store(value);
    }

    #[inline]
    pub fn set_master3(&self, value: f32) {
        self.channel3.master.store(value);
    }

    #[inline]
    pub fn set_treble3(&self, value: f32) {
        self.channel3.treble.store(value);
    }

    #[inline]
    pub fn set_middle3(&self, value: f32) {
        self.channel3.middle.store(value);
    }

    #[inline]
    pub fn set_bass3(&self, value: f32) {
        self.channel3.bass.store(value);
    }

    #[inline]
    pub fn toggle_bright3(&self, active: bool) {
        self.channel3.bright.store(active, Relaxed);
    }

    #[inline]
    pub fn toggle_treble_shift3(&self, active: bool) {
        self.channel3.treble_shift.store(active, Relaxed);
    }

    #[inline]
    pub fn toggle_bass_shift3(&self, active: bool) {
        self.channel3.bass_shift.store(active, Relaxed);
    }

    #[inline]
    pub fn select_post_eq3(&self, value: f32) {
        self.channel3.post_eq.store(value);
    }

    // ================================================================
    // PostEQ1
    // ================================================================

    #[inline]
    pub fn toggle_post_eq1(&self, active: bool) {
        self.eq1.active.store(active, Relaxed);
    }

    #[inline]
    pub fn set_80a(&self, value: f32) {
        self.eq1.eq_80.store(value);
    }

    #[inline]
    pub fn set_240a(&self, value: f32) {
        self.eq1.eq_240.store(value);
    }

    #[inline]
    pub fn set_750a(&self, value: f32) {
        self.eq1.eq_750.store(value);
    }

    #[inline]
    pub fn set_2200a(&self, value: f32) {
        self.eq1.eq_2200.store(value);
    }

    #[inline]
    pub fn set_6600a(&self, value: f32) {
        self.eq1.eq_6600.store(value);
    }

    // ================================================================
    // PostEQ2
    // ================================================================

    #[inline]
    pub fn toggle_post_eq2(&self, active: bool) {
        self.eq2.active.store(active, Relaxed);
    }

    #[inline]
    pub fn set_80b(&self, value: f32) {
        self.eq2.eq_80.store(value);
    }

    #[inline]
    pub fn set_240b(&self, value: f32) {
        self.eq2.eq_240.store(value);
    }

    #[inline]
    pub fn set_750b(&self, value: f32) {
        self.eq2.eq_750.store(value);
    }

    #[inline]
    pub fn set_2200b(&self, value: f32) {
        self.eq2.eq_2200.store(value);
    }

    #[inline]
    pub fn set_6600b(&self, value: f32) {
        self.eq2.eq_6600.store(value);
    }
}

impl ChannelLocalParams {
    #[inline]
    pub fn from_shared_params(shared: &ChannelSharedParams) -> Self {
        Self {
            gain: shared.gain.load(),
            master: shared.master.load(),
            treble: shared.treble.load(),
            middle: shared.middle.load(),
            bass: shared.bass.load(),
            treble_shift: shared.treble_shift.load(Relaxed),
            bass_shift: shared.bass_shift.load(Relaxed),
            bright: shared.bright.load(Relaxed),
            post_eq: shared.post_eq.load().into(),
        }
    }
}

impl EQLocalParams {
    #[inline]
    pub fn from_shared_params(shared: &EQSharedParams) -> Self {
        Self {
            active: shared.active.load(Relaxed),
            eq_80: shared.eq_80.load(),
            eq_240: shared.eq_240.load(),
            eq_750: shared.eq_750.load(),
            eq_2200: shared.eq_2200.load(),
            eq_6600: shared.eq_6600.load(),
        }
    }
}

impl LocalParams {
    #[inline]
    pub fn from_shared_params(shared: &SharedParams) -> Self {
        Self {
            channel1: ChannelLocalParams::from_shared_params(&shared.channel1),
            channel2: ChannelLocalParams::from_shared_params(&shared.channel2),
            channel3: ChannelLocalParams::from_shared_params(&shared.channel3),
            eq1: EQLocalParams::from_shared_params(&shared.eq1),
            eq2: EQLocalParams::from_shared_params(&shared.eq2),
            output: shared.output.load(),
            channel: shared.active_channel.load().into()
        }
    }
}

impl CachedParams {
    #[inline]
    pub fn from_shared_params(shared: &SharedParams) -> Self {
        Self {
            channel1: [
                shared.channel1.gain.load(),
                shared.channel1.master.load(),
                shared.channel1.treble.load(),
                shared.channel1.middle.load(),
                shared.channel1.bass.load(),
            ],
            channel2: [
                shared.channel2.gain.load(),
                shared.channel2.master.load(),
                shared.channel2.treble.load(),
                shared.channel2.middle.load(),
                shared.channel2.bass.load(),
            ],
            channel3: [
                shared.channel3.gain.load(),
                shared.channel3.master.load(),
                shared.channel3.treble.load(),
                shared.channel3.middle.load(),
                shared.channel3.bass.load(),
            ],
            eq_select: [
                shared.channel1.post_eq.load().into(),
                shared.channel2.post_eq.load().into(),
                shared.channel3.post_eq.load().into(),
            ],
            eq1: [
                shared.eq1.eq_80.load(),
                shared.eq1.eq_240.load(),
                shared.eq1.eq_750.load(),
                shared.eq1.eq_2200.load(),
                shared.eq1.eq_6600.load(),
            ],
            eq2: [
                shared.eq2.eq_80.load(),
                shared.eq2.eq_240.load(),
                shared.eq2.eq_750.load(),
                shared.eq2.eq_2200.load(),
                shared.eq2.eq_6600.load(),
            ],
            output: shared.output.load(),
        }
    }
}
