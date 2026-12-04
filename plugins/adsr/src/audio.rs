use std::sync::atomic::Ordering::*;

use clack_extensions::params::PluginAudioProcessorParams;
use clack_plugin::events::spaces::CoreEventSpace;
use clack_plugin::host::HostAudioProcessorHandle;
use clack_plugin::events::event_types::*;
use clack_plugin::plugin::*;
use clack_plugin::prelude::*;
use clack_plugin::utils::Cookie;

use crate::params::*;
use crate::AdsrMainThread;

macro_rules! impl_audio_params {
    ($($update:ident, $field:ident, $dirty:ident);* $(;)?) => {
        $(
            fn $update(&mut self, val: f32) {
                if val != self.envelope.$field {
                    self.envelope.$field = val;
                    self.push_dirty_params(Params::$dirty);
                }
            }
        )*

        fn update_audio_params_if_necessary(&mut self) {
            $(self.$update(self.shared.params.$field.load());)*
        }
    };
}

macro_rules! send_event {
    ($output:ident, $param:ident, $value:expr) => {{
        let id = Params::$param.id();
        let _ = $output.try_push(ParamGestureBeginEvent::new(0, id));
        let _ = $output.try_push(ParamValueEvent::new(0, id, Pckn::match_all(), $value as f64, Cookie::empty()));
        let _ = $output.try_push(ParamGestureEndEvent::new(0, id));
    }};
}

#[derive(Clone, Copy, PartialEq)]
enum Gate { On, Off }

fn coeff(time_s: f32, sample_rate: f32) -> f32 {
    (-1.0 / (time_s * sample_rate)).exp()
}

struct Detector {
    fast: f32,            // fast envelope follower (onset detection)
    slow: f32,            // slow envelope follower (reference level)
    fast_att: f32,
    fast_rel: f32,
    slow_att: f32,
    slow_rel: f32,

    open_thresh: f32,     // linear, e.g. -40 dB
    close_thresh: f32,    // linear, lower than open (hysteresis), e.g. -50 dB
    retrig_ratio: f32,    // fast > slow * ratio => new pick (e.g. 2.0 = +6 dB)

    gate_open: bool,
    hold_samples: u32,    // signal must stay below close_thresh this long
    hold_counter: u32,
    lockout_samples: u32, // minimum time between retriggers
    lockout_counter: u32,
}

impl Detector {
    fn new(sr: f32) -> Self {
        let db_to_v = |d: f32| 10f32.powf(d / 20.0);

        Self {
            fast: 0.0,
            slow: 0.0,
            fast_att: coeff(0.0005, sr),
            fast_rel: coeff(0.015, sr),
            slow_att: coeff(0.200, sr),
            slow_rel: coeff(0.150, sr),
            open_thresh: db_to_v(-48.0),
            close_thresh: db_to_v(-65.0),
            retrig_ratio: 2.2,
            gate_open: false,
            hold_samples: (0.300 * sr) as u32,
            hold_counter: 0,
            lockout_samples: (0.025 * sr) as u32,
            lockout_counter: 0,
        }
    }

    #[inline]
    fn follow(env: &mut f32, x: f32, att: f32, rel: f32) {
        let c = if x > *env { att } else { rel };
        *env = c * *env + (1.0 - c) * x;
        if *env < 1e-12 { *env = 0.0 }
    }

    #[inline]
    fn process(&mut self, input: f32) -> Option<Gate> {
        let x = input.abs();
        Self::follow(&mut self.fast, x, self.fast_att, self.fast_rel);
        Self::follow(&mut self.slow, x, self.slow_att, self.slow_rel);
        self.lockout_counter = self.lockout_counter.saturating_sub(1);

        if !self.gate_open {
            if self.fast > self.open_thresh {
                self.gate_open = true;
                self.hold_counter = self.hold_samples;
                self.lockout_counter = self.lockout_samples;
                return Some(Gate::On);
            }
        } else {
            // Re-pick while the previous note is still ringing
            if self.lockout_counter == 0
                && self.fast > self.open_thresh
                && self.fast > self.slow * self.retrig_ratio
            {
                self.lockout_counter = self.lockout_samples;
                self.hold_counter = self.hold_samples;
                return Some(Gate::On); // retrigger
            }

            // Close the gate when the level has been low long enough
            if self.slow < self.close_thresh {
                if self.hold_counter == 0 {
                    self.gate_open = false;
                    return Some(Gate::Off);
                }
                self.hold_counter -= 1;
            } else {
                self.hold_counter = self.hold_samples;
            }
        }
        None
    }
}

struct Delay {
    buffer: Vec<f32>,
    cursor: usize,
}

impl Delay {
    fn new(time: f32, sample_rate: f32) -> Self {
        let num_sample = (time * sample_rate) as usize;
        Self {
            buffer: vec![0f32; num_sample],
            cursor: 0,
        }
    }

    fn process(&mut self, input: f32) -> f32 {
        let delayed = self.buffer[self.cursor];
        self.buffer[self.cursor] = input;
        self.cursor = (self.cursor + 1) % self.buffer.len();
        delayed
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum State {
    Attack(f32),
    Decay(f32),
    Sustain,
    Release(f32),
    Stop,
}

struct Adsr<'a> {
    envelope: Envelope,
    state: State,
    sample_rate: f32,
    shared: &'a AdsrSharedParams,
    detector: Detector,
    delay: Delay,
    level: f32,
    seg_from: f32,
    dirty_param_id: u32,
}

impl<'a> Adsr<'a> {
    fn new(sample_rate: f32, shared: &'a AdsrSharedParams) -> Self {
        Self {
            envelope: Envelope::from_shared_params(&shared.params),
            state: State::Stop,
            sample_rate,
            shared,
            detector: Detector::new(sample_rate),
            delay: Delay::new(0.003, sample_rate),
            level: 0.0,
            seg_from: 0.0,
            dirty_param_id: 0,
        }
    }

    fn push_dirty_params(&mut self, dirty: Params) {
        self.dirty_param_id |= 1 << (dirty as u32 + 1);
    }

    impl_audio_params!(
        set_attack, attack, Attack;
        set_decay, decay, Decay;
        set_sustain, sustain, Sustain;
        set_release, release, Release;
    );

    fn update_state_if_necessary(&mut self) {
        if !self.shared.params.dirty.swap(false, Relaxed) { return }
        self.update_audio_params_if_necessary();
    }

    fn handle_events(&mut self, event: &UnknownEvent) {
        match event.as_core_event() {
            Some(CoreEventSpace::ParamValue(param)) => {
                let val = param.value() as f32;
                let p = &self.shared.params;
                match param.param_id().map(ClapId::get) {
                    Some(0) => { self.set_attack(val); p.set_attack(val); },
                    Some(1) => { self.set_decay(val); p.set_decay(val); },
                    Some(2) => { self.set_sustain(val); p.set_sustain(val); },
                    Some(3) => { self.set_release(val); p.set_release(val); },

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
                1 => send_event!(output, Attack, self.envelope.attack),
                2 => send_event!(output, Decay, self.envelope.decay),
                3 => send_event!(output, Sustain, self.envelope.sustain),
                4 => send_event!(output, Release, self.envelope.release),

                _ => {}
            }
            self.dirty_param_id &= !(1 << idx);
        }
    }

    fn note_on(&mut self) {
        // self.seg_from = self.level;
        self.seg_from = 0.0;
        self.state = State::Attack(0.0);
    }

    fn note_off(&mut self) {
        if self.state != State::Stop {
            self.seg_from = self.level;
            self.state = State::Release(0.0);
        }
    }

    pub fn process(&mut self, input: f32) -> f32 {
        let delayed = self.delay.process(input);

        match self.detector.process(input) {
            Some(Gate::On) => self.note_on(),
            Some(Gate::Off) => self.note_off(),
            None => {},
        }

        let factor = match self.state {
            State::Attack(state) => {
                let a = (self.envelope.attack * self.sample_rate).max(1.0);
                self.state = if state >= a { State::Decay(0.0) } else { State::Attack(state + 1.0) };
                let t = (state / a).min(1.0);
                let t = t * t;
                self.seg_from + (1.0 - self.seg_from) * t
            },
            State::Decay(state) => {
                let d = (self.envelope.decay * self.sample_rate).max(1.0);
                self.state = if state >= d { State::Sustain } else { State::Decay(state + 1.0) };
                1.0 - (1.0 - self.envelope.sustain) * (state / d).min(1.0)
            },
            State::Sustain => self.envelope.sustain,
            State::Release(state) => {
                let r = (self.envelope.release * self.sample_rate).max(1.0);
                self.state = if state >= r { State::Stop } else { State::Release(state + 1.0) };
                self.seg_from * (1.0 - (state / r).min(1.0))
            },
            State::Stop => 0.0,
        };

        self.level = factor;
        factor * delayed
    }
}


pub struct AdsrAudioProcessor<'a> {
    processor: Adsr<'a>,
    host: HostAudioProcessorHandle<'a>,
}

impl<'a> PluginAudioProcessor<'a, AdsrSharedParams, AdsrMainThread<'a>> for AdsrAudioProcessor<'a> {
    fn activate(
        host: HostAudioProcessorHandle<'a>,
        _main_thread: &mut AdsrMainThread<'a>,
        shared: &'a AdsrSharedParams,
        audio_config: PluginAudioConfiguration,
    ) -> Result<Self, PluginError> {
        Ok(Self {
            processor: Adsr::new(audio_config.sample_rate as f32, shared),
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

        self.processor.update_state_if_necessary();

        process(&events, &mut self.processor, &mut paired_channels);

        if self.processor.dirty_param_id != 0 {
            self.processor.send_param_events(events.output);
            self.host.request_callback();
        }

        Ok(ProcessStatus::ContinueIfNotQuiet)
    }
}

use clack_plugin::process::audio::PairedChannels;

#[inline(always)]
fn process(events: &Events, preamp: &mut Adsr<'_>, paired_channels: &mut PairedChannels<'_, f32>) {
    for batch in events.input.batch() {
        for event in batch.events() { preamp.handle_events(event) }
        let bounds = batch.sample_bounds();
        let mut channels = paired_channels.iter_mut();
        let ch0 = channels.next();
        let ch1 = channels.next();

        match (ch0, ch1) {
            (Some(channel_pair), None) => {
                match channel_pair {
                    ChannelPair::InputOutput(i, o) => {
                        i[bounds].iter().zip(&mut o[bounds]).for_each(|(i, o)| *o = preamp.process(*i));
                    },
                    ChannelPair::InPlace(b) => b[bounds].iter_mut().for_each(|s| *s = preamp.process(*s)),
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
                            let processed = preamp.process(mono_in);
                            o_l[i] = processed;
                            o_r[i] = processed;
                        }
                    },
                    (ChannelPair::InPlace(l), ChannelPair::InPlace(r)) => {
                        l[bounds].iter_mut().zip(&mut r[bounds]).for_each(|(l, r)| {
                            let sample = (*l + *r) * 0.5;
                            let processed = preamp.process(sample);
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
                            let processed = preamp.process(mono_in);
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
                            let processed = preamp.process(i0[i]);
                            o0[i] = processed;
                            o1[i] = processed;
                        }
                    }
                    (ChannelPair::InPlace(io), ChannelPair::OutputOnly(o))
                    | (ChannelPair::OutputOnly(o), ChannelPair::InPlace(io)) => {
                        io[bounds].iter_mut().zip(&mut o[bounds]).for_each(|(io, o)| {
                            let processed = preamp.process(*io);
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
}

impl PluginAudioProcessorParams for AdsrAudioProcessor<'_> {
    fn flush(
        &mut self,
        input_parameter_changes: &InputEvents,
        _output_parameter_changes: &mut OutputEvents,
    ) {
        for event in input_parameter_changes {
            self.processor.handle_events(event);
        }
    }
}
