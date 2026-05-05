use core::sync::atomic::Ordering::Relaxed;

use clack_extensions::params::PluginAudioProcessorParams;
use clack_plugin::events::{event_types::*, spaces::CoreEventSpace};
use clack_plugin::prelude::*;
use clack_plugin::utils::Cookie;

use mocca_lib::{
    stage1::Stage1,
    stage2::Stage2,
    stage3::Stage3,
    post_eq::PostEq,
    Channel,
};

use crate::params::*;

macro_rules! param_value_event {
    ($i:literal, $id:ident, $value:expr) => {
        ParamValueEvent::new(
            $i as u32,
            $id,
            Pckn::match_all(),
            $value,
            Cookie::empty()
        )
    };
}

macro_rules! send_event {
    ($i:literal, $output:ident, $id:ident, $value:expr) => {{
        let _ = $output.try_push(ParamGestureBeginEvent::new($i as u32, $id));
        let _ = $output.try_push(param_value_event!($i, $id, $value as f64));
        let _ = $output.try_push(ParamGestureEndEvent::new($i as u32, $id));
    }};
}

pub struct PreAmp<'a> {
    pub stage1: Stage1,
    pub stage2: Stage2,
    pub stage3: Stage3,
    pub post_eq1: PostEq,
    pub post_eq2: PostEq,
    pub cached_params: CachedParams,
    pub shared_params: &'a PluginSharedParams,
    pub channel1_dirty: ChannelDirtyParams,
    pub channel2_dirty: ChannelDirtyParams,
    pub channel3_dirty: ChannelDirtyParams,
    pub post_eq1_dirty: PostEQDirtyParams,
    pub post_eq2_dirty: PostEQDirtyParams,
    pub other_dirty: OtherDirtyParams,
}

impl<'a> PreAmp<'a> {
    pub fn new(sample_rate: f64, shared: &'a PluginSharedParams) -> Self {
        Self {
            stage1: Stage1::with_sample_rate(sample_rate, 1.0),
            stage2: Stage2::with_sample_rate(sample_rate, 1.0),
            stage3: Stage3::with_sample_rate(sample_rate, 1.0),
            post_eq1: PostEq::with_sample_rate(sample_rate, 1.0),
            post_eq2: PostEq::with_sample_rate(sample_rate, 1.0),
            cached_params: CachedParams::from_shared_params(&shared.inner),
            shared_params: shared,
            channel1_dirty: ChannelDirtyParams::None,
            channel2_dirty: ChannelDirtyParams::None,
            channel3_dirty: ChannelDirtyParams::None,
            post_eq1_dirty: PostEQDirtyParams::None,
            post_eq2_dirty: PostEQDirtyParams::None,
            other_dirty: OtherDirtyParams::None,
        }
    }

    #[inline]
    pub fn set_sample_rate(&mut self, sample_rate: f64) {
        self.stage1.set_sample_rate(sample_rate, 1.0);
        self.stage2.set_sample_rate(sample_rate, 1.0);
        self.stage3.set_sample_rate(sample_rate, 1.0);
        self.post_eq1.set_sample_rate(sample_rate, 1.0);
        self.post_eq2.set_sample_rate(sample_rate, 1.0);
    }

    #[inline]
    pub fn reset_dirty_params(&mut self) {
        self.channel1_dirty = ChannelDirtyParams::None;
        self.channel2_dirty = ChannelDirtyParams::None;
        self.channel3_dirty = ChannelDirtyParams::None;
        self.post_eq1_dirty = PostEQDirtyParams::None;
        self.post_eq2_dirty = PostEQDirtyParams::None;
        self.other_dirty = OtherDirtyParams::None;
    }

    #[inline]
    pub fn send_param_events(&mut self, output: &mut OutputEvents) {
        match self.other_dirty {
            OtherDirtyParams::None => {},
            OtherDirtyParams::ChannelSelect => send_event!(0, output, ACTIVE_CHANNEL_ID, self.stage1.circuit.channel as usize),
            OtherDirtyParams::Output => send_event!(0, output, OUTPUT_ID, self.cached_params.output),
        }

        match self.channel1_dirty {
            ChannelDirtyParams::None => {},
            ChannelDirtyParams::Gain => send_event!(1, output, GAIN1_ID, self.cached_params.channel1[0]),
            ChannelDirtyParams::Master => send_event!(1, output, MASTER1_ID, self.cached_params.channel1[1]),
            ChannelDirtyParams::Treble => send_event!(1, output, TREBLE1_ID, self.cached_params.channel1[2]),
            ChannelDirtyParams::Middle => send_event!(1, output, MIDDLE1_ID, self.cached_params.channel1[3]),
            ChannelDirtyParams::Bass => send_event!(1, output, BASS1_ID, self.cached_params.channel1[4]),
            ChannelDirtyParams::PostEQSelect => send_event!(1, output, POST_EQ_SELECT1_ID, self.cached_params.eq_select[0] as usize),
            ChannelDirtyParams::Bright => send_event!(1, output, BRIGHT1_ID, self.stage1.circuit.config.switches[0] as usize),
            ChannelDirtyParams::TrebleShift => send_event!(1, output, TREBLE_SHIFT1_ID, self.stage1.circuit.config.switches[1] as usize),
            ChannelDirtyParams::BassShift => send_event!(1, output, BASS_SHIFT1_ID, self.stage1.circuit.config.switches[2] as usize),
        }

        match self.channel2_dirty {
            ChannelDirtyParams::None => {},
            ChannelDirtyParams::Gain => send_event!(2, output, GAIN2_ID, self.cached_params.channel2[0]),
            ChannelDirtyParams::Master => send_event!(2, output, MASTER2_ID, self.cached_params.channel2[1]),
            ChannelDirtyParams::Treble => send_event!(2, output, TREBLE2_ID, self.cached_params.channel2[2]),
            ChannelDirtyParams::Middle => send_event!(2, output, MIDDLE2_ID, self.cached_params.channel2[3]),
            ChannelDirtyParams::Bass => send_event!(2, output, BASS2_ID, self.cached_params.channel2[4]),
            ChannelDirtyParams::PostEQSelect => send_event!(2, output, POST_EQ_SELECT2_ID, self.cached_params.eq_select[1] as usize),
            ChannelDirtyParams::Bright => send_event!(2, output, BRIGHT2_ID, self.stage1.circuit.config.switches[3] as usize),
            ChannelDirtyParams::TrebleShift => send_event!(2, output, TREBLE_SHIFT2_ID, self.stage1.circuit.config.switches[4] as usize),
            ChannelDirtyParams::BassShift => send_event!(2, output, BASS_SHIFT2_ID, self.stage1.circuit.config.switches[5] as usize),
        }

        match self.channel3_dirty {
            ChannelDirtyParams::None => {},
            ChannelDirtyParams::Gain => send_event!(3, output, GAIN3_ID, self.cached_params.channel3[0]),
            ChannelDirtyParams::Master => send_event!(3, output, MASTER3_ID, self.cached_params.channel3[1]),
            ChannelDirtyParams::Treble => send_event!(3, output, TREBLE3_ID, self.cached_params.channel3[2]),
            ChannelDirtyParams::Middle => send_event!(3, output, MIDDLE3_ID, self.cached_params.channel3[3]),
            ChannelDirtyParams::Bass => send_event!(3, output, BASS3_ID, self.cached_params.channel3[4]),
            ChannelDirtyParams::PostEQSelect => send_event!(3, output, POST_EQ_SELECT3_ID, self.cached_params.eq_select[2] as usize),
            ChannelDirtyParams::Bright => send_event!(3, output, BRIGHT3_ID, self.stage2.circuit.bright_lead as usize),
            ChannelDirtyParams::TrebleShift => send_event!(3, output, TREBLE_SHIFT3_ID, self.stage1.circuit.config.switches[7] as usize),
            ChannelDirtyParams::BassShift => send_event!(3, output, BASS_SHIFT3_ID, self.stage1.circuit.config.switches[8] as usize),
        }

        match self.post_eq1_dirty {
            PostEQDirtyParams::None => {},
            PostEQDirtyParams::PostEQActive => send_event!(4, output, POST_EQ1_ACTIVE_ID, self.post_eq1.circuit.active as usize),
            PostEQDirtyParams::PostEQ80 => send_event!(4, output, EQ1_80_ID, self.cached_params.eq1[0]),
            PostEQDirtyParams::PostEQ240 => send_event!(4, output, EQ1_240_ID, self.cached_params.eq1[1]),
            PostEQDirtyParams::PostEQ750 => send_event!(4, output, EQ1_750_ID, self.cached_params.eq1[2]),
            PostEQDirtyParams::PostEQ2200 => send_event!(4, output, EQ1_2200_ID, self.cached_params.eq1[3]),
            PostEQDirtyParams::PostEQ6600 => send_event!(4, output, EQ1_6600_ID, self.cached_params.eq1[4]),
        }

        match self.post_eq2_dirty {
            PostEQDirtyParams::None => {},
            PostEQDirtyParams::PostEQActive => send_event!(5, output, POST_EQ2_ACTIVE_ID, self.post_eq2.circuit.active as usize),
            PostEQDirtyParams::PostEQ80 => send_event!(5, output, EQ2_80_ID, self.cached_params.eq2[0]),
            PostEQDirtyParams::PostEQ240 => send_event!(5, output, EQ2_240_ID, self.cached_params.eq2[1]),
            PostEQDirtyParams::PostEQ750 => send_event!(5, output, EQ2_750_ID, self.cached_params.eq2[2]),
            PostEQDirtyParams::PostEQ2200 => send_event!(5, output, EQ2_2200_ID, self.cached_params.eq2[3]),
            PostEQDirtyParams::PostEQ6600 => send_event!(5, output, EQ2_6600_ID, self.cached_params.eq2[4]),
        }

        self.reset_dirty_params();
    }

    #[inline]
    pub fn handle_events(&mut self, event: &UnknownEvent) {
        if let Some(CoreEventSpace::ParamValue(e)) = event.as_core_event() {
            let val = e.value() as f32;
            let active = val == 1.0;
            match e.param_id().map(ClapId::get) {
                Some(0) => self.set_gain1(val),
                Some(1) => self.set_master1(val),
                Some(2) => self.set_treble1(val),
                Some(3) => self.set_middle1(val),
                Some(4) => self.set_bass1(val),
                Some(5) => self.select_eq1(val),
                Some(6) => self.toggle_bright1(active),
                Some(7) => self.toggle_treble_shift1(active),
                Some(8) => self.toggle_bass_shift1(active),
                Some(9) => self.set_gain2(val),
                Some(10) => self.set_master2(val),
                Some(11) => self.set_treble2(val),
                Some(12) => self.set_middle2(val),
                Some(13) => self.set_bass2(val),
                Some(14) => self.select_eq2(val),
                Some(15) => self.toggle_bright2(active),
                Some(16) => self.toggle_treble_shift2(active),
                Some(17) => self.toggle_bass_shift2(active),
                Some(18) => self.set_gain3(val),
                Some(19) => self.set_master3(val),
                Some(20) => self.set_treble3(val),
                Some(21) => self.set_middle3(val),
                Some(22) => self.set_bass3(val),
                Some(23) => self.select_eq3(val),
                Some(24) => self.toggle_bright3(active),
                Some(25) => self.toggle_treble_shift3(active),
                Some(26) => self.toggle_bass_shift3(active),
                Some(27) => self.toggle_eq1_active(active),
                Some(28) => self.set_eq1_80(val),
                Some(29) => self.set_eq1_240(val),
                Some(30) => self.set_eq1_750(val),
                Some(31) => self.set_eq1_2200(val),
                Some(32) => self.set_eq1_6600(val),
                Some(33) => self.toggle_eq2_active(active),
                Some(34) => self.set_eq2_80(val),
                Some(35) => self.set_eq2_240(val),
                Some(36) => self.set_eq2_750(val),
                Some(37) => self.set_eq2_2200(val),
                Some(38) => self.set_eq2_6600(val),
                Some(39) => self.set_channel(val),
                Some(40) => self.set_output(val),
                _ => {}
            }
        }
    }

    pub fn set_channel(&mut self, channel: f32) {
        let channel = Channel::from(channel);
        self.stage1.circuit.set_channel(channel);
        self.stage2.circuit.set_channel(channel);
        self.stage3.circuit.set_channel(channel);
        self.stage1.set_dirty();
        self.stage2.set_dirty();
        self.stage3.set_dirty();
        self.other_dirty = OtherDirtyParams::ChannelSelect;
    }

    pub fn set_output(&mut self, val: f32) {
        if val != self.cached_params.output {
            self.cached_params.output = val;
            self.stage3.circuit.set_master(val as f64);
            self.stage3.set_dirty();
            self.other_dirty = OtherDirtyParams::Output;
        }
    }

    #[inline]
    pub fn process(&mut self, v_in: f64) -> f64 {
        let s1_out = self.stage1.process(v_in);
        let s2_out = self.stage2.process(s1_out);
        let s3_out = self.stage3.process(s2_out);
        match self.cached_params.eq_select[self.stage1.circuit.channel as usize] {
            PostEQSelect::PostEQ1 => self.post_eq1.process(s3_out),
            PostEQSelect::PostEQ2 => self.post_eq2.process(s3_out),
        }
    }

    #[inline]
    pub fn process_buffered(&mut self, buffer: &mut [f32], scale: f32, num_samples: usize) {
        let buffer = unsafe { buffer.get_unchecked_mut(..num_samples) };
        buffer.iter_mut().for_each(|sample| {
            *sample = self.process((*sample * scale) as f64) as f32;
        });
    }

    // ================================================================
    // Channel1
    // ================================================================

    #[inline]
    pub fn try_update_state1(&mut self) {
        self.set_gain1(self.shared_params.inner.channel1.gain.load());
        self.set_master1(self.shared_params.inner.channel1.master.load());
        self.set_treble1(self.shared_params.inner.channel1.treble.load());
        self.set_middle1(self.shared_params.inner.channel1.middle.load());
        self.set_bass1(self.shared_params.inner.channel1.bass.load());
        self.select_eq1(self.shared_params.inner.channel1.post_eq.load());
        self.toggle_bright1(self.shared_params.inner.channel1.bright.load(Relaxed));
        self.toggle_treble_shift1(self.shared_params.inner.channel1.treble_shift.load(Relaxed));
        self.toggle_bass_shift1(self.shared_params.inner.channel1.bass_shift.load(Relaxed));
    }

    pub fn set_gain1(&mut self, val: f32) {
        if self.cached_params.channel1[0] != val {
            self.cached_params.channel1[0] = val;
            let dirty = self.stage1.circuit.set_gain1(val as f64);
            self.stage1.mna.is_dirty |= dirty;
            self.channel1_dirty = ChannelDirtyParams::Gain;
        }
    }

    pub fn set_master1(&mut self, val: f32) {
        if self.cached_params.channel1[1] != val {
            self.cached_params.channel1[1] = val;
            let dirty = self.stage3.circuit.set_rhythm1_master(val as f64);
            self.stage3.mna.is_dirty |= dirty;
            self.channel1_dirty = ChannelDirtyParams::Master;
        }
    }

    pub fn set_treble1(&mut self, val: f32) {
        if self.cached_params.channel1[2] != val {
            self.cached_params.channel1[2] = val;
            let dirty = self.stage1.circuit.set_treble1(val as f64);
            self.stage1.mna.is_dirty |= dirty;
            self.channel1_dirty = ChannelDirtyParams::Treble;
        }
    }

    pub fn set_middle1(&mut self, val: f32) {
        if self.cached_params.channel1[3] != val {
            self.cached_params.channel1[3] = val;
            let dirty = self.stage1.circuit.set_middle1(val as f64);
            self.stage1.mna.is_dirty |= dirty;
            self.channel1_dirty = ChannelDirtyParams::Middle;
        }
    }

    pub fn set_bass1(&mut self, val: f32) {
        if self.cached_params.channel1[4] != val {
            self.cached_params.channel1[4] = val;
            let dirty = self.stage1.circuit.set_bass1(val as f64);
            self.stage1.mna.is_dirty |= dirty;
            self.channel1_dirty = ChannelDirtyParams::Bass;
        }
    }

    pub fn select_eq1(&mut self, val: f32) {
        let eq = PostEQSelect::from(val);
        if self.cached_params.eq_select[0] != eq {
            self.cached_params.eq_select[0] = eq;
            self.channel1_dirty = ChannelDirtyParams::PostEQSelect;
        }
    }

    pub fn toggle_bright1(&mut self, active: bool) {
        if self.stage1.circuit.config.switches[0] != active {
            let dirty = self.stage1.circuit.toggle_bright1(active);
            self.stage1.mna.is_dirty |= dirty;
            self.channel1_dirty = ChannelDirtyParams::Bright;
        }
    }

    pub fn toggle_treble_shift1(&mut self, active: bool) {
        if self.stage1.circuit.config.switches[1] != active {
            let dirty = self.stage1.circuit.toggle_trebble_shift1(active);
            self.stage1.mna.is_dirty |= dirty;
            self.channel1_dirty = ChannelDirtyParams::TrebleShift;
        }
    }

    pub fn toggle_bass_shift1(&mut self, active: bool) {
        if self.stage1.circuit.config.switches[2] != active {
            let dirty = self.stage1.circuit.toggle_bass_shift1(active);
            self.stage1.mna.is_dirty |= dirty;
            self.channel1_dirty = ChannelDirtyParams::BassShift;
        }
    }

    // ================================================================
    // Channel2
    // ================================================================

    #[inline]
    pub fn try_update_state2(&mut self) {
        self.set_gain2(self.shared_params.inner.channel2.gain.load());
        self.set_master2(self.shared_params.inner.channel2.master.load());
        self.set_treble2(self.shared_params.inner.channel2.treble.load());
        self.set_middle2(self.shared_params.inner.channel2.middle.load());
        self.set_bass2(self.shared_params.inner.channel2.bass.load());
        self.select_eq2(self.shared_params.inner.channel2.post_eq.load());
        self.toggle_bright2(self.shared_params.inner.channel2.bright.load(Relaxed));
        self.toggle_treble_shift2(self.shared_params.inner.channel2.treble_shift.load(Relaxed));
        self.toggle_bass_shift2(self.shared_params.inner.channel2.bass_shift.load(Relaxed));
    }

    pub fn set_gain2(&mut self, val: f32) {
        if self.cached_params.channel2[0] != val {
            self.cached_params.channel2[0] = val;
            let dirty = self.stage1.circuit.set_gain2(val as f64);
            self.stage1.mna.is_dirty |= dirty;
            self.channel2_dirty = ChannelDirtyParams::Gain;
        }
    }

    pub fn set_master2(&mut self, val: f32) {
        if self.cached_params.channel2[1] != val {
            self.cached_params.channel2[1] = val;
            let dirty = self.stage3.circuit.set_rhythm2_master(val as f64);
            self.stage3.mna.is_dirty |= dirty;
            self.channel2_dirty = ChannelDirtyParams::Master;
        }
    }

    pub fn set_treble2(&mut self, val: f32) {
        if self.cached_params.channel2[2] != val {
            self.cached_params.channel2[2] = val;
            let dirty = self.stage1.circuit.set_treble2(val as f64);
            self.stage1.mna.is_dirty |= dirty;
            self.channel2_dirty = ChannelDirtyParams::Treble;
        }
    }

    pub fn set_middle2(&mut self, val: f32) {
        if self.cached_params.channel2[3] != val {
            self.cached_params.channel2[3] = val;
            let dirty = self.stage1.circuit.set_middle2(val as f64);
            self.stage1.mna.is_dirty |= dirty;
            self.channel2_dirty = ChannelDirtyParams::Middle;
        }
    }

    pub fn set_bass2(&mut self, val: f32) {
        if self.cached_params.channel2[4] != val {
            self.cached_params.channel2[4] = val;
            let dirty = self.stage1.circuit.set_bass2(val as f64);
            self.stage1.mna.is_dirty |= dirty;
            self.channel2_dirty = ChannelDirtyParams::Bass;
        }
    }

    pub fn select_eq2(&mut self, val: f32) {
        let eq = PostEQSelect::from(val);
        if self.cached_params.eq_select[1] != eq {
            self.cached_params.eq_select[1] = eq;
            self.channel2_dirty = ChannelDirtyParams::PostEQSelect;
        }
    }

    pub fn toggle_bright2(&mut self, active: bool) {
        if self.stage1.circuit.config.switches[3] != active {
            let dirty = self.stage1.circuit.toggle_bright2(active);
            self.stage1.mna.is_dirty |= dirty;
            self.channel2_dirty = ChannelDirtyParams::Bright;
        }
    }

    pub fn toggle_treble_shift2(&mut self, active: bool) {
        if self.stage1.circuit.config.switches[4] != active {
            let dirty = self.stage1.circuit.toggle_trebble_shift2(active);
            self.stage1.mna.is_dirty |= dirty;
            self.channel2_dirty = ChannelDirtyParams::TrebleShift;
        }
    }

    pub fn toggle_bass_shift2(&mut self, active: bool) {
        if self.stage1.circuit.config.switches[5] != active {
            let dirty = self.stage1.circuit.toggle_bass_shift2(active);
            self.stage1.mna.is_dirty |= dirty;
            self.channel2_dirty = ChannelDirtyParams::BassShift;
        }
    }

    // ================================================================
    // Channel3
    // ================================================================

    #[inline]
    pub fn try_update_state3(&mut self) {
        self.set_gain3(self.shared_params.inner.channel3.gain.load());
        self.set_master3(self.shared_params.inner.channel3.master.load());
        self.set_treble3(self.shared_params.inner.channel3.treble.load());
        self.set_middle3(self.shared_params.inner.channel3.middle.load());
        self.set_bass3(self.shared_params.inner.channel3.bass.load());
        self.select_eq3(self.shared_params.inner.channel3.post_eq.load());
        self.toggle_bright3(self.shared_params.inner.channel3.bright.load(Relaxed));
        self.toggle_treble_shift3(self.shared_params.inner.channel3.treble_shift.load(Relaxed));
        self.toggle_bass_shift3(self.shared_params.inner.channel3.bass_shift.load(Relaxed));
    }

    pub fn set_gain3(&mut self, val: f32) {
        if self.cached_params.channel3[0] != val {
            self.cached_params.channel3[0] = val;
            let dirty = self.stage2.circuit.set_lead_drive(val as f64);
            self.stage2.mna.is_dirty |= dirty;
            self.channel3_dirty = ChannelDirtyParams::Gain;
        }
    }

    pub fn set_master3(&mut self, val: f32) {
        if self.cached_params.channel3[1] != val {
            self.cached_params.channel3[1] = val;
            let dirty = self.stage3.circuit.set_lead_master(val as f64);
            self.stage3.mna.is_dirty |= dirty;
            self.channel3_dirty = ChannelDirtyParams::Master;
        }
    }

    pub fn set_treble3(&mut self, val: f32) {
        if self.cached_params.channel3[2] != val {
            self.cached_params.channel3[2] = val;
            let dirty = self.stage1.circuit.set_treble3(val as f64);
            self.stage1.mna.is_dirty |= dirty;
            self.channel3_dirty = ChannelDirtyParams::Treble;
        }
    }

    pub fn set_middle3(&mut self, val: f32) {
        if self.cached_params.channel3[3] != val {
            self.cached_params.channel3[3] = val;
            let dirty = self.stage1.circuit.set_middle3(val as f64);
            self.stage1.mna.is_dirty |= dirty;
            self.channel3_dirty = ChannelDirtyParams::Middle;
        }
    }

    pub fn set_bass3(&mut self, val: f32) {
        if self.cached_params.channel3[4] != val {
            self.cached_params.channel3[4] = val;
            let dirty = self.stage1.circuit.set_bass3(val as f64);
            self.stage1.mna.is_dirty |= dirty;
            self.channel3_dirty = ChannelDirtyParams::Bass;
        }
    }

    pub fn select_eq3(&mut self, val: f32) {
        let eq = PostEQSelect::from(val);
        if self.cached_params.eq_select[2] != eq {
            self.cached_params.eq_select[2] = eq;
            self.channel3_dirty = ChannelDirtyParams::PostEQSelect;
        }
    }

    pub fn toggle_bright3(&mut self, active: bool) {
        if self.stage2.circuit.bright_lead != active {
            let dirty = self.stage2.circuit.toggle_lead_bright(active);
            self.stage2.mna.is_dirty |= dirty;
            self.channel3_dirty = ChannelDirtyParams::Bright;
        }
    }

    pub fn toggle_treble_shift3(&mut self, active: bool) {
        if self.stage1.circuit.config.switches[7] != active {
            let dirty = self.stage1.circuit.toggle_trebble_shift3(active);
            self.stage1.mna.is_dirty |= dirty;
            self.channel3_dirty = ChannelDirtyParams::TrebleShift;
        }
    }

    pub fn toggle_bass_shift3(&mut self, active: bool) {
        if self.stage1.circuit.config.switches[8] != active {
            let dirty = self.stage1.circuit.toggle_bass_shift3(active);
            self.stage1.mna.is_dirty |= dirty;
            self.channel3_dirty = ChannelDirtyParams::BassShift;
        }
    }

    // ================================================================
    // EQ1
    // ================================================================

    pub fn toggle_eq1_active(&mut self, active: bool) {
        if self.post_eq1.circuit.active != active {
            self.post_eq1.circuit.toggle_active(active);
            self.post_eq1.set_dirty();
        }
    }

    pub fn set_eq1_80(&mut self, val: f32) {
        if self.cached_params.eq1[0] != val {
            self.cached_params.eq1[0] = val;
            self.post_eq1.circuit.set_80_hz(val as f64);
            self.post_eq1.set_dirty();
            self.post_eq1_dirty = PostEQDirtyParams::PostEQ80;
        }
    }

    pub fn set_eq1_240(&mut self, val: f32) {
        if self.cached_params.eq1[1] != val {
            self.cached_params.eq1[1] = val;
            self.post_eq1.circuit.set_240_hz(val as f64);
            self.post_eq1.set_dirty();
            self.post_eq1_dirty = PostEQDirtyParams::PostEQ240;
        }
    }

    pub fn set_eq1_750(&mut self, val: f32) {
        if self.cached_params.eq1[2] != val {
            self.cached_params.eq1[2] = val;
            self.post_eq1.circuit.set_750_hz(val as f64);
            self.post_eq1.set_dirty();
            self.post_eq1_dirty = PostEQDirtyParams::PostEQ750;
        }
    }

    pub fn set_eq1_2200(&mut self, val: f32) {
        if self.cached_params.eq1[3] != val {
            self.cached_params.eq1[3] = val;
            self.post_eq1.circuit.set_2200_hz(val as f64);
            self.post_eq1.set_dirty();
            self.post_eq1_dirty = PostEQDirtyParams::PostEQ2200;
        }
    }

    pub fn set_eq1_6600(&mut self, val: f32) {
        if self.cached_params.eq1[4] != val {
            self.cached_params.eq1[4] = val;
            self.post_eq1.circuit.set_6600_hz(val as f64);
            self.post_eq1.set_dirty();
            self.post_eq1_dirty = PostEQDirtyParams::PostEQ6600;
        }
    }

    // ================================================================
    // EQ2
    // ================================================================

    pub fn toggle_eq2_active(&mut self, active: bool) {
        if self.post_eq2.circuit.active != active {
            self.post_eq2.circuit.toggle_active(active);
            self.post_eq2.set_dirty();
        }
    }

    pub fn set_eq2_80(&mut self, val: f32) {
        if self.cached_params.eq2[0] != val {
            self.cached_params.eq2[0] = val;
            self.post_eq2.circuit.set_80_hz(val as f64);
            self.post_eq2.set_dirty();
            self.post_eq2_dirty = PostEQDirtyParams::PostEQ80;
        }
    }

    pub fn set_eq2_240(&mut self, val: f32) {
        if self.cached_params.eq2[1] != val {
            self.cached_params.eq2[1] = val;
            self.post_eq2.circuit.set_240_hz(val as f64);
            self.post_eq2.set_dirty();
            self.post_eq2_dirty = PostEQDirtyParams::PostEQ240;
        }
    }

    pub fn set_eq2_750(&mut self, val: f32) {
        if self.cached_params.eq2[2] != val {
            self.cached_params.eq2[2] = val;
            self.post_eq2.circuit.set_750_hz(val as f64);
            self.post_eq2.set_dirty();
            self.post_eq2_dirty = PostEQDirtyParams::PostEQ750;
        }
    }

    pub fn set_eq2_2200(&mut self, val: f32) {
        if self.cached_params.eq2[3] != val {
            self.cached_params.eq2[3] = val;
            self.post_eq2.circuit.set_2200_hz(val as f64);
            self.post_eq2.set_dirty();
            self.post_eq2_dirty = PostEQDirtyParams::PostEQ2200;
        }
    }

    pub fn set_eq2_6600(&mut self, val: f32) {
        if self.cached_params.eq2[4] != val {
            self.cached_params.eq2[4] = val;
            self.post_eq2.circuit.set_6600_hz(val as f64);
            self.post_eq2.set_dirty();
            self.post_eq2_dirty = PostEQDirtyParams::PostEQ6600;
        }
    }
}

pub struct PluginAudioProcessor<'a> {
    pub preamp: PreAmp<'a>,
    pub host: HostAudioProcessorHandle<'a>,
    // TODO: use lock-free ringbuffer
    pub buffer: Vec<f32>,
}

impl PluginAudioProcessor<'_> {
    #[inline(always)]
    fn set_buffer(&mut self, channels: &mut [Option<&mut [f32]>], num_samples: usize) {
        let buffer = unsafe { self.buffer.get_unchecked_mut(..num_samples) };
        buffer.fill(0.0);

        for ch in channels.iter().flatten() {
            let ch = unsafe { ch.get_unchecked(..num_samples) };
            for (out, &sample) in buffer.iter_mut().zip(ch.iter()) {
                *out += sample;
            }
        }
    }
}

impl PluginAudioProcessorParams for PluginAudioProcessor<'_> {
    fn flush(
        &mut self,
        input_parameter_changes: &InputEvents,
        _output_parameter_changes: &mut OutputEvents,
    ) {
        for event in input_parameter_changes {
            self.preamp.handle_events(event);
        }
    }
}
