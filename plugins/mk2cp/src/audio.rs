use std::sync::atomic::Ordering::*;

use clack_extensions::params::PluginAudioProcessorParams;
use clack_plugin::events::spaces::CoreEventSpace;
use clack_plugin::host::HostAudioProcessorHandle;
use clack_plugin::events::event_types::*;
use clack_plugin::plugin::*;
use clack_plugin::prelude::*;
use clack_plugin::utils::Cookie;

use mk2cp_lib::{
    stage1::Stage1,
    stage2::Stage2,
    stage3::Stage3,
    post_eq_2::PostEq,
};

use oversampling::*;
use components::triode::TriodeModel;

use crate::params::*;
use crate::Mk2cpMainThread;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DirtyParams {
    None,
    Volume1,
    Treble,
    Bass,
    Middle,
    Master1,
    LeadDrive,
    LeadMaster,
    BassShift,
    TrebleShift,
    RhythmBright,
    LeadBright,
    Deep,
    Lead,
    PostEq,
    PostEq80,
    PostEq240,
    PostEq750,
    PostEq2200,
    PostEq6600,
    Oversampling,
    TubeSwapV1A,
    TubeSwapV1B,
    TubeSwapV3B,
    TubeSwapV4A,
    TubeSwapV2A,
    TubeSwapV2B,
}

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
    ($output:ident, $id:ident, $value:expr) => {{
        let _ = $output.try_push(ParamGestureBeginEvent::new(0, $id));
        let _ = $output.try_push(param_value_event!(0, $id, $value as f64));
        let _ = $output.try_push(ParamGestureEndEvent::new(0, $id));
    }};
}

pub struct Preamp<'a> {
    pub stage1: Stage1,
    pub stage2: Stage2,
    pub stage3: Stage3,
    pub post_eq: PostEq,
    pub sampler: FixedOversampler,
    pub params: LocalParams,
    pub shared: &'a Mk2cpSharedParams,
    pub dirty_param_id: u32,
}

impl<'a> Preamp<'a> {
    pub fn new(sample_rate: f64, shared: &'a Mk2cpSharedParams) -> Self {
        let params = LocalParams::from_shared_params(&shared.params);
        let mode = params.oversampling;
        let factor = mode.factor();
        Self {
            stage1: Stage1::new(sample_rate, factor),
            stage2: Stage2::new(sample_rate, factor),
            stage3: Stage3::new(sample_rate, factor),
            post_eq: PostEq::new(sample_rate, factor),
            sampler: FixedOversampler::new(mode),

            params,
            shared,
            dirty_param_id: 0,
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: f64) {
        if self.stage1.mna.base_sample_rate != sample_rate {
            let factor = self.sampler.mode.factor();
            self.stage1.set_sample_rate(sample_rate, factor);
            self.stage2.set_sample_rate(sample_rate, factor);
            self.stage3.set_sample_rate(sample_rate, factor);
            self.post_eq.set_sample_rate(sample_rate, factor);

            self.stage1.set_dirty();
            self.stage2.set_dirty();
            self.stage3.set_dirty();
            self.post_eq.set_dirty();
        }
    }

    pub fn push_dirty_params(&mut self, dirty: DirtyParams) {
        self.dirty_param_id |= 1 << (dirty as u32);
    }

    pub fn set_oversampling(&mut self, mode: OversamplingMode) {
        if mode != self.sampler.mode {
            self.sampler.mode = mode;
            self.params.oversampling = mode;

            let sample_rate = self.stage1.mna.base_sample_rate;
            let factor = mode.factor();

            self.stage1.set_sample_rate(sample_rate, factor);
            self.stage2.set_sample_rate(sample_rate, factor);
            self.stage3.set_sample_rate(sample_rate, factor);
            self.post_eq.set_sample_rate(sample_rate, factor);

            self.stage1.set_dirty();
            self.stage2.set_dirty();
            self.stage3.set_dirty();
            self.post_eq.set_dirty();

            self.push_dirty_params(DirtyParams::Oversampling);
        }
    }

    pub fn lead_channel(&mut self, active: bool) {
        if active != self.stage2.model.lead {
            self.params.lead = active;
            self.stage2.model.lead_channel(active);
            self.stage3.model.lead_channel(active);
            self.stage2.set_dirty();
            self.stage3.set_dirty();
            self.push_dirty_params(DirtyParams::Lead);
        }
    }

    pub fn post_eq(&mut self, active: bool) {
        if active != self.post_eq.model.active {
            self.params.post_eq = active;
            self.post_eq.model.set_active(active);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq);
        }
    }

    pub fn set_volume1(&mut self, val: f32) {
        if val != self.params.volume1 {
            self.params.volume1 = val;
            self.stage1.model.set_volume1(val as f64);
            self.stage1.set_dirty();
            self.push_dirty_params(DirtyParams::Volume1);
        }
    }

    pub fn set_treble(&mut self, val: f32) {
        if val != self.params.treble {
            self.params.treble = val;
            self.stage1.model.set_treble(val as f64);
            self.stage1.set_dirty();
            self.push_dirty_params(DirtyParams::Treble);
        }
    }

    pub fn set_bass(&mut self, val: f32) {
        if val != self.params.bass {
            self.params.bass = val;
            self.stage1.model.set_bass(val as f64);
            self.stage1.set_dirty();
            self.push_dirty_params(DirtyParams::Bass);
        }
    }

    pub fn set_middle(&mut self, val: f32) {
        if val != self.params.middle {
            self.params.middle = val;
            self.stage1.model.set_middle(val as f64);
            self.stage1.set_dirty();
            self.push_dirty_params(DirtyParams::Middle);
        }
    }

    pub fn set_master(&mut self, val: f32) {
        if val != self.params.master {
            self.params.master = val;
            self.stage3.model.set_master(val as f64);
            self.stage3.set_dirty();
            self.push_dirty_params(DirtyParams::Master1);
        }
    }

    pub fn set_lead_drive(&mut self, val: f32) {
        if val != self.params.lead_drive {
            self.params.lead_drive = val;
            self.stage2.model.set_lead_drive(val as f64);
            self.stage2.set_dirty();
            self.push_dirty_params(DirtyParams::LeadDrive);
        }
    }

    pub fn set_lead_master(&mut self, val: f32) {
        if val != self.params.lead_master {
            self.params.lead_master = val;
            self.stage3.model.set_lead_master(val as f64);
            self.stage3.set_dirty();
            self.push_dirty_params(DirtyParams::LeadMaster);
        }
    }

    pub fn bass_shift(&mut self, active: bool) {
        if active != self.params.bass_shift {
            self.params.bass_shift = active;
            self.stage1.model.bass_shift(active);
            self.stage1.set_dirty();
            self.push_dirty_params(DirtyParams::BassShift);
        }
    }

    pub fn treble_shift(&mut self, active: bool) {
        if active != self.params.treble_shift {
            self.params.treble_shift = active;
            self.stage1.model.treble_shift(active);
            self.stage1.set_dirty();
            self.push_dirty_params(DirtyParams::TrebleShift);
        }
    }

    pub fn rhythm_bright(&mut self, active: bool) {
        if active != self.params.rhythm_bright {
            self.params.rhythm_bright = active;
            self.stage1.model.rhythm_bright(active);
            self.stage1.set_dirty();
            self.push_dirty_params(DirtyParams::RhythmBright);
        }
    }

    pub fn lead_bright(&mut self, active: bool) {
        if active != self.params.lead_bright {
            self.params.lead_bright = active;
            self.stage2.model.lead_bright(active);
            self.stage2.set_dirty();
            self.push_dirty_params(DirtyParams::LeadBright);
        }
    }

    pub fn deep(&mut self, active: bool) {
        if active != self.params.deep {
            self.params.deep = active;
            self.stage3.model.deep(active);
            self.stage3.set_dirty();
            self.push_dirty_params(DirtyParams::Deep);
        }
    }

    pub fn set_80hz(&mut self, val: f32) {
        if val != self.params.post_eq_80 {
            self.params.post_eq_80 = val;
            self.post_eq.model.set_80_hz(val as f64);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq80);
        }
    }

    pub fn set_240hz(&mut self, val: f32) {
        if val != self.params.post_eq_240 {
            self.params.post_eq_240 = val;
            self.post_eq.model.set_240_hz(val as f64);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq240);
        }
    }

    pub fn set_750hz(&mut self, val: f32) {
        if val != self.params.post_eq_750 {
            self.params.post_eq_750 = val;
            self.post_eq.model.set_750_hz(val as f64);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq750);
        }
    }

    pub fn set_2200hz(&mut self, val: f32) {
        if val != self.params.post_eq_2200 {
            self.params.post_eq_2200 = val;
            self.post_eq.model.set_2200_hz(val as f64);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq2200);
        }
    }

    pub fn set_6600hz(&mut self, val: f32) {
        if val != self.params.post_eq_6600 {
            self.params.post_eq_6600 = val;
            self.post_eq.model.set_6600_hz(val as f64);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq6600);
        }
    }

    pub fn set_v1a(&mut self, val: TriodeModel) {
        if self.params.v1a != val {
            self.params.v1a = val;
            self.stage1.model.v1a = val;
            self.push_dirty_params(DirtyParams::TubeSwapV1A);
        }
    }

    pub fn set_v1b(&mut self, val: TriodeModel) {
        if self.params.v1b != val {
            self.params.v1b = val;
            self.stage1.model.v1b = val;
            self.push_dirty_params(DirtyParams::TubeSwapV1B);
        }
    }

    pub fn set_v3b(&mut self, val: TriodeModel) {
        if self.params.v3b != val {
            self.params.v3b = val;
            self.stage2.model.v3b = val;
            self.push_dirty_params(DirtyParams::TubeSwapV3B);
        }
    }

    pub fn set_v4a(&mut self, val: TriodeModel) {
        if self.params.v4a != val {
            self.params.v4a = val;
            self.stage2.model.v4a = val;
            self.push_dirty_params(DirtyParams::TubeSwapV4A);
        }
    }

    pub fn set_v2a(&mut self, val: TriodeModel) {
        if self.params.v2a != val {
            self.params.v2a = val;
            self.stage3.model.v2a = val;
            self.push_dirty_params(DirtyParams::TubeSwapV2A);
        }
    }

    pub fn set_v2b(&mut self, val: TriodeModel) {
        if self.params.v2b != val {
            self.params.v2b = val;
            self.stage3.model.v2b = val;
            self.push_dirty_params(DirtyParams::TubeSwapV2B);
        }
    }

    pub fn try_update_state(&mut self) {
        if !self.shared.params.dirty.swap(false, Relaxed) { return }

        self.set_volume1(self.shared.params.volume1.load());
        self.set_treble(self.shared.params.treble.load());
        self.set_bass(self.shared.params.bass.load());
        self.set_middle(self.shared.params.middle.load());
        self.set_master(self.shared.params.master.load());
        self.set_lead_drive(self.shared.params.lead_drive.load());
        self.set_lead_master(self.shared.params.lead_master.load());

        self.bass_shift(self.shared.params.bass_shift.load(Relaxed));
        self.treble_shift(self.shared.params.treble_shift.load(Relaxed));
        self.rhythm_bright(self.shared.params.rhythm_bright.load(Relaxed));
        self.lead_bright(self.shared.params.lead_bright.load(Relaxed));
        self.deep(self.shared.params.deep.load(Relaxed));

        self.lead_channel(self.shared.params.lead.load(Relaxed));
        self.post_eq(self.shared.params.post_eq.load(Relaxed));

        self.set_80hz(self.shared.params.post_eq_80.load());
        self.set_240hz(self.shared.params.post_eq_240.load());
        self.set_750hz(self.shared.params.post_eq_750.load());
        self.set_2200hz(self.shared.params.post_eq_2200.load());
        self.set_6600hz(self.shared.params.post_eq_6600.load());

        self.set_oversampling(self.shared.params.oversampling.load().into());

        self.set_v1a(self.shared.params.v1a.load().into());
        self.set_v1b(self.shared.params.v1b.load().into());
        self.set_v3b(self.shared.params.v3b.load().into());
        self.set_v4a(self.shared.params.v4a.load().into());
        self.set_v2a(self.shared.params.v2a.load().into());
        self.set_v1b(self.shared.params.v1b.load().into());
    }

    pub fn handle_events(&mut self, event: &UnknownEvent) {
        if let Some(CoreEventSpace::ParamValue(e)) = event.as_core_event() {
            let val = e.value() as f32;
            let active = val == 1.0;
            match e.param_id().map(ClapId::get) {
                Some(0) => self.set_volume1(val),
                Some(1) => self.set_treble(val),
                Some(2) => self.set_bass(val),
                Some(3) => self.set_middle(val),
                Some(4) => self.set_master(val),
                Some(5) => self.set_lead_drive(val),
                Some(6) => self.set_lead_master(val),

                Some(7) => self.bass_shift(active),
                Some(8) => self.treble_shift(active),
                Some(9) => self.rhythm_bright(active),
                Some(10) => self.lead_bright(active),
                Some(11) => self.deep(active),

                Some(12) => self.lead_channel(active),
                Some(13) => self.post_eq(active),

                Some(14) => self.set_80hz(val),
                Some(15) => self.set_240hz(val),
                Some(16) => self.set_750hz(val),
                Some(17) => self.set_2200hz(val),
                Some(18) => self.set_6600hz(val),

                Some(19) => self.set_oversampling(val.into()),

                Some(20) => self.set_v1a(val.into()),
                Some(21) => self.set_v1b(val.into()),
                Some(22) => self.set_v3b(val.into()),
                Some(23) => self.set_v4a(val.into()),
                Some(24) => self.set_v2a(val.into()),
                Some(25) => self.set_v2b(val.into()),
                _ => {}
            }
        }
    }

    pub fn send_param_events(&mut self, output: &mut OutputEvents) {
        while self.dirty_param_id != 0 {
            let idx = self.dirty_param_id.trailing_zeros();
            match idx {
                1 => send_event!(output, VOLUME_ID, self.params.volume1),
                2 => send_event!(output, TREBLE_ID, self.params.treble),
                3 => send_event!(output, BASS_ID, self.params.bass),
                4 => send_event!(output, MIDDLE_ID, self.params.middle),
                5 => send_event!(output, MASTER1_ID, self.params.master),
                6 => send_event!(output, LEAD_DRIVE_ID, self.params.lead_drive),
                7 => send_event!(output, LEAD_MASTER_ID, self.params.lead_master),
                8 => send_event!(output, BASS_SHIFT_ID, self.params.bass_shift as u8),
                9 => send_event!(output, TREBLE_SHIFT_ID, self.params.treble_shift as u8),
                10 => send_event!(output, RHYTHM_BRIGHT_ID, self.params.rhythm_bright as u8),
                11 => send_event!(output, LEAD_BRIGHT_ID, self.params.lead_bright as u8),
                12 => send_event!(output, DEEP_ID, self.params.deep as u8),
                13 => send_event!(output, LEAD_ID, self.params.lead as u8),
                14 => send_event!(output, POST_EQ_ID, self.params.post_eq as u8),
                15 => send_event!(output, POST_EQ80_ID, self.params.post_eq_80),
                16 => send_event!(output, POST_EQ240_ID, self.params.post_eq_240),
                17 => send_event!(output, POST_EQ750_ID, self.params.post_eq_750),
                18 => send_event!(output, POST_EQ2200_ID, self.params.post_eq_2200),
                19 => send_event!(output, POST_EQ6600_ID, self.params.post_eq_6600),
                20 => send_event!(output, OVERSAMPLING_ID, self.params.oversampling as u8),
                21 => send_event!(output, TUBE_SWAP_V1A, self.params.v1a as u8),
                22 => send_event!(output, TUBE_SWAP_V1B, self.params.v1b as u8),
                23 => send_event!(output, TUBE_SWAP_V3B, self.params.v3b as u8),
                24 => send_event!(output, TUBE_SWAP_V4A, self.params.v4a as u8),
                25 => send_event!(output, TUBE_SWAP_V2A, self.params.v2a as u8),
                26 => send_event!(output, TUBE_SWAP_V2B, self.params.v2b as u8),
                _ => {}
            }
            self.dirty_param_id &= !(1 << idx);
        }
    }

    pub fn process(&mut self, input: f32) -> f32 {
        // VC is the B+ supply from the last stage of the preamp
        const SCALE: f64 = 1.0 / mk2cp_lib::VC;
        self.sampler.process(input as f64, |v_in| {
            let s1_out = self.stage1.process(v_in);
            let s2_out = self.stage2.process(s1_out);
            let s3_out = self.stage3.process(s2_out);
            self.post_eq.process(s3_out) * SCALE
        }) as f32
    }
}


pub struct Mk2cpAudioProcessor<'a> {
    pub preamp: Preamp<'a>,
    pub host: HostAudioProcessorHandle<'a>,
}

impl<'a> PluginAudioProcessor<'a, Mk2cpSharedParams, Mk2cpMainThread<'a>> for Mk2cpAudioProcessor<'a> {
    fn activate(
        host: HostAudioProcessorHandle<'a>,
        _main_thread: &mut Mk2cpMainThread<'a>,
        shared: &'a Mk2cpSharedParams,
        audio_config: PluginAudioConfiguration,
    ) -> Result<Self, PluginError> {
        Ok(Self {
            preamp: Preamp::new(audio_config.sample_rate, shared),
            host,
        })
    }

    fn process(
        &mut self,
        _process: Process,
        mut audio: Audio,
        events: Events,
    ) -> Result<ProcessStatus, PluginError> {
        let mut port_pair = audio
            .port_pair(0)
            .ok_or(PluginError::Message("No I/O port found"))?;

        let mut paired_channels = port_pair
            .channels()?
            .into_f32()
            .ok_or(PluginError::Message("Expected f32 I/O"))?;

        self.preamp.try_update_state();

        for batch in events.input.batch() {
            for event in batch.events() {
                self.preamp.handle_events(event);
            }

            let bounds = batch.sample_bounds();

            let mut channels = paired_channels.iter_mut();
            let ch0 = channels.next();
            let ch1 = channels.next();

            match (ch0, ch1) {
                (Some(channel_pair), None) => {
                    match channel_pair {
                        ChannelPair::InputOutput(i, o) => {
                            i[bounds].iter().zip(&mut o[bounds]).for_each(|(i, o)| {
                                *o = self.preamp.process(*i);
                            });
                        },
                        ChannelPair::InPlace(b) => {
                            b[bounds].iter_mut().for_each(|s| {
                                *s = self.preamp.process(*s);
                            });
                        },
                        _ => {}
                    }
                },
                (Some(left), Some(right)) => {
                    match (left, right) {
                        (ChannelPair::InputOutput(i_l, o_l), ChannelPair::InputOutput(i_r, o_r)) => {
                            let i_l = &i_l[bounds];
                            let i_r = &i_r[bounds];
                            let o_l = &mut o_l[bounds];
                            let o_r = &mut o_r[bounds];

                            for i in 0..i_l.len() {
                                let mono_in = (i_l[i] + i_r[i]) * 0.5;
                                let processed = self.preamp.process(mono_in);
                                o_l[i] = processed;
                                o_r[i] = processed;
                            }
                        },
                        (ChannelPair::InPlace(l), ChannelPair::InPlace(r)) => {
                            l[bounds].iter_mut().zip(&mut r[bounds]).for_each(|(l, r)| {
                                let sample = (*l + *r) * 0.5;
                                let processed = self.preamp.process(sample);
                                *l = processed;
                                *r = processed;
                            });
                        },
                        (ChannelPair::InPlace(io), ChannelPair::InputOutput(i, o))
                        | (ChannelPair::InputOutput(i, o), ChannelPair::InPlace(io)) => {
                            let i0 = &i[bounds];
                            let io = &mut io[bounds];
                            let o0 = &mut o[bounds];

                            for i in 0..i0.len() {
                                let mono_in = (i0[i] + io[i]) * 0.5;
                                let processed = self.preamp.process(mono_in);
                                io[i] = processed;
                                o0[i] = processed;
                            }
                        }
                        (ChannelPair::OutputOnly(o0), ChannelPair::InputOutput(i0, o1))
                        | (ChannelPair::InputOutput(i0, o1), ChannelPair::OutputOnly(o0)) => {
                            let i0 = &i0[bounds];
                            let o0 = &mut o0[bounds];
                            let o1 = &mut o1[bounds];

                            for i in 0..i0.len() {
                                let processed = self.preamp.process(i0[i]);
                                o0[i] = processed;
                                o1[i] = processed;
                            }
                        }
                        (ChannelPair::InPlace(io), ChannelPair::OutputOnly(o))
                        | (ChannelPair::OutputOnly(o), ChannelPair::InPlace(io)) => {
                            io[bounds].iter_mut().zip(&mut o[bounds]).for_each(|(io, o)| {
                                let processed = self.preamp.process(*io);
                                *io = processed;
                                *o = processed;
                            });
                        }
                        _ => {}
                    }
                },
                _ => {}
            }
        }

        if self.preamp.dirty_param_id != 0 {
            self.preamp.send_param_events(events.output);
            self.host.request_callback();
        }

        Ok(ProcessStatus::ContinueIfNotQuiet)
    }
}

impl PluginAudioProcessorParams for Mk2cpAudioProcessor<'_> {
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
