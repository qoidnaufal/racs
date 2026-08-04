use clack_extensions::params::PluginAudioProcessorParams;
use clack_plugin::events::spaces::CoreEventSpace;
use clack_plugin::host::HostAudioProcessorHandle;
use clack_plugin::events::event_types::*;
use clack_plugin::plugin::*;
use clack_plugin::prelude::*;
use clack_plugin::utils::Cookie;

use sampler::{Sampler, OversamplingMode};
use mna::{components::triode::TriodeModel, state2::Circuit2};
use slo100_lib::preamp::Preamp;

use crate::params::*;
use crate::main_thread::Slo100MainThread;

struct Slo100Preamp<'a> {
    preamp: Circuit2<Preamp>,
    sampler: Sampler,
    params: AudioParams,
    shared: &'a SharedParams,
    base_sample_rate: f64,
    sample_rate: f64,
    dirty_param_id: u32,
}

macro_rules! impl_audio_params {
    ($($update:ident, $field:ident, $dirty:ident);* $(;)?) => {
        $(
            fn $update(&mut self, val: f32) {
                if val != self.params.$field {
                    self.params.$field = val;
                    self.preamp.model.$update(val as f64);
                    self.preamp.set_dirty();
                    self.push_dirty_params(Params::$dirty);
                }
            }
        )*

        fn update_audio_params_if_necessary(&mut self) {
            $(self.$update(self.shared.inner.$field.load());)*
        }
    };
}

macro_rules! impl_tube {
    ($($update:ident, $field:ident, $idx:literal, $dirty:ident);* $(;)?) => {
        $(
            fn $update(&mut self, val: TriodeModel) {
                self.preamp.model.set_tube(val, $idx);
                self.push_dirty_params(Params::$dirty);
            }
        )*

        fn update_tubes_if_necessary(&mut self) {
            $(self.$update(self.shared.inner.$field.load().into());)*
        }
    };
}

macro_rules! impl_switches {
    ($($update:ident, $field:ident, $dirty:ident);* $(;)?) => {
        $(
            fn $update(&mut self, active: bool) {
                if active != self.preamp.model.$field {
                    self.preamp.model.$update(active);
                    self.preamp.set_dirty();
                    self.push_dirty_params(Params::$dirty);
                }
            }
        )*

        fn update_switches_if_necessary(&mut self) {
            $(self.$update(self.shared.inner.$field.load(core::sync::atomic::Ordering::Relaxed));)*
        }
    };
}

macro_rules! send_event {
    ($output:ident, $param:ident, $value:expr) => {{
        const ID: ClapId = Params::$param.id();
        let _ = $output.try_push(ParamGestureBeginEvent::new(0, ID));
        let _ = $output.try_push(ParamValueEvent::new(0, ID, Pckn::match_all(), $value as f64, Cookie::empty()));
        let _ = $output.try_push(ParamGestureEndEvent::new(0, ID));
    }};
}

impl<'a> Slo100Preamp<'a> {
    fn new(base_sample_rate: f64, shared: &'a SharedParams) -> Self {
        let mode: OversamplingMode = shared.inner.oversampling.load().into();
        let params = AudioParams::from_atomic_params(&shared.inner);
        let sample_rate = base_sample_rate * mode.factor();

        Self {
            preamp: Circuit2::new(sample_rate),
            sampler: Sampler::new(mode),
            params,
            shared,
            base_sample_rate,
            sample_rate,
            dirty_param_id: 0,
        }
    }

    fn push_dirty_params(&mut self, params: Params) {
        self.dirty_param_id |= 1 << (params as u32 + 1);
    }

    fn set_sampling_mode(&mut self, mode: OversamplingMode) {
        if mode != self.sampler.mode {
            self.sampler.mode = mode;

            let old = self.sample_rate;
            let new = self.base_sample_rate * mode.factor();
            self.sample_rate = new;

            self.preamp.set_sample_rate(new, old);
            self.preamp.set_dirty();
            self.push_dirty_params(Params::Oversampling);
        }
    }

    impl_audio_params!(
        set_gain1, gain1, Gain1;
        set_gain2, gain2, Gain2;
        set_bass, bass, Bass;
        set_mid, mid, Mid;
        set_treble, treble, Treble;
        set_master1, master1, Master1;
        set_master2, master2, Master2;
        set_presence, presence, Presence;
    );

    impl_tube!(
        set_v1b, v1b, 0, TubeV1B;
        set_v1a, v1a, 1, TubeV1A;
        set_v2a, v2a, 2, TubeV2A;
        set_v2b, v2b, 3, TubeV2B;
    );

    impl_switches!(
        toggle_od, od, Overdrive;
        toggle_crunch, crunch, Crunch;
        toggle_bright, bright, Bright;
    );

    fn update_state_if_necessary(&mut self) {
        if !self.shared.is_dirty() { return }

        self.update_audio_params_if_necessary();
        self.update_tubes_if_necessary();
        self.update_switches_if_necessary();
    }

    pub(crate) fn handle_events(&mut self, event: &UnknownEvent) {
        if let Some(CoreEventSpace::ParamValue(e)) = event.as_core_event() {
            let val = e.value() as f32;
            let active = val == 1.0;

            match e.param_id().map(ClapId::get) {
                Some(0) => self.set_gain1(val),
                Some(1) => self.set_gain2(val),
                Some(2) => self.set_bass(val),
                Some(3) => self.set_mid(val),
                Some(4) => self.set_treble(val),
                Some(5) => self.set_master1(val),
                Some(6) => self.set_master2(val),
                Some(7) => self.set_presence(val),
                Some(8) => self.set_sampling_mode(val.into()),
                Some(9) => self.set_v1b(val.into()),
                Some(10) => self.set_v1a(val.into()),
                Some(11) => self.set_v2a(val.into()),
                Some(12) => self.set_v2b(val.into()),
                Some(13) => self.toggle_od(active),
                Some(14) => self.toggle_crunch(active),
                Some(15) => self.toggle_bright(active),
                _ => {},
            }
        }
    }

    fn send_param_events(&mut self, output: &mut OutputEvents) {
        while self.dirty_param_id != 0 {
            let idx = self.dirty_param_id.trailing_zeros();
            match idx {
                1 => send_event!(output, Gain1, self.params.gain1),
                2 => send_event!(output, Gain2, self.params.gain2),
                3 => send_event!(output, Bass, self.params.bass),
                4 => send_event!(output, Mid, self.params.mid),
                5 => send_event!(output, Treble, self.params.treble),
                6 => send_event!(output, Master1, self.params.master1),
                7 => send_event!(output, Master2, self.params.master2),
                8 => send_event!(output, Presence, self.params.presence),
                9 => send_event!(output, Oversampling, self.sampler.mode as u8),
                10 => send_event!(output, TubeV1B, self.preamp.model.channel_tubes.models[0] as u8),
                11 => send_event!(output, TubeV1A, self.preamp.model.channel_tubes.models[1] as u8),
                12 => send_event!(output, TubeV2A, self.preamp.model.channel_tubes.models[2] as u8),
                13 => send_event!(output, TubeV2B, self.preamp.model.channel_tubes.models[3] as u8),
                14 => send_event!(output, Overdrive, self.preamp.model.od as u8),
                15 => send_event!(output, Crunch, self.preamp.model.crunch as u8),
                16 => send_event!(output, Bright, self.preamp.model.bright as u8),
                _ => {}
            }
            self.dirty_param_id &= !(1 << idx);
        }
    }

    fn process(&mut self, input: f32) -> f32 {
        const SCALE: f64 = 1.0 / 150.0;
        self.sampler.process(input as f64, |v_in| {
            self.preamp.process(v_in) * SCALE
        }) as f32
    }
}

pub struct Slo100AudioProcessor<'a> {
    preamp: Slo100Preamp<'a>,
    host: HostAudioProcessorHandle<'a>,
}

impl<'a> PluginAudioProcessor<'a, SharedParams, Slo100MainThread<'a>> for Slo100AudioProcessor<'a> {
    fn activate(
        host: HostAudioProcessorHandle<'a>,
        _main_thread: &mut Slo100MainThread<'a>,
        shared: &'a SharedParams,
        audio_config: PluginAudioConfiguration,
    ) -> Result<Self, PluginError>
    {
        Ok(Self {
            preamp: Slo100Preamp::new(audio_config.sample_rate, shared),
            host,
        })
    }

    fn process(
        &mut self,
        _process: Process,
        mut audio: Audio,
        events: Events,
    ) -> Result<ProcessStatus, PluginError>
    {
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

impl PluginAudioProcessorParams for Slo100AudioProcessor<'_> {
    fn flush(
        &mut self,
        input_parameter_changes: &InputEvents,
        _output_parameter_changes: &mut OutputEvents,
    )
    {
        for event in input_parameter_changes {
            self.preamp.handle_events(event);
        }
    }
}
