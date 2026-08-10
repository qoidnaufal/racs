use std::sync::atomic::Ordering::*;

use clack_extensions::params::PluginAudioProcessorParams;
use clack_plugin::events::spaces::CoreEventSpace;
use clack_plugin::host::HostAudioProcessorHandle;
use clack_plugin::events::event_types::*;
use clack_plugin::plugin::*;
use clack_plugin::prelude::*;
use clack_plugin::utils::Cookie;

use mna::components::triode::TriodeModel;
use mna::state2::Circuit2;
use sampler::*;
use mk2cp_lib::{
    preamp2::Preamp,
    post_eq_3::GraphEq,
};

use crate::params::*;
use crate::Mk2cpMainThread;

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
            $(self.$update(self.shared.params.$field.load());)*
        }
    };
}

macro_rules! impl_eq_params {
    ($($update:ident, $field:ident, $dirty:ident);* $(;)?) => {
        $(
            fn $update(&mut self, val: f32) {
                if val != self.params.$field {
                    self.params.$field = val;
                    self.post_eq.model.$update(val as f64);
                    self.post_eq.set_dirty();
                    self.push_dirty_params(Params::$dirty);
                }
            }
        )*

        fn update_eq_params_if_necessary(&mut self) {
            $(self.$update(self.shared.params.$field.load());)*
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
            $(self.$update(self.shared.params.$field.load().into());)*
        }
    };
}

macro_rules! impl_switches {
    ($($update:ident, $field:ident, $dirty:ident);* $(;)?) => {
        $(
            fn $update(&mut self, active: bool) {
                if active != self.preamp.model.$field {
                    self.preamp.model.$update(active);
                    self.preamp.switch_is_toggled();
                    self.push_dirty_params(Params::$dirty);
                }
            }
        )*

        fn update_switches_if_necessary(&mut self) {
            $(self.$update(self.shared.params.$field.load(core::sync::atomic::Ordering::Relaxed));)*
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

struct Mk2cpPreamp<'a> {
    preamp: Circuit2<Preamp>,
    post_eq: Circuit2<GraphEq>,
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
            preamp: Circuit2::new(sample_rate),
            post_eq: Circuit2::new(sample_rate),
            sampler: Sampler::new(mode),
            params,
            shared,
            base_sample_rate,
            sample_rate,
            dirty_param_id: 0,
        }
    }

    fn push_dirty_params(&mut self, dirty: Params) {
        self.dirty_param_id |= 1 << (dirty as u32 + 1);
    }

    fn set_sampling_mode(&mut self, mode: OversamplingMode) {
        if mode != self.sampler.mode {
            self.sampler.mode = mode;

            let new = self.base_sample_rate * mode.factor();
            let old = self.sample_rate;
            self.sample_rate = new;

            self.preamp.set_sample_rate(new, old);
            self.post_eq.set_sample_rate(new, old);

            self.preamp.set_dirty();
            self.post_eq.set_dirty();

            self.push_dirty_params(Params::Oversampling);
        }
    }

    impl_audio_params!(
        set_volume1, volume1, Volume1;
        set_treble, treble, Treble;
        set_bass, bass, Bass;
        set_middle, middle, Bass;
        set_master, master, Master;
        set_lead_drive, lead_drive, LeadDrive;
        set_lead_master, lead_master, LeadMaster;
    );

    impl_eq_params!(
        set_80_hz, post_eq_80, Hz80;
        set_240_hz, post_eq_240, Hz240;
        set_750_hz, post_eq_750, Hz750;
        set_2200_hz, post_eq_2200, Hz22k;
        set_6600_hz, post_eq_6600, Hz66k;
        set_presence, presence, Presence;
    );

    impl_tube!(
        set_v1a, v1a, 0, TubeV1A;
        set_v1b, v1b, 1, TubeV1B;
        set_v3b, v3b, 2, TubeV3B;
        set_v4a, v4a, 3, TubeV4A;
        set_v2b, v2b, 4, TubeV2B;
        set_v2a, v2a, 5, TubeV2A;
    );

    impl_switches!(
        toggle_treble_shift, treble_shift, TrebleShift;
        toggle_bass_shift, bass_shift, BassShift;
        toggle_bright, bright, Bright;
        toggle_lead_bright, lead_bright, LeadBright;
        toggle_deep, deep, Deep;
        toggle_lead, lead, Lead;
    );

    fn toggle_post_eq(&mut self, active: bool) {
        if active != self.post_eq.model.active {
            self.post_eq.model.set_active(active);
            self.post_eq.switch_is_toggled();
            self.push_dirty_params(Params::PostEq);
        }
    }

    fn update_state_if_necessary(&mut self) {
        if !self.shared.params.dirty.swap(false, Relaxed) { return }
        self.update_audio_params_if_necessary();
        self.update_eq_params_if_necessary();
        self.update_switches_if_necessary();
        self.update_tubes_if_necessary();
        self.toggle_post_eq(self.shared.params.post_eq.load(Relaxed));
        self.set_sampling_mode(self.shared.params.oversampling.load().into());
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
                    Some(7) => self.set_80_hz(val),
                    Some(8) => self.set_240_hz(val),
                    Some(9) => self.set_750_hz(val),
                    Some(10) => self.set_2200_hz(val),
                    Some(11) => self.set_6600_hz(val),
                    Some(12) => self.set_presence(val),

                    Some(13) => self.set_sampling_mode(val.into()),
                    Some(14) => self.set_v1a(val.into()),
                    Some(15) => self.set_v1b(val.into()),
                    Some(16) => self.set_v3b(val.into()),
                    Some(17) => self.set_v4a(val.into()),
                    Some(18) => self.set_v2b(val.into()),
                    Some(19) => self.set_v2a(val.into()),

                    Some(20) => self.toggle_bright(active),
                    Some(21) => self.toggle_treble_shift(active),
                    Some(22) => self.toggle_bass_shift(active),
                    Some(23) => self.toggle_deep(active),
                    Some(24) => self.toggle_lead(active),
                    Some(25) => self.toggle_lead_bright(active),
                    Some(26) => self.toggle_post_eq(active),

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
                1 => send_event!(output, Volume1, self.params.volume1),
                2 => send_event!(output, Treble, self.params.treble),
                3 => send_event!(output, Bass, self.params.bass),
                4 => send_event!(output, Middle, self.params.middle),
                5 => send_event!(output, Master, self.params.master),
                6 => send_event!(output, LeadDrive, self.params.lead_drive),
                7 => send_event!(output, LeadMaster, self.params.lead_master),
                8 => send_event!(output, Hz80, self.params.post_eq_80),
                9 => send_event!(output, Hz240, self.params.post_eq_240),
                10 => send_event!(output, Hz750, self.params.post_eq_750),
                11 => send_event!(output, Hz22k, self.params.post_eq_2200),
                12 => send_event!(output, Hz66k, self.params.post_eq_6600),
                13 => send_event!(output, Presence, self.params.presence),

                14 => send_event!(output, Oversampling, self.sampler.mode.factor()),
                15 => send_event!(output, TubeV1A, self.preamp.model.tubes.models[0] as u8),
                16 => send_event!(output, TubeV1B, self.preamp.model.tubes.models[1] as u8),
                17 => send_event!(output, TubeV3B, self.preamp.model.tubes.models[2] as u8),
                18 => send_event!(output, TubeV4A, self.preamp.model.tubes.models[3] as u8),
                19 => send_event!(output, TubeV2B, self.preamp.model.tubes.models[4] as u8),
                20 => send_event!(output, TubeV2A, self.preamp.model.tubes.models[5] as u8),

                21 => send_event!(output, Bright, self.preamp.model.bright as u8),
                22 => send_event!(output, TrebleShift, self.preamp.model.treble_shift as u8),
                23 => send_event!(output, BassShift, self.preamp.model.bass_shift as u8),
                24 => send_event!(output, Deep, self.preamp.model.deep as u8),
                25 => send_event!(output, Lead, self.preamp.model.lead as u8),
                26 => send_event!(output, LeadBright, self.preamp.model.lead_bright as u8),
                27 => send_event!(output, PostEq, self.post_eq.model.active as u8),

                _ => {}
            }
            self.dirty_param_id &= !(1 << idx);
        }
    }

    fn process(&mut self, input: f32) -> f32 {
        self.sampler.process(input as f64, |v_in| {
            let preamp_out = self.preamp.process(v_in);
            self.post_eq.process(preamp_out)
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

        process(&events, &mut self.preamp, &mut paired_channels);

        if self.preamp.dirty_param_id != 0 {
            self.preamp.send_param_events(events.output);
            self.host.request_callback();
        }

        Ok(ProcessStatus::ContinueIfNotQuiet)
    }
}

use clack_plugin::process::audio::PairedChannels;

#[inline(always)]
fn process(events: &Events, preamp: &mut Mk2cpPreamp<'_>, paired_channels: &mut PairedChannels<'_, f32>) {
    for batch in events.input.batch() {
        for event in batch.events() {
            preamp.handle_events(event);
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
                            *o = preamp.process(*i);
                        });
                    },
                    ChannelPair::InPlace(b) => {
                        b[bounds].iter_mut().for_each(|s| {
                            *s = preamp.process(*s);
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
