use std::sync::atomic::Ordering::*;

use clack_extensions::params::PluginAudioProcessorParams;
use clack_plugin::events::spaces::CoreEventSpace;
use clack_plugin::host::HostAudioProcessorHandle;
use clack_plugin::events::event_types::*;
use clack_plugin::plugin::*;
use clack_plugin::prelude::*;
use clack_plugin::utils::Cookie;

use mk2cp_lib::{
    coupling::{Stage1, Stage2, Stage3},
    post_eq_2::PostEq,
};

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
    ($i:literal, $output:ident, $id:ident, $value:expr) => {{
        let _ = $output.try_push(ParamGestureBeginEvent::new($i as u32, $id));
        let _ = $output.try_push(param_value_event!($i, $id, $value as f64));
        let _ = $output.try_push(ParamGestureEndEvent::new($i as u32, $id));
    }};
}

pub struct Preamp<'a> {
    pub stage1: Stage1,
    pub stage2: Stage2,
    pub stage3: Stage3,
    pub post_eq: PostEq,
    pub params: LocalParams,
    pub shared: &'a Mk2cpSharedParams,
    pub dirty_params: [DirtyParams; 19],
}

impl<'a> Preamp<'a> {
    pub fn new(sample_rate: f64, shared: &'a Mk2cpSharedParams) -> Self {
        Self {
            stage1: Stage1::with_sample_rate(sample_rate),
            stage2: Stage2::with_sample_rate(sample_rate),
            stage3: Stage3::with_sample_rate(sample_rate),
            post_eq: PostEq::with_sample_rate(sample_rate),

            params: LocalParams::from_shared_params(&shared.params),
            shared,
            dirty_params: [DirtyParams::None; 19],
        }
    }

    #[inline]
    pub fn set_sample_rate(&mut self, sample_rate: f64) {
        self.stage1.set_sample_rate(sample_rate, 1.0);
        self.stage2.set_sample_rate(sample_rate, 1.0);
        self.stage3.set_sample_rate(sample_rate, 1.0);
        self.post_eq.set_sample_rate(sample_rate, 1.0);
    }

    #[inline]
    pub fn push_dirty_params(&mut self, dirty: DirtyParams) {
        match dirty {
            DirtyParams::None => {},
            DirtyParams::Volume1 => self.dirty_params[0] = dirty,
            DirtyParams::Treble => self.dirty_params[1] = dirty,
            DirtyParams::Bass => self.dirty_params[2] = dirty,
            DirtyParams::Middle => self.dirty_params[3] = dirty,
            DirtyParams::Master1 => self.dirty_params[4] = dirty,
            DirtyParams::LeadDrive => self.dirty_params[5] = dirty,
            DirtyParams::LeadMaster => self.dirty_params[6] = dirty,
            DirtyParams::BassShift => self.dirty_params[7] = dirty,
            DirtyParams::TrebleShift => self.dirty_params[8] = dirty,
            DirtyParams::RhythmBright => self.dirty_params[9] = dirty,
            DirtyParams::LeadBright => self.dirty_params[10] = dirty,
            DirtyParams::Deep => self.dirty_params[11] = dirty,
            DirtyParams::Lead => self.dirty_params[12] = dirty,
            DirtyParams::PostEq => self.dirty_params[13] = dirty,
            DirtyParams::PostEq80 => self.dirty_params[14] = dirty,
            DirtyParams::PostEq240 => self.dirty_params[15] = dirty,
            DirtyParams::PostEq750 => self.dirty_params[16] = dirty,
            DirtyParams::PostEq2200 => self.dirty_params[17] = dirty,
            DirtyParams::PostEq6600 => self.dirty_params[18] = dirty,
        }
    }

    #[inline]
    pub fn lead_channel(&mut self, active: bool) {
        if active != self.stage2.circuit.lead {
            self.stage2.circuit.lead_channel(active);
            self.stage3.circuit.lead_channel(active);
            self.stage2.set_dirty();
            self.stage3.set_dirty();
            self.push_dirty_params(DirtyParams::Lead);
        }
    }

    #[inline]
    pub fn post_eq(&mut self, active: bool) {
        if active != self.post_eq.circuit.active {
            self.params.post_eq = active;
            self.post_eq.circuit.set_active(active);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq);
        }
    }

    #[inline]
    pub fn set_volume1(&mut self, val: f32) {
        if val != self.params.volume1 {
            self.params.volume1 = val;
            self.stage1.circuit.set_volume1(val as f64);
            self.stage1.set_dirty();
            self.push_dirty_params(DirtyParams::Volume1);
        }
    }

    #[inline]
    pub fn set_treble(&mut self, val: f32) {
        if val != self.params.treble {
            self.params.treble = val;
            self.stage1.circuit.set_treble(val as f64);
            self.stage1.set_dirty();
            self.push_dirty_params(DirtyParams::Treble);
        }
    }

    #[inline]
    pub fn set_bass(&mut self, val: f32) {
        if val != self.params.bass {
            self.params.bass = val;
            self.stage1.circuit.set_bass(val as f64);
            self.stage1.set_dirty();
            self.push_dirty_params(DirtyParams::Bass);
        }
    }

    #[inline]
    pub fn set_middle(&mut self, val: f32) {
        if val != self.params.middle {
            self.params.middle = val;
            self.stage1.circuit.set_middle(val as f64);
            self.stage1.set_dirty();
            self.push_dirty_params(DirtyParams::Middle);
        }
    }

    #[inline]
    pub fn set_master(&mut self, val: f32) {
        if val != self.params.master {
            self.params.master = val;
            self.stage3.circuit.set_master(val as f64);
            self.stage3.set_dirty();
            self.push_dirty_params(DirtyParams::Master1);
        }
    }

    #[inline]
    pub fn set_lead_drive(&mut self, val: f32) {
        if val != self.params.lead_drive {
            self.params.lead_drive = val;
            self.stage2.circuit.set_lead_drive(val as f64);
            self.stage2.set_dirty();
            self.push_dirty_params(DirtyParams::LeadDrive);
        }
    }

    #[inline]
    pub fn set_lead_master(&mut self, val: f32) {
        if val != self.params.lead_master {
            self.params.lead_master = val;
            self.stage3.circuit.set_lead_master(val as f64);
            self.stage3.set_dirty();
            self.push_dirty_params(DirtyParams::LeadMaster);
        }
    }

    #[inline]
    pub fn bass_shift(&mut self, active: bool) {
        if active != self.params.bass_shift {
            self.params.bass_shift = active;
            self.stage1.circuit.bass_shift(active);
            self.stage1.set_dirty();
            self.push_dirty_params(DirtyParams::BassShift);
        }
    }

    #[inline]
    pub fn treble_shift(&mut self, active: bool) {
        if active != self.params.treble_shift {
            self.params.treble_shift = active;
            self.stage1.circuit.trebble_shift(active);
            self.stage1.set_dirty();
            self.push_dirty_params(DirtyParams::TrebleShift);
        }
    }

    #[inline]
    pub fn rhythm_bright(&mut self, active: bool) {
        if active != self.params.rhythm_bright {
            self.params.rhythm_bright = active;
            self.stage1.circuit.rhythm_bright(active);
            self.stage1.set_dirty();
            self.push_dirty_params(DirtyParams::RhythmBright);
        }
    }

    #[inline]
    pub fn lead_bright(&mut self, active: bool) {
        if active != self.params.lead_bright {
            self.params.lead_bright = active;
            self.stage2.circuit.lead_bright(active);
            self.stage2.set_dirty();
            self.push_dirty_params(DirtyParams::LeadBright);
        }
    }

    #[inline]
    pub fn deep(&mut self, active: bool) {
        if active != self.params.deep {
            self.params.deep = active;
            self.stage3.circuit.deep(active);
            self.stage3.set_dirty();
            self.push_dirty_params(DirtyParams::Deep);
        }
    }

    #[inline]
    pub fn set_80hz(&mut self, val: f32) {
        if val != self.params.post_eq_80 {
            self.params.post_eq_80 = val;
            self.post_eq.circuit.set_80_hz(val as f64);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq80);
        }
    }

    #[inline]
    pub fn set_240hz(&mut self, val: f32) {
        if val != self.params.post_eq_240 {
            self.params.post_eq_240 = val;
            self.post_eq.circuit.set_240_hz(val as f64);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq240);
        }
    }

    #[inline]
    pub fn set_750hz(&mut self, val: f32) {
        if val != self.params.post_eq_750 {
            self.params.post_eq_750 = val;
            self.post_eq.circuit.set_750_hz(val as f64);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq750);
        }
    }

    #[inline]
    pub fn set_2200hz(&mut self, val: f32) {
        if val != self.params.post_eq_2200 {
            self.params.post_eq_2200 = val;
            self.post_eq.circuit.set_2200_hz(val as f64);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq2200);
        }
    }

    #[inline]
    pub fn set_6600hz(&mut self, val: f32) {
        if val != self.params.post_eq_6600 {
            self.params.post_eq_6600 = val;
            self.post_eq.circuit.set_6600_hz(val as f64);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq6600);
        }
    }

    #[inline]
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

    #[inline]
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
                _ => {}
            }
        }
    }

    #[inline]
    pub fn send_param_events(&mut self, output: &mut OutputEvents) {
        self.dirty_params.iter_mut().for_each(|dirty|{
            match dirty {
                DirtyParams::None => {},
                DirtyParams::Volume1 => send_event!(0, output, VOLUME_ID, self.params.volume1),
                DirtyParams::Treble => send_event!(1, output, TREBLE_ID, self.params.treble),
                DirtyParams::Bass => send_event!(2, output, BASS_ID, self.params.bass),
                DirtyParams::Middle => send_event!(3, output, MIDDLE_ID, self.params.middle),
                DirtyParams::Master1 => send_event!(4, output, MASTER1_ID, self.params.master),
                DirtyParams::LeadDrive => send_event!(5, output, LEAD_DRIVE_ID, self.params.lead_drive),
                DirtyParams::LeadMaster => send_event!(6, output, LEAD_MASTER_ID, self.params.lead_master),
                DirtyParams::BassShift => send_event!(7, output, BASS_SHIFT_ID, self.params.bass_shift as u8),
                DirtyParams::TrebleShift => send_event!(8, output, TREBLE_SHIFT_ID, self.params.treble_shift as u8),
                DirtyParams::RhythmBright => send_event!(9, output, RHYTHM_BRIGHT_ID, self.params.rhythm_bright as u8),
                DirtyParams::LeadBright => send_event!(10, output, LEAD_BRIGHT_ID, self.params.lead_bright as u8),
                DirtyParams::Deep => send_event!(11, output, DEEP_ID, self.params.deep as u8),
                DirtyParams::Lead => send_event!(12, output, LEAD_ID, self.params.lead as u8),
                DirtyParams::PostEq => send_event!(13, output, POST_EQ_ID, self.params.post_eq as u8),
                DirtyParams::PostEq80 => send_event!(14, output, POST_EQ80_ID, self.params.post_eq_80),
                DirtyParams::PostEq240 => send_event!(15, output, POST_EQ240_ID, self.params.post_eq_240),
                DirtyParams::PostEq750 => send_event!(16, output, POST_EQ750_ID, self.params.post_eq_750),
                DirtyParams::PostEq2200 => send_event!(17, output, POST_EQ2200_ID, self.params.post_eq_2200),
                DirtyParams::PostEq6600 => send_event!(18, output, POST_EQ6600_ID, self.params.post_eq_6600),
            }
            *dirty = DirtyParams::None;
        });
    }

    #[inline]
    pub fn process(&mut self, input: f64) -> f64 {
        let s1_out = self.stage1.process(input);
        let s2_out = self.stage2.process(s1_out);
        let s3_out = self.stage3.process(s2_out);
        self.post_eq.process(s3_out)
    }

    #[inline]
    pub fn process_buffered(&mut self, buffer: &mut [f32], scale: f32, num_samples: usize) {
        let buffer = unsafe { buffer.get_unchecked_mut(..num_samples) };
        buffer.iter_mut().for_each(|sample| {
            *sample = self.process((*sample * scale) as f64) as f32;
        });
    }
}

// const PITCH: f32 = 1.0 / 410.0;
const PITCH: f32 = 1.0 / mk2cp_lib::VC as f32;

pub struct Mk2cpAudioProcessor<'a> {
    pub preamp: Preamp<'a>,
    pub host: HostAudioProcessorHandle<'a>,
    // TODO: use lock-free ringbuffer
    pub buffer: Vec<f32>,
}

impl Mk2cpAudioProcessor<'_> {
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

impl<'a> PluginAudioProcessor<'a, Mk2cpSharedParams, Mk2cpMainThread<'a>> for Mk2cpAudioProcessor<'a> {
    fn activate(
        host: HostAudioProcessorHandle<'a>,
        _main_thread: &mut Mk2cpMainThread<'a>,
        shared: &'a Mk2cpSharedParams,
        audio_config: PluginAudioConfiguration,
    ) -> Result<Self, PluginError> {
        let sample_rate = audio_config.sample_rate as f64;
        let num_samples = audio_config.max_frames_count;
        Ok(Self {
            preamp: Preamp::new(sample_rate, shared),
            host,
            buffer: vec![0.0; num_samples as usize],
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

        let num_samples = paired_channels.frames_count() as usize;
        let mut channel_buffer = [None, None];
        let mut scale: f32 = 0.0;

        for (pair, buf) in paired_channels.iter_mut().zip(&mut channel_buffer) {
            *buf = match pair {
                ChannelPair::InputOnly(_) => None,
                ChannelPair::OutputOnly(b) => {
                    scale += 1.0;
                    Some(b)
                }
                ChannelPair::InPlace(b) => {
                    scale += 1.0;
                    Some(b)
                }
                ChannelPair::InputOutput(i, o) => {
                    scale += 1.0;
                    o.copy_from_slice(i);
                    Some(o)
                },
            };
        }

        scale = scale.max(1.0).recip();
        self.preamp.try_update_state();

        for batch in events.input.batch() {
            for event in batch.events() {
                self.preamp.handle_events(event);
            }

            self.set_buffer(&mut channel_buffer, num_samples);
            self.preamp.process_buffered(&mut self.buffer, scale, num_samples);

            for ch in channel_buffer.iter_mut().flatten() {
                for i in 0..num_samples {
                    ch[i] = self.buffer[i] * PITCH
                }
            }
        }

        self.preamp.send_param_events(events.output);
        self.host.request_callback();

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
