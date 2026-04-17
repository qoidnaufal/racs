use std::sync::atomic::Ordering::*;

use clack_extensions::params::PluginAudioProcessorParams;
use clack_plugin::events::spaces::CoreEventSpace;
use clack_plugin::host::HostAudioProcessorHandle;
use clack_plugin::events::event_types::*;
use clack_plugin::plugin::*;
use clack_plugin::prelude::*;
use clack_plugin::utils::Cookie;

use mk2cp_lib::{
    coupling::{
        v1a_v1b_coupling::Stage1,
        v3b_v4a_coupling::Stage2,
        v2a_v2b_coupling::Stage3,
    },
    post_eq::PostEq,
};

use crate::params::*;
use crate::Mk2cpMainThread;

#[derive(Clone, Copy)]
pub enum DirtyParams {
    Volume1(f32),
    Treble(f32),
    Bass(f32),
    Middle(f32),
    Master1(f32),
    LeadDrive(f32),
    LeadMaster(f32),
    BassShift(bool),
    TrebleShift(bool),
    RhythmBright(bool),
    LeadBright(bool),
    Deep(bool),
    Lead(bool),
    PostEq(bool),
    PostEq80(f32),
    PostEq240(f32),
    PostEq750(f32),
    PostEq2200(f32),
    PostEq6600(f32),
}

impl PartialEq for DirtyParams {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Volume1(l), Self::Volume1(r)) => l == r,
            (Self::Treble(l), Self::Treble(r)) => l == r,
            (Self::Bass(l), Self::Bass(r)) => l == r,
            (Self::Middle(l), Self::Middle(r)) => l == r,
            (Self::Master1(l), Self::Master1(r)) => l == r,
            (Self::LeadDrive(l), Self::LeadDrive(r)) => l == r,
            (Self::LeadMaster(l), Self::LeadMaster(r)) => l == r,
            (Self::BassShift(l), Self::BassShift(r)) => l == r,
            (Self::TrebleShift(l), Self::TrebleShift(r)) => l == r,
            (Self::RhythmBright(l), Self::RhythmBright(r)) => l == r,
            (Self::LeadBright(l), Self::LeadBright(r)) => l == r,
            (Self::Deep(l), Self::Deep(r)) => l == r,
            (Self::Lead(l), Self::Lead(r)) => l == r,
            (Self::PostEq(l), Self::PostEq(r)) => l == r,
            (Self::PostEq80(l), Self::PostEq80(r)) => l == r,
            (Self::PostEq240(l), Self::PostEq240(r)) => l == r,
            (Self::PostEq750(l), Self::PostEq750(r)) => l == r,
            (Self::PostEq2200(l), Self::PostEq2200(r)) => l == r,
            (Self::PostEq6600(l), Self::PostEq6600(r)) => l == r,
            _ => false
        }
    }
}

impl Eq for DirtyParams {}

macro_rules! param_value_event {
    ($id:ident, $value:expr) => {
        ParamValueEvent::new(
            0,
            $id,
            Pckn::match_all(),
            $value,
            Cookie::empty()
        )
    };
}

impl DirtyParams {
    pub fn param_value_event(&self) -> ParamValueEvent {
        match self {
            Self::Volume1(val) => param_value_event!(VOLUME_ID, *val as f64),
            Self::Treble(val) => param_value_event!(TREBLE_ID, *val as f64),
            Self::Bass(val) => param_value_event!(BASS_ID, *val as f64),
            Self::Middle(val) => param_value_event!(MIDDLE_ID, *val as f64),
            Self::Master1(val) => param_value_event!(MASTER1_ID, *val as f64),
            Self::LeadDrive(val) => param_value_event!(LEAD_DRIVE_ID, *val as f64),
            Self::LeadMaster(val) => param_value_event!(LEAD_MASTER_ID, *val as f64),
            Self::BassShift(val) => param_value_event!(BASS_SHIFT_ID, *val as u8 as f64),
            Self::TrebleShift(val) => param_value_event!(TREBLE_SHIFT_ID, *val as u8 as f64),
            Self::RhythmBright(val) => param_value_event!(RHYTHM_BRIGHT_ID, *val as u8 as f64),
            Self::LeadBright(val) => param_value_event!(LEAD_BRIGHT_ID, *val as u8 as f64),
            Self::Deep(val) => param_value_event!(DEEP_ID, *val as u8 as f64),
            Self::Lead(val) => param_value_event!(LEAD_ID, *val as u8 as f64),
            Self::PostEq(val) => param_value_event!(POST_EQ_ID, *val as u8 as f64),
            Self::PostEq80(val) => param_value_event!(POST_EQ80_ID, *val as f64),
            Self::PostEq240(val) => param_value_event!(POST_EQ240_ID, *val as f64),
            Self::PostEq750(val) => param_value_event!(POST_EQ750_ID, *val as f64),
            Self::PostEq2200(val) => param_value_event!(POST_EQ2200_ID, *val as f64),
            Self::PostEq6600(val) => param_value_event!(POST_EQ6600_ID, *val as f64),
        }
    }
}

pub struct Preamp<'a> {
    pub stage1: Stage1,
    pub stage2: Stage2,
    pub stage3: Stage3,
    pub post_eq: PostEq,
    pub params: LocalParams,
    pub shared: &'a Mk2cpSharedParams,
    pub dirty_params: Vec<DirtyParams>,
}

impl<'a> Preamp<'a> {
    pub fn new(sample_rate: f64, shared: &'a Mk2cpSharedParams) -> Self {
        let mut this = Self {
            stage1: Stage1::new(),
            stage2: Stage2::new(),
            stage3: Stage3::new(),
            post_eq: PostEq::new(),

            params: LocalParams::from_shared_params(&shared.params),
            shared,
            dirty_params: Vec::with_capacity(19),
        };

        this.stage1.set_sample_rate(sample_rate, 1.0);
        this.stage2.set_sample_rate(sample_rate, 1.0);
        this.stage3.set_sample_rate(sample_rate, 1.0);
        this.post_eq.set_sample_rate(sample_rate, 1.0);

        this
    }

    pub fn set_sample_rate(&mut self, sample_rate: f64) {
        self.stage1.set_sample_rate(sample_rate, 1.0);
        self.stage2.set_sample_rate(sample_rate, 1.0);
        self.stage3.set_sample_rate(sample_rate, 1.0);
        self.post_eq.set_sample_rate(sample_rate, 1.0);
    }

    pub fn push_dirty_params(&mut self, dirty: DirtyParams) {
        if !self.dirty_params.contains(&dirty) {
            self.dirty_params.push(dirty);
        }
    }

    pub fn lead_channel(&mut self, active: bool) {
        if active != self.stage2.bypassed {
            self.stage2.bypassed = active;
            self.push_dirty_params(DirtyParams::Lead(active));
        }
    }

    pub fn post_eq(&mut self, active: bool) {
        if active != self.post_eq.bypassed {
            self.post_eq.bypassed = active;
            self.push_dirty_params(DirtyParams::PostEq(active));
        }
    }

    pub fn set_volume1(&mut self, val: f32) {
        if val != self.params.volume1 {
            self.params.volume1 = val;
            self.stage1.circuit.set_volume1(val as f64 / 10.0);
            self.stage1.set_dirty();
            self.push_dirty_params(DirtyParams::Volume1(val));
        }
    }

    pub fn set_treble(&mut self, val: f32) {
        if val != self.params.treble {
            self.params.treble = val;
            self.stage1.circuit.set_treble(val as f64 / 10.0);
            self.stage1.set_dirty();
            self.push_dirty_params(DirtyParams::Treble(val));
        }
    }

    pub fn set_bass(&mut self, val: f32) {
        if val != self.params.bass {
            self.params.bass = val;
            self.stage1.circuit.set_bass(val as f64 / 10.0);
            self.stage1.set_dirty();
            self.push_dirty_params(DirtyParams::Bass(val));
        }
    }

    pub fn set_middle(&mut self, val: f32) {
        if val != self.params.middle {
            self.params.middle = val;
            self.stage1.circuit.set_middle(val as f64 / 10.0);
            self.stage1.set_dirty();
            self.push_dirty_params(DirtyParams::Middle(val));
        }
    }

    pub fn set_master(&mut self, val: f32) {
        if val != self.params.master {
            self.params.master = val;
            self.stage3.circuit.set_master(val as f64 / 10.0);
            self.stage3.set_dirty();
            self.push_dirty_params(DirtyParams::Master1(val));
        }
    }

    pub fn set_lead_drive(&mut self, val: f32) {
        if val != self.params.lead_drive {
            self.params.lead_drive = val;
            self.stage2.circuit.set_gain(val as f64 / 10.0);
            self.stage2.set_dirty();
            self.push_dirty_params(DirtyParams::LeadDrive(val));
        }
    }

    pub fn set_lead_master(&mut self, val: f32) {
        if val != self.params.lead_master {
            self.params.lead_master = val;
            self.stage3.circuit.set_lead_master(val as f64 / 10.0);
            self.stage3.set_dirty();
            self.push_dirty_params(DirtyParams::LeadMaster(val));
        }
    }

    pub fn bass_shift(&mut self, active: bool) {
        if active != self.params.bass_shift {
            self.params.bass_shift = active;
            self.stage1.circuit.bass_shift(active);
            self.stage1.set_dirty();
            self.push_dirty_params(DirtyParams::BassShift(active));
        }
    }

    pub fn treble_shift(&mut self, active: bool) {
        if active != self.params.treble_shift {
            self.params.treble_shift = active;
            self.stage1.circuit.trebble_shift(active);
            self.stage1.set_dirty();
            self.push_dirty_params(DirtyParams::TrebleShift(active));
        }
    }

    pub fn rhythm_bright(&mut self, active: bool) {
        if active != self.params.rhythm_bright {
            self.params.rhythm_bright = active;
            self.stage1.circuit.rhythm_bright(active);
            self.stage1.set_dirty();
            self.push_dirty_params(DirtyParams::RhythmBright(active));
        }
    }

    pub fn lead_bright(&mut self, active: bool) {
        if active != self.params.lead_bright {
            self.params.lead_bright = active;
            self.stage2.circuit.lead_bright(active);
            self.stage2.set_dirty();
            self.push_dirty_params(DirtyParams::LeadBright(active));
        }
    }

    pub fn deep(&mut self, active: bool) {
        if active != self.params.deep {
            self.params.deep = active;
            self.stage3.circuit.deep(active);
            self.stage3.set_dirty();
            self.push_dirty_params(DirtyParams::Deep(active));
        }
    }

    pub fn set_80hz(&mut self, val: f32) {
        if val != self.params.post_eq_80 {
            self.params.post_eq_80 = val;
            // self.post_eq.circuit.set_80_hz(0.5 * (1.0 + val as f64 / 12.0));
            self.post_eq.circuit.set_80_hz(val as f64);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq80(val));
        }
    }

    pub fn set_240hz(&mut self, val: f32) {
        if val != self.params.post_eq_240 {
            self.params.post_eq_240 = val;
            // self.post_eq.circuit.set_240_hz(0.5 * (1.0 + val as f64 / 12.0));
            self.post_eq.circuit.set_240_hz(val as f64);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq240(val));
        }
    }

    pub fn set_750hz(&mut self, val: f32) {
        if val != self.params.post_eq_750 {
            self.params.post_eq_750 = val;
            // self.post_eq.circuit.set_750_hz(0.5 * (1.0 + val as f64 / 12.0));
            self.post_eq.circuit.set_750_hz(val as f64);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq750(val));
        }
    }

    pub fn set_2200hz(&mut self, val: f32) {
        if val != self.params.post_eq_2200 {
            self.params.post_eq_2200 = val;
            // self.post_eq.circuit.set_2200_hz(0.5 * (1.0 + val as f64 / 12.0));
            self.post_eq.circuit.set_2200_hz(val as f64);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq2200(val));
        }
    }

    pub fn set_6600hz(&mut self, val: f32) {
        if val != self.params.post_eq_6600 {
            self.params.post_eq_6600 = val;
            // self.post_eq.circuit.set_6600_hz(0.5 * (1.0 + val as f64 / 12.0));
            self.post_eq.circuit.set_6600_hz(val as f64);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq6600(val));
        }
    }

    pub fn try_update_state(&mut self) {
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
    }

    pub fn handle_events(&mut self, event: &UnknownEvent) {
        match event.as_core_event() {
            Some(CoreEventSpace::ParamValue(e)) => {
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
            },
            _ => {}
        }
    }

    pub fn send_param_events(&mut self, output: &mut OutputEvents) {
        if self.dirty_params.is_empty() { return }
        let _ = self.dirty_params.drain(..)
            .map(|dirty| dirty.param_value_event())
            .try_for_each(|event| output.try_push(event));
    }

    pub fn process(&mut self, input: f64) -> f64 {
        let stage2_in = self.stage1.process(input);
        let stage3_in = self.stage2.process(stage2_in);
        // let stage3_in = if !self.stage2.bypassed {
        //     self.stage2.process(stage2_in)
        // } else {
        //     self.stage1.mna.x[17]
        // };
        let post_eq_in = self.stage3.process(stage3_in);
        self.post_eq.process(post_eq_in)
    }

    pub fn process_buf(&mut self, left: &mut [f32], right: &mut [f32]) {
        left.fill(0.0);
        right.fill(0.0);

        for (left, right) in left.iter_mut().zip(right.iter_mut()) {
            *left = self.process(*left as f64) as f32 / 410.0;
            *right = self.process(*right as f64) as f32 / 410.0;
        }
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
        let sample_rate = audio_config.sample_rate;
        Ok(Self {
            preamp: Preamp::new(sample_rate, shared),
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

        let mut output_channels = port_pair
            .channels()?
            .into_f64()
            .ok_or(PluginError::Message("Expected f64 I/O"))?;

        let mut channel_buffer = [None, None];

        for (pair, buf) in output_channels.iter_mut().zip(&mut channel_buffer) {
            *buf = match pair {
                ChannelPair::InputOnly(_) => None,
                ChannelPair::OutputOnly(_) => None,
                ChannelPair::InPlace(b) => Some(b),
                ChannelPair::InputOutput(i, o) => {
                    o.copy_from_slice(i);
                    Some(o)
                },
            };
        }

        self.preamp.try_update_state();

        for batch in events.input.batch() {
            for event in batch.events() {
                self.preamp.handle_events(event);
            }

            for buf in channel_buffer.iter_mut().flatten() {
                for sample in buf.iter_mut() {
                    let processed = self.preamp.process(*sample);
                    *sample = processed / 440.0;
                }
            }
        }

        if self.preamp.params.push_updates(&self.preamp.shared.params) {
            self.host.request_callback();
        }

        self.preamp.send_param_events(events.output);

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
