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
    Sample,
};

use crate::params::*;
use crate::Mk2cpMainThread;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DirtyParams {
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

macro_rules! gesture_begin {
    ($id:ident) => {
        ParamGestureBeginEvent::new(0, $id)
    };
}

macro_rules! gesture_end {
    ($id:ident) => {
        ParamGestureEndEvent::new(0, $id)
    };
}

macro_rules! send_event {
    ($output:ident, $id:ident, $value:expr) => {{
        let _ = $output.try_push(gesture_begin!($id));
        let _ = $output.try_push(param_value_event!($id, $value as f64));
        let _ = $output.try_push(gesture_end!($id));
    }};
}

pub struct Preamp<'a> {
    pub stage1: Stage1,
    pub stage2: Stage2,
    pub stage3: Stage3,
    pub post_eq: PostEq,
    pub params: LocalParams,
    pub shared: &'a Mk2cpSharedParams,
    pub dirty_params: Vec<DirtyParams>,
    pub input_buf: Vec<f32>,
    pub output_buf: Vec<f32>,
}

impl<'a> Preamp<'a> {
    pub fn new(sample_rate: Sample, shared: &'a Mk2cpSharedParams, num_samples: u32) -> Self {
        Self {
            stage1: Stage1::with_sample_rate(sample_rate),
            stage2: Stage2::with_sample_rate(sample_rate),
            stage3: Stage3::with_sample_rate(sample_rate),
            post_eq: PostEq::with_sample_rate(sample_rate),

            params: LocalParams::from_shared_params(&shared.params),
            shared,
            dirty_params: Vec::with_capacity(19),
            input_buf: vec![0.0; num_samples as usize],
            output_buf: vec![0.0; num_samples as usize],
        }
    }

    #[inline]
    pub fn set_sample_rate(&mut self, sample_rate: Sample) {
        self.stage1.set_sample_rate(sample_rate, 1.0);
        self.stage2.set_sample_rate(sample_rate, 1.0);
        self.stage3.set_sample_rate(sample_rate, 1.0);
        self.post_eq.set_sample_rate(sample_rate, 1.0);
    }

    #[inline]
    pub fn push_dirty_params(&mut self, dirty: DirtyParams) {
        if !self.dirty_params.contains(&dirty) {
            self.dirty_params.push(dirty);
        }
    }

    #[inline]
    pub fn lead_channel(&mut self, active: bool) {
        if !active != self.stage2.bypassed {
            self.stage2.bypassed = !active;
            self.push_dirty_params(DirtyParams::Lead);
        }
    }

    #[inline]
    pub fn post_eq(&mut self, active: bool) {
        if !active != self.post_eq.bypassed {
            self.post_eq.bypassed = !active;
            self.push_dirty_params(DirtyParams::PostEq);
        }
    }

    #[inline]
    pub fn set_volume1(&mut self, val: f32) {
        if val != self.params.volume1 {
            self.params.volume1 = val;
            self.stage1.circuit.set_volume1(val as Sample / 10.0);
            self.stage1.set_dirty();
            self.push_dirty_params(DirtyParams::Volume1);
        }
    }

    #[inline]
    pub fn set_treble(&mut self, val: f32) {
        if val != self.params.treble {
            self.params.treble = val;
            self.stage1.circuit.set_treble(val as Sample / 10.0);
            self.stage1.set_dirty();
            self.push_dirty_params(DirtyParams::Treble);
        }
    }

    #[inline]
    pub fn set_bass(&mut self, val: f32) {
        if val != self.params.bass {
            self.params.bass = val;
            self.stage1.circuit.set_bass(val as Sample / 10.0);
            self.stage1.set_dirty();
            self.push_dirty_params(DirtyParams::Bass);
        }
    }

    #[inline]
    pub fn set_middle(&mut self, val: f32) {
        if val != self.params.middle {
            self.params.middle = val;
            self.stage1.circuit.set_middle(val as Sample / 10.0);
            self.stage1.set_dirty();
            self.push_dirty_params(DirtyParams::Middle);
        }
    }

    #[inline]
    pub fn set_master(&mut self, val: f32) {
        if val != self.params.master {
            self.params.master = val;
            self.stage3.circuit.set_master(val as Sample / 10.0);
            self.stage3.set_dirty();
            self.push_dirty_params(DirtyParams::Master1);
        }
    }

    #[inline]
    pub fn set_lead_drive(&mut self, val: f32) {
        if val != self.params.lead_drive {
            self.params.lead_drive = val;
            self.stage2.circuit.set_gain(val as Sample / 10.0);
            self.stage2.set_dirty();
            self.push_dirty_params(DirtyParams::LeadDrive);
        }
    }

    #[inline]
    pub fn set_lead_master(&mut self, val: f32) {
        if val != self.params.lead_master {
            self.params.lead_master = val;
            self.stage3.circuit.set_lead_master(val as Sample / 10.0);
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
            // self.post_eq.circuit.set_80_hz(0.5 * (1.0 + val as f64 / 12.0));
            self.post_eq.circuit.set_80_hz(val as Sample);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq80);
        }
    }

    #[inline]
    pub fn set_240hz(&mut self, val: f32) {
        if val != self.params.post_eq_240 {
            self.params.post_eq_240 = val;
            // self.post_eq.circuit.set_240_hz(0.5 * (1.0 + val as f64 / 12.0));
            self.post_eq.circuit.set_240_hz(val as Sample);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq240);
        }
    }

    #[inline]
    pub fn set_750hz(&mut self, val: f32) {
        if val != self.params.post_eq_750 {
            self.params.post_eq_750 = val;
            // self.post_eq.circuit.set_750_hz(0.5 * (1.0 + val as f64 / 12.0));
            self.post_eq.circuit.set_750_hz(val as Sample);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq750);
        }
    }

    #[inline]
    pub fn set_2200hz(&mut self, val: f32) {
        if val != self.params.post_eq_2200 {
            self.params.post_eq_2200 = val;
            // self.post_eq.circuit.set_2200_hz(0.5 * (1.0 + val as f64 / 12.0));
            self.post_eq.circuit.set_2200_hz(val as Sample);
            self.post_eq.set_dirty();
            self.push_dirty_params(DirtyParams::PostEq2200);
        }
    }

    #[inline]
    pub fn set_6600hz(&mut self, val: f32) {
        if val != self.params.post_eq_6600 {
            self.params.post_eq_6600 = val;
            // self.post_eq.circuit.set_6600_hz(0.5 * (1.0 + val as f64 / 12.0));
            self.post_eq.circuit.set_6600_hz(val as Sample);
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
        if self.dirty_params.is_empty() { return }
        self.dirty_params.drain(..).for_each(|dirty|{
            match dirty {
                DirtyParams::Volume1 => send_event!(output, VOLUME_ID, self.params.volume1),
                DirtyParams::Treble => send_event!(output, TREBLE_ID, self.params.treble),
                DirtyParams::Bass => send_event!(output, BASS_ID, self.params.bass),
                DirtyParams::Middle => send_event!(output, MIDDLE_ID, self.params.middle),
                DirtyParams::Master1 => send_event!(output, MASTER1_ID, self.params.master),
                DirtyParams::LeadDrive => send_event!(output, LEAD_DRIVE_ID, self.params.lead_drive),
                DirtyParams::LeadMaster => send_event!(output, LEAD_MASTER_ID, self.params.lead_master),
                DirtyParams::BassShift => send_event!(output, BASS_SHIFT_ID, self.params.bass_shift as u8),
                DirtyParams::TrebleShift => send_event!(output, TREBLE_SHIFT_ID, self.params.treble_shift as u8),
                DirtyParams::RhythmBright => send_event!(output, RHYTHM_BRIGHT_ID, self.params.rhythm_bright as u8),
                DirtyParams::LeadBright => send_event!(output, LEAD_BRIGHT_ID, self.params.lead_bright as u8),
                DirtyParams::Deep => send_event!(output, DEEP_ID, self.params.deep as u8),
                DirtyParams::Lead => send_event!(output, LEAD_ID, self.params.lead as u8),
                DirtyParams::PostEq => send_event!(output, POST_EQ_ID, self.params.post_eq as u8),
                DirtyParams::PostEq80 => send_event!(output, POST_EQ80_ID, self.params.post_eq_80),
                DirtyParams::PostEq240 => send_event!(output, POST_EQ240_ID, self.params.post_eq_240),
                DirtyParams::PostEq750 => send_event!(output, POST_EQ750_ID, self.params.post_eq_750),
                DirtyParams::PostEq2200 => send_event!(output, POST_EQ2200_ID, self.params.post_eq_2200),
                DirtyParams::PostEq6600 => send_event!(output, POST_EQ6600_ID, self.params.post_eq_6600),
            }
        });
    }

    #[inline]
    pub fn process(&mut self, input: Sample) -> Sample {
        let stage2_in = self.stage1.process(input);
        // let stage3_in = self.stage2.process(stage2_in);
        let stage3_in = if !self.stage2.bypassed {
            self.stage2.process(stage2_in)
        } else {
            self.stage1.mna.x[17]
        };
        let post_eq_in = self.stage3.process(stage3_in);
        self.post_eq.process(post_eq_in)
    }

    #[inline]
    pub fn process_buf(&mut self, input: *const f32, output: *mut f32, num_samples: usize) {
        for i in 0..num_samples {
            unsafe {
                *output.add(i) = self.process(*input.add(i) as Sample) as f32;
            }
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
        let sample_rate = audio_config.sample_rate as Sample;
        let num_samples = audio_config.max_frames_count;
        Ok(Self {
            preamp: Preamp::new(sample_rate, shared, num_samples),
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

        let num_samples = paired_channels.frames_count() as usize;

        let mut channel_buffer = [None, None];

        for (pair, buf) in paired_channels.iter_mut().zip(&mut channel_buffer) {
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

        // let scale = 1.0 / channel_buffer.iter()
        //     .filter_map(|ch| ch.as_ref().map(|d| d.len()))
        //     .sum::<usize>() as f32;
        let scale = 1.0 / channel_buffer.iter()
            .filter_map(|ch| ch.is_some().then_some(1.0))
            .sum::<f32>();

        for batch in events.input.batch() {
            for event in batch.events() {
                self.preamp.handle_events(event);
            }

            let input = self.preamp.input_buf[..num_samples].as_mut_ptr();
            let output = self.preamp.output_buf[..num_samples].as_mut_ptr();

            for i in 0..num_samples {
                let mut sum = 0.0;
                for ch in channel_buffer.iter().flatten() {
                    sum += ch[i];
                }
                unsafe { *input.add(i) = sum * scale }
            }

            self.preamp.process_buf(input, output, num_samples);

            for i in 0..num_samples {
                for ch in channel_buffer.iter_mut().flatten() {
                    // TODO: use param to modify the pitch
                    unsafe { ch[i] = *output.add(i) / 440.0 }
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
