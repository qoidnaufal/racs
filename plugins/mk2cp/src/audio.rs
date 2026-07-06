use std::sync::atomic::Ordering::*;

use clack_extensions::params::PluginAudioProcessorParams;
use clack_plugin::events::spaces::CoreEventSpace;
use clack_plugin::host::HostAudioProcessorHandle;
use clack_plugin::events::event_types::*;
use clack_plugin::plugin::*;
use clack_plugin::prelude::*;
use clack_plugin::utils::Cookie;

use mna::components::triode::TriodeModel;
use mna::circuit::Circuit;
use sampler::*;
use mk2cp_lib::{
    // stage1::Stage1,
    // stage2::Stage2,
    // stage3::Stage3,
    preamp::Preamp,
    post_eq_2::GraphEq,
};

use crate::params::*;
use crate::Mk2cpMainThread;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DirtyParams {
    Volume1 = 1,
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

struct Mk2cpPreamp<'a> {
    // stage1: Circuit<Stage1>,
    // stage2: Circuit<Stage2>,
    // stage3: Circuit<Stage3>,
    preamp: Circuit<Preamp>,
    post_eq: Circuit<GraphEq>,
    sampler: Sampler,
    params: AudioParams,
    shared: &'a Mk2cpSharedParams,
    base_sample_rate: f64,
    sample_rate: f64,
    dirty_param_id: u32,
}

impl<'a> Mk2cpPreamp<'a> {
    fn new(base_sample_rate: f64, shared: &'a Mk2cpSharedParams) -> Self {
        let mode: OversamplingMode = shared.params.oversampling.load().into();
        let params = AudioParams::from_shared_params(&shared.params);
        let sample_rate = base_sample_rate * mode.factor();

        Self {
            // stage1: Circuit::new(sample_rate),
            // stage2: Circuit::new(sample_rate),
            // stage3: Circuit::new(sample_rate),
            preamp: Circuit::new(sample_rate),
            post_eq: Circuit::new(sample_rate),
            sampler: Sampler::new(mode),
            params,
            shared,
            base_sample_rate,
            sample_rate,
            dirty_param_id: 0,
        }
    }

    fn push_dirty_params(&mut self, dirty: DirtyParams) {
        self.dirty_param_id |= 1 << (dirty as u32);
    }

    fn set_sampling_mode(&mut self, mode: OversamplingMode) {
        if mode != self.sampler.mode {
            self.sampler.mode = mode;

            let new = self.base_sample_rate * mode.factor();
            let old = self.sample_rate;
            self.sample_rate = new;

            // self.stage1.set_sample_rate(new, old);
            // self.stage2.set_sample_rate(new, old);
            // self.stage3.set_sample_rate(new, old);
            self.preamp.set_sample_rate(new, old);
            self.post_eq.set_sample_rate(new, old);

            // self.stage1.set_dirty();
            // self.stage2.set_dirty();
            // self.stage3.set_dirty();
            self.preamp.set_dirty();
            self.post_eq.set_dirty();

            self.push_dirty_params(DirtyParams::Oversampling);
        }
    }

    fn lead_channel(&mut self, active: bool) {
        // if active != self.stage2.model.lead {
        //     self.stage2.model.lead_channel(active);
        //     self.stage3.model.lead_channel(active);
        //     self.stage2.set_dirty();
        //     self.stage3.set_dirty();
        //     self.push_dirty_params(DirtyParams::Lead);
        // }
        if active != self.preamp.model.lead {
            self.preamp.model.lead_channel(active);
            self.preamp.set_dirty();
            self.push_dirty_params(DirtyParams::Lead);
        }
    }

    fn post_eq(&mut self, active: bool) {
        if active != self.post_eq.model.active {
            self.post_eq.model.set_active(active);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq);
        }
    }

    fn set_volume1(&mut self, val: f32) {
        if val != self.params.volume1 {
            self.params.volume1 = val;
            // self.stage1.model.set_volume1(val as f64);
            // self.stage1.set_dirty();
            self.preamp.model.set_volume1(val as f64);
            self.preamp.set_dirty();
            self.push_dirty_params(DirtyParams::Volume1);
        }
    }

    fn set_treble(&mut self, val: f32) {
        if val != self.params.treble {
            self.params.treble = val;
            // self.stage1.model.set_treble(val as f64);
            // self.stage1.set_dirty();
            self.preamp.model.set_treble(val as f64);
            self.preamp.set_dirty();
            self.push_dirty_params(DirtyParams::Treble);
        }
    }

    fn set_bass(&mut self, val: f32) {
        if val != self.params.bass {
            self.params.bass = val;
            // self.stage1.model.set_bass(val as f64);
            // self.stage1.set_dirty();
            self.preamp.model.set_bass(val as f64);
            self.preamp.set_dirty();
            self.push_dirty_params(DirtyParams::Bass);
        }
    }

    fn set_middle(&mut self, val: f32) {
        if val != self.params.middle {
            self.params.middle = val;
            // self.stage1.model.set_middle(val as f64);
            // self.stage1.set_dirty();
            self.preamp.model.set_middle(val as f64);
            self.preamp.set_dirty();
            self.push_dirty_params(DirtyParams::Middle);
        }
    }

    fn set_master(&mut self, val: f32) {
        if val != self.params.master {
            self.params.master = val;
            // self.stage3.model.set_master(val as f64);
            // self.stage3.set_dirty();
            self.preamp.model.set_master(val as f64);
            self.preamp.set_dirty();
            self.push_dirty_params(DirtyParams::Master1);
        }
    }

    fn set_lead_drive(&mut self, val: f32) {
        if val != self.params.lead_drive {
            self.params.lead_drive = val;
            // self.stage2.model.set_lead_drive(val as f64);
            // self.stage2.set_dirty();
            self.preamp.model.set_lead_drive(val as f64);
            self.preamp.set_dirty();
            self.push_dirty_params(DirtyParams::LeadDrive);
        }
    }

    fn set_lead_master(&mut self, val: f32) {
        if val != self.params.lead_master {
            self.params.lead_master = val;
            // self.stage3.model.set_lead_master(val as f64);
            // self.stage3.set_dirty();
            self.preamp.model.set_lead_master(val as f64);
            self.preamp.set_dirty();
            self.push_dirty_params(DirtyParams::LeadMaster);
        }
    }

    fn bass_shift(&mut self, active: bool) {
        // if active != self.stage1.model.bass_shift {
        //     self.stage1.model.bass_shift(active);
        //     self.stage1.set_dirty();
        //     self.push_dirty_params(DirtyParams::BassShift);
        // }
        if active != self.preamp.model.bass_shift {
            self.preamp.model.bass_shift(active);
            self.preamp.set_dirty();
            self.push_dirty_params(DirtyParams::BassShift);
        }
    }

    fn treble_shift(&mut self, active: bool) {
        // if active != self.stage1.model.treble_shift {
        //     self.stage1.model.treble_shift(active);
        //     self.stage1.set_dirty();
        //     self.push_dirty_params(DirtyParams::TrebleShift);
        // }
        if active != self.preamp.model.treble_shift {
            self.preamp.model.treble_shift(active);
            self.preamp.set_dirty();
            self.push_dirty_params(DirtyParams::TrebleShift);
        }
    }

    fn rhythm_bright(&mut self, active: bool) {
        // if active != self.stage1.model.bright {
        //     self.stage1.model.rhythm_bright(active);
        //     self.stage1.set_dirty();
        //     self.push_dirty_params(DirtyParams::RhythmBright);
        // }
        if active != self.preamp.model.bright {
            self.preamp.model.rhythm_bright(active);
            self.preamp.set_dirty();
            self.push_dirty_params(DirtyParams::RhythmBright);
        }
    }

    fn lead_bright(&mut self, active: bool) {
        // if active != self.stage2.model.bright_lead {
        //     self.stage2.model.lead_bright(active);
        //     self.stage2.set_dirty();
        //     self.push_dirty_params(DirtyParams::LeadBright);
        // }
        if active != self.preamp.model.bright_lead {
            self.preamp.model.lead_bright(active);
            self.preamp.set_dirty();
            self.push_dirty_params(DirtyParams::LeadBright);
        }
    }

    fn deep(&mut self, active: bool) {
        // if active != self.stage3.model.deep {
        //     self.stage3.model.deep(active);
        //     self.stage3.set_dirty();
        //     self.push_dirty_params(DirtyParams::Deep);
        // }
        if active != self.preamp.model.deep {
            self.preamp.model.deep(active);
            self.preamp.set_dirty();
            self.push_dirty_params(DirtyParams::Deep);
        }
    }

    fn set_80hz(&mut self, val: f32) {
        if val != self.params.post_eq_80 {
            self.params.post_eq_80 = val;
            self.post_eq.model.set_80_hz(val as f64);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq80);
        }
    }

    fn set_240hz(&mut self, val: f32) {
        if val != self.params.post_eq_240 {
            self.params.post_eq_240 = val;
            self.post_eq.model.set_240_hz(val as f64);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq240);
        }
    }

    fn set_750hz(&mut self, val: f32) {
        if val != self.params.post_eq_750 {
            self.params.post_eq_750 = val;
            self.post_eq.model.set_750_hz(val as f64);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq750);
        }
    }

    fn set_2200hz(&mut self, val: f32) {
        if val != self.params.post_eq_2200 {
            self.params.post_eq_2200 = val;
            self.post_eq.model.set_2200_hz(val as f64);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq2200);
        }
    }

    fn set_6600hz(&mut self, val: f32) {
        if val != self.params.post_eq_6600 {
            self.params.post_eq_6600 = val;
            self.post_eq.model.set_6600_hz(val as f64);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq6600);
        }
    }

    fn set_v1a(&mut self, val: TriodeModel) {
        // if self.stage1.model.v1a != val {
        //     self.stage1.model.v1a = val;
        //     self.push_dirty_params(DirtyParams::TubeSwapV1A);
        // }
        if self.preamp.model.v1a != val {
            self.preamp.model.v1a = val;
            self.push_dirty_params(DirtyParams::TubeSwapV1A);
        }
    }

    fn set_v1b(&mut self, val: TriodeModel) {
        // if self.stage1.model.v1b != val {
        //     self.stage1.model.v1b = val;
        //     self.push_dirty_params(DirtyParams::TubeSwapV1B);
        // }
        if self.preamp.model.v1b != val {
            self.preamp.model.v1b = val;
            self.push_dirty_params(DirtyParams::TubeSwapV1B);
        }
    }

    fn set_v3b(&mut self, val: TriodeModel) {
        // if self.stage2.model.v3b != val {
        //     self.stage2.model.v3b = val;
        //     self.push_dirty_params(DirtyParams::TubeSwapV3B);
        // }
        if self.preamp.model.v3b != val {
            self.preamp.model.v3b = val;
            self.push_dirty_params(DirtyParams::TubeSwapV3B);
        }
    }

    fn set_v4a(&mut self, val: TriodeModel) {
        // if self.stage2.model.v4a != val {
        //     self.stage2.model.v4a = val;
        //     self.push_dirty_params(DirtyParams::TubeSwapV4A);
        // }
        if self.preamp.model.v4a != val {
            self.preamp.model.v4a = val;
            self.push_dirty_params(DirtyParams::TubeSwapV4A);
        }
    }

    fn set_v2a(&mut self, val: TriodeModel) {
        // if self.stage3.model.v2a != val {
        //     self.stage3.model.v2a = val;
        //     self.push_dirty_params(DirtyParams::TubeSwapV2A);
        // }
        if self.preamp.model.v2a != val {
            self.preamp.model.v2a = val;
            self.push_dirty_params(DirtyParams::TubeSwapV2A);
        }
    }

    fn set_v2b(&mut self, val: TriodeModel) {
        // if self.stage3.model.v2b != val {
        //     self.stage3.model.v2b = val;
        //     self.push_dirty_params(DirtyParams::TubeSwapV2B);
        // }
        if self.preamp.model.v2b != val {
            self.preamp.model.v2b = val;
            self.push_dirty_params(DirtyParams::TubeSwapV2B);
        }
    }

    fn update_state_if_necessary(&mut self) {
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

        self.set_sampling_mode(self.shared.params.oversampling.load().into());

        self.set_v1a(self.shared.params.v1a.load().into());
        self.set_v1b(self.shared.params.v1b.load().into());
        self.set_v3b(self.shared.params.v3b.load().into());
        self.set_v4a(self.shared.params.v4a.load().into());
        self.set_v2a(self.shared.params.v2a.load().into());
        self.set_v1b(self.shared.params.v1b.load().into());
    }

    fn handle_events(&mut self, event: &UnknownEvent) {
        match event.as_core_event() {
            Some(CoreEventSpace::ParamValue(param)) => {
                let val = param.value() as f32;
                let active = val == 1.0;
                match param.param_id().map(ClapId::get) {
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

                    Some(19) => self.set_sampling_mode(val.into()),

                    Some(20) => self.set_v1a(val.into()),
                    Some(21) => self.set_v1b(val.into()),
                    Some(22) => self.set_v3b(val.into()),
                    Some(23) => self.set_v4a(val.into()),
                    Some(24) => self.set_v2a(val.into()),
                    Some(25) => self.set_v2b(val.into()),
                    _ => {}
                }
            },
            _ => {},
        }
    }

    fn send_param_events(&mut self, output: &mut OutputEvents) {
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

                // 8 => send_event!(output, BASS_SHIFT_ID, self.stage1.model.bass_shift as u8),
                // 9 => send_event!(output, TREBLE_SHIFT_ID, self.stage1.model.treble_shift as u8),
                // 10 => send_event!(output, RHYTHM_BRIGHT_ID, self.stage1.model.bright as u8),
                // 11 => send_event!(output, LEAD_BRIGHT_ID, self.stage2.model.bright_lead as u8),
                // 12 => send_event!(output, DEEP_ID, self.stage3.model.deep as u8),
                // 13 => send_event!(output, LEAD_ID, self.stage2.model.lead as u8),

                8 => send_event!(output, BASS_SHIFT_ID, self.preamp.model.bass_shift as u8),
                9 => send_event!(output, TREBLE_SHIFT_ID, self.preamp.model.treble_shift as u8),
                10 => send_event!(output, RHYTHM_BRIGHT_ID, self.preamp.model.bright as u8),
                11 => send_event!(output, LEAD_BRIGHT_ID, self.preamp.model.bright_lead as u8),
                12 => send_event!(output, DEEP_ID, self.preamp.model.deep as u8),
                13 => send_event!(output, LEAD_ID, self.preamp.model.lead as u8),

                14 => send_event!(output, POST_EQ_ID, self.post_eq.model.active as u8),
                15 => send_event!(output, POST_EQ80_ID, self.params.post_eq_80),
                16 => send_event!(output, POST_EQ240_ID, self.params.post_eq_240),
                17 => send_event!(output, POST_EQ750_ID, self.params.post_eq_750),
                18 => send_event!(output, POST_EQ2200_ID, self.params.post_eq_2200),
                19 => send_event!(output, POST_EQ6600_ID, self.params.post_eq_6600),
                20 => send_event!(output, OVERSAMPLING_ID, self.sampler.mode as u8),

                // 21 => send_event!(output, TUBE_SWAP_V1A, self.stage1.model.v1a as u8),
                // 22 => send_event!(output, TUBE_SWAP_V1B, self.stage1.model.v1b as u8),
                // 23 => send_event!(output, TUBE_SWAP_V3B, self.stage2.model.v3b as u8),
                // 24 => send_event!(output, TUBE_SWAP_V4A, self.stage2.model.v4a as u8),
                // 25 => send_event!(output, TUBE_SWAP_V2A, self.stage3.model.v2a as u8),
                // 26 => send_event!(output, TUBE_SWAP_V2B, self.stage3.model.v2b as u8),

                21 => send_event!(output, TUBE_SWAP_V1A, self.preamp.model.v1a as u8),
                22 => send_event!(output, TUBE_SWAP_V1B, self.preamp.model.v1b as u8),
                23 => send_event!(output, TUBE_SWAP_V3B, self.preamp.model.v3b as u8),
                24 => send_event!(output, TUBE_SWAP_V4A, self.preamp.model.v4a as u8),
                25 => send_event!(output, TUBE_SWAP_V2A, self.preamp.model.v2a as u8),
                26 => send_event!(output, TUBE_SWAP_V2B, self.preamp.model.v2b as u8),
                _ => {}
            }
            self.dirty_param_id &= !(1 << idx);
        }
    }

    fn process(&mut self, input: f32) -> f32 {
        const SCALE: f64 = 1.0 / mk2cp_lib::VC;

        self.sampler.process(input as f64, |v_in| {
            // let s1_out = self.stage1.process(v_in);
            // let s2_out = self.stage2.process(s1_out);
            // let s3_out = self.stage3.process(s2_out);
            let preamp_out = self.preamp.process(v_in);
            self.post_eq.process(preamp_out) * SCALE
        }) as f32
    }
}


pub struct Mk2cpAudioProcessor<'a> {
    preamp: Mk2cpPreamp<'a>,
    host: HostAudioProcessorHandle<'a>,
}

impl<'a> PluginAudioProcessor<'a, Mk2cpSharedParams, Mk2cpMainThread<'a>> for Mk2cpAudioProcessor<'a> {
    fn activate(
        host: HostAudioProcessorHandle<'a>,
        _main_thread: &mut Mk2cpMainThread<'a>,
        shared: &'a Mk2cpSharedParams,
        audio_config: PluginAudioConfiguration,
    ) -> Result<Self, PluginError> {
        Ok(Self {
            preamp: Mk2cpPreamp::new(audio_config.sample_rate, shared),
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

        self.preamp.update_state_if_necessary();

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
                            let i_0 = &i[bounds];
                            let i_o = &mut io[bounds];
                            let o_0 = &mut o[bounds];

                            for n in 0..i_0.len() {
                                let mono_in = (i_0[n] + i_o[n]) * 0.5;
                                let processed = self.preamp.process(mono_in);
                                i_o[n] = processed;
                                o_0[n] = processed;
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
