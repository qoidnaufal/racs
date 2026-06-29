use math::vecf;
use math::vector::*;
use math::matrix::Matrix;
use mna::circuit::*;
use mna::state::NonLinearState;
use mna::components::triode::{TriodeModel, TriodeSimdOutput};
use mna::components::linear::*;

use crate::VE;
use crate::Channel;

const N000: usize = 0;
const N001: usize = 1;
const N002: usize = 2;
const N003: usize = 3;
const N004: usize = 4;
const N005: usize = 5;
const N006: usize = 6;
const N007: usize = 7;
const N008: usize = 8;

const N009: usize = 9;
const N010: usize = 10;
const N011: usize = 11;
const N012: usize = 12;
const N013: usize = 13;
const N014: usize = 14;

const SWITCHES: usize = 3;
const NODES: usize = 15 + SWITCHES;
const VS: usize = 2;
const ELEM: usize = NODES + VS;
const LEN: usize = ELEM * ELEM;

pub struct Stage1 {
    pub c2: Capacitor,
    pub c3: Capacitor,
    pub c9: Capacitor,

    pub config: Configs,

    pub c4: Capacitor,
    pub c5: Capacitor,
    pub c6: Capacitor,
    pub c7: Capacitor,
    pub c8: Capacitor,

    pub v1a_cag: Capacitor,
    pub v1a_cak: Capacitor,
    pub v1a_cgk: Capacitor,

    pub v1b_cag: Capacitor,
    pub v1b_cak: Capacitor,
    pub v1b_cgk: Capacitor,

    pub channel: Channel,
    pub cached_x: [VecF<ELEM>; 3],
    pub cache_index: Option<usize>,

    pub v1a: TriodeModel,
    pub v1b: TriodeModel,
}

const R_GAIN: f64 = 1e6;
const R_BASS: f64 = 250e3;
const R_MIDDLE: f64 = 10e3;
const R_TREBBLE: f64 = 250e3;

pub struct ChannelConfig {
    pub gain: Potentiometer,
    pub trebble: Potentiometer,
    pub mid: VariResistor,
    pub bass: VariResistor,
    pub bright: bool,
    pub treble_shift: bool,
    pub bass_shift: bool,
}

impl ChannelConfig {
    pub const fn new(
        gain: f64,
        trebble: f64,
        mid: f64,
        bass: f64,
        bright: bool,
        treble_shift: bool,
        bass_shift: bool
    ) -> Self {
        Self {
            gain: Potentiometer::new(R_GAIN, gain),
            trebble: Potentiometer::new(R_TREBBLE, trebble),
            mid: VariResistor::new(R_MIDDLE, mid),
            bass: VariResistor::new(R_BASS, bass),
            bright,
            treble_shift,
            bass_shift,
        }
    }

    /// ch3 will use the lead drive from stage2
    pub fn update_gain(&mut self, scale: f64) {
        self.gain.update(R_GAIN, scale);
    }

    pub fn update_trebble(&mut self, scale: f64) {
        self.trebble.update(R_TREBBLE, scale);
    }

    pub fn update_mid(&mut self, scale: f64) {
        self.mid.update(R_MIDDLE, scale);
    }

    pub fn update_bass(&mut self, scale: f64) {
        self.bass.update(R_BASS, scale);
    }

    /// ch3 always open, use bright switch from stage2 instead
    pub fn toggle_bright(&mut self, active: bool) {
        self.bright = active
    }

    pub fn toggle_trebble_shift(&mut self, active: bool) {
        self.treble_shift = active
    }

    pub fn toggle_bass_shift(&mut self, active: bool) {
        self.bass_shift = active
    }
}

pub struct Configs {
    ch1: ChannelConfig,
    ch2: ChannelConfig,
    ch3: ChannelConfig,
}

const DEFAULT_CONFIG: Configs = Configs {
    ch1: ChannelConfig::new(0.5, 0.6, 0.33, 0.3, false, false, true),
    ch2: ChannelConfig::new(0.5, 0.6, 0.46, 0.3, true, true, false),
    ch3: ChannelConfig::new(0.75, 0.8, 0.33, 0.25, true, true, false),
};

impl Stage1 {
    pub fn update_ch1(&mut self, f: impl FnOnce(&mut ChannelConfig)) -> bool {
        f(&mut self.config.ch1);
        self.channel.is_rhythm1_channel()
    }

    pub fn update_ch2(&mut self, f: impl FnOnce(&mut ChannelConfig)) -> bool {
        f(&mut self.config.ch2);
        self.channel.is_rhythm2_channel()
    }

    /// `bright switch` use `bright lead` from stage 2
    /// `gain` use `lead drive` from stage2
    pub fn update_ch3(&mut self, f: impl FnOnce(&mut ChannelConfig)) -> bool {
        f(&mut self.config.ch3);
        self.channel.is_lead_channel()
    }

    pub fn set_channel(&mut self, channel: Channel) {
        if channel != self.channel {
            self.cache_index = Some(self.channel as usize);
            self.channel = channel;
        }
    }

    fn swap_state_if_necessary(&mut self, mna: &mut NonLinearState<NODES, ELEM, LEN>) {
        if let Some(idx) = self.cache_index.take() {
            self.cached_x[idx] = mna.x;
            mna.x = self.cached_x[self.channel as usize];
        }
    }
}

impl Mna for Stage1 {
    type State = NonLinearState<NODES, ELEM, LEN>;

    fn new(sample_rate: f64) -> Self {
        Self {
            c2: Capacitor::new(0.47e-6, sample_rate),
            c3: Capacitor::new(15e-6, sample_rate),
            c9: Capacitor::new(15e-6, sample_rate),

            config: DEFAULT_CONFIG,

            c4: Capacitor::new(0.047e-6, sample_rate),
            c5: Capacitor::new(0.1e-6, sample_rate),
            c6: Capacitor::new(250e-12, sample_rate),
            c7: Capacitor::new(750e-12, sample_rate),
            c8: Capacitor::new(120e-12, sample_rate),

            v1a_cag: Capacitor::cag_triode(sample_rate),
            v1a_cak: Capacitor::cak_triode(sample_rate),
            v1a_cgk: Capacitor::cgk_triode(sample_rate),

            v1b_cag: Capacitor::cag_triode(sample_rate),
            v1b_cak: Capacitor::cak_triode(sample_rate),
            v1b_cgk: Capacitor::cgk_triode(sample_rate),

            cached_x: [vecf!(); 3],
            cache_index: None,
            channel: Channel::Lead,

            v1a: TriodeModel::Rsd1,
            v1b: TriodeModel::Rsd1,
        }
    }

    fn stamp_resistors(&self, state: &mut Self::State) {
        const RESISTORS: math::matrix::Matrix<LEN, ELEM> = mna::build_resistor!(
            ELEM, NODES, {
                r1: 1e6   => (N010,),
                r2: 1.5e3 => (N011,),
                r3: 15e3  => (N007,),
                r4: 150e3 => (N008, N009),
                r5: 100e3 => (N009, N004),
                r6: 10e6  => (N000, N001),
                r7: 100e3 => (N008, N012),
                r9: 1.5e3 => (N014,),
            }
        );
        state.set_resistors(RESISTORS);
    }

    fn update_sample_rate(&mut self, new: f64, old: f64) {
        self.c2.update_sample_rate(new, old);
        self.c3.update_sample_rate(new, old);
        self.c9.update_sample_rate(new, old);
        self.c4.update_sample_rate(new, old);
        self.c5.update_sample_rate(new, old);
        self.c6.update_sample_rate(new, old);
        self.c7.update_sample_rate(new, old);
        self.c8.update_sample_rate(new, old);
    }

    fn stamp_linear(&self, state: &mut Self::State) {
        state.stamp_voltage_source_a_gnd(N010, 0);
        state.stamp_voltage_source_a_gnd(N008, 1);

        match self.channel {
            Channel::Rhythm1 => {
                state.stamp_switch_ideal(N002, N006, SWITCHES, 0, self.config.ch1.bright);
                state.stamp_switch_ideal(N000, N001, SWITCHES, 1, self.config.ch1.treble_shift);
                state.stamp_switch_ideal_gnd(N007, SWITCHES, 2, self.config.ch1.bass_shift);

                state.stamp_potentiometer_gnd(N002, N013, &self.config.ch1.gain);
                state.stamp_potentiometer(N001, N002, N003, &self.config.ch1.trebble);
                state.stamp_vari_resistor(N003, N005, &self.config.ch1.bass);
                state.stamp_vari_resistor_gnd(N005, &self.config.ch1.mid);
            },
            Channel::Rhythm2 => {
                state.stamp_switch_ideal(N002, N006, SWITCHES, 0, self.config.ch2.bright);
                state.stamp_switch_ideal(N000, N001, SWITCHES, 1, self.config.ch2.treble_shift);
                state.stamp_switch_ideal_gnd(N007, SWITCHES, 2, self.config.ch2.bass_shift);

                state.stamp_potentiometer_gnd(N002, N013, &self.config.ch2.gain);
                state.stamp_potentiometer(N001, N002, N003, &self.config.ch2.trebble);
                state.stamp_vari_resistor(N003, N005, &self.config.ch2.bass);
                state.stamp_vari_resistor_gnd(N005, &self.config.ch2.mid);
            },
            Channel::Lead => {
                state.stamp_switch_ideal(N002, N006, SWITCHES, 0, false);
                state.stamp_switch_ideal(N000, N001, SWITCHES, 1, self.config.ch3.treble_shift);
                state.stamp_switch_ideal_gnd(N007, SWITCHES, 2, self.config.ch3.bass_shift);

                state.stamp_potentiometer_gnd(N002, N013, &self.config.ch3.gain);
                state.stamp_potentiometer(N001, N002, N003, &self.config.ch3.trebble);
                state.stamp_vari_resistor(N003, N005, &self.config.ch3.bass);
                state.stamp_vari_resistor_gnd(N005, &self.config.ch3.mid);
            },
        }

        state.stamp_capacitor_gnd(N011, &self.c2);
        state.stamp_capacitor(N011, N007, &self.c3);
        state.stamp_capacitor_gnd(N014, &self.c9);

        state.stamp_capacitor(N004, N005, &self.c4);
        state.stamp_capacitor(N004, N003, &self.c5);
        state.stamp_capacitor(N009, N001, &self.c6);
        state.stamp_capacitor(N009, N000, &self.c7);
        state.stamp_capacitor(N006, N013, &self.c8);

        state.stamp_capacitor(N009, N010, &self.v1a_cag);
        state.stamp_capacitor(N009, N011, &self.v1a_cak);
        state.stamp_capacitor(N010, N011, &self.v1a_cgk);

        state.stamp_capacitor(N012, N013, &self.v1b_cag);
        state.stamp_capacitor(N012, N014, &self.v1b_cak);
        state.stamp_capacitor(N013, N014, &self.v1b_cgk);
    }

    fn stamp_reactive_state(&self, state: &mut Self::State) {

        state.stamp_capacitor_z_state_gnd(N011, &self.c2);
        state.stamp_capacitor_z_state(N011, N007, &self.c3);
        state.stamp_capacitor_z_state_gnd(N014, &self.c9);

        state.stamp_capacitor_z_state(N004, N005, &self.c4);
        state.stamp_capacitor_z_state(N004, N003, &self.c5);
        state.stamp_capacitor_z_state(N009, N001, &self.c6);
        state.stamp_capacitor_z_state(N009, N000, &self.c7);
        state.stamp_capacitor_z_state(N006, N013, &self.c8);

        state.stamp_capacitor_z_state(N009, N010, &self.v1a_cag);
        state.stamp_capacitor_z_state(N009, N011, &self.v1a_cak);
        state.stamp_capacitor_z_state(N010, N011, &self.v1a_cgk);

        state.stamp_capacitor_z_state(N012, N013, &self.v1b_cag);
        state.stamp_capacitor_z_state(N012, N014, &self.v1b_cak);
        state.stamp_capacitor_z_state(N013, N014, &self.v1b_cgk);
    }

    fn set_input(&self, state: &mut Self::State, input: f64) {
        state.set_input(0, input);
        state.set_input(1, VE);
    }

    #[cfg(target_feature = "neon")]
    fn stamp_non_linear(&self, state: &mut Self::State) {
        let v_p_1a = state.next_x[N009];
        let v_g_1a = state.next_x[N010];
        let v_k_1a = state.next_x[N011];

        let v_p_1b = state.next_x[N012];
        let v_g_1b = state.next_x[N013];
        let v_k_1b = state.next_x[N014];

        let TriodeSimdOutput {
            ig,
            ip,
            g_grid,
            g_plate,
            g_m,
        } = TriodeSimdOutput::calc_simd_2(
            self.v1a,
            self.v1b,
            [v_p_1a - v_k_1a, v_p_1b - v_k_1b],
            [v_g_1a - v_k_1a, v_g_1b - v_k_1b]
        );

        let i_p_1a = ip[0] - g_plate[0] * (v_p_1a - v_k_1a) - g_m[0] * (v_g_1a - v_k_1a);
        let i_g_1a = ig[0] - g_grid[0] * (v_g_1a - v_k_1a);
        let i_p_1b = ip[1] - g_plate[1] * (v_p_1b - v_k_1b) - g_m[1] * (v_g_1b - v_k_1b);
        let i_g_1b = ig[1] - g_grid[1] * (v_g_1b - v_k_1b);

        state.stamp_current_source(N009, N011, i_p_1a);
        state.stamp_current_source(N010, N011, i_g_1a);
        state.stamp_current_source(N012, N014, i_p_1b);
        state.stamp_current_source(N013, N014, i_g_1b);

        state.stamp_conductance(N009, N011, g_plate[0]);
        state.stamp_conductance(N010, N011, g_grid[0]);
        state.stamp_transconductance(N009, N010, N011, g_m[0]);

        state.stamp_conductance(N012, N014, g_plate[1]);
        state.stamp_conductance(N013, N014, g_grid[1]);
        state.stamp_transconductance(N012, N013, N014, g_m[1]);
    }

    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear(&self, state: &mut Self::State) {
        let v_p_1a = state.next_x[N009];
        let v_g_1a = state.next_x[N010];
        let v_k_1a = state.next_x[N011];

        let v_p_1b = state.next_x[N012];
        let v_g_1b = state.next_x[N013];
        let v_k_1b = state.next_x[N014];

        let state_1a = self.v1a.calc(v_p_1a - v_k_1a, v_g_1a - v_k_1a);
        let state_1b = self.v1b.calc(v_p_1b - v_k_1b, v_g_1b - v_k_1b);

        let i_p_1a = state_1a.ip - state_1a.g_plate * (v_p_1a - v_k_1a) - state_1a.g_m * (v_g_1a - v_k_1a);
        let i_g_1a = state_1a.ig - state_1a.g_grid * (v_g_1a - v_k_1a);
        let i_p_1b = state_1b.ip - state_1b.g_plate * (v_p_1b - v_k_1b) - state_1b.g_m * (v_g_1b - v_k_1b);
        let i_g_1b = state_1b.ig - state_1b.g_grid * (v_g_1b - v_k_1b);

        state.stamp_current_source(N009, N011, i_p_1a);
        state.stamp_current_source(N010, N011, i_g_1a);
        state.stamp_current_source(N012, N014, i_p_1b);
        state.stamp_current_source(N013, N014, i_g_1b);

        state.stamp_conductance(N009, N011, state_1a.g_plate);
        state.stamp_conductance(N010, N011, state_1a.g_grid);
        state.stamp_transconductance(N009, N010, N011, state_1a.g_m);

        state.stamp_conductance(N012, N014, state_1b.g_plate);
        state.stamp_conductance(N013, N014, state_1b.g_grid);
        state.stamp_transconductance(N012, N013, N014, state_1b.g_m);
    }

    fn process(&mut self, state: &mut Self::State) -> f64 {
        self.swap_state_if_necessary(state);
        state.solve2(self, N009);

        state.update_capacitor_z_state_gnd(N011, &mut self.c2);
        state.update_capacitor_z_state(N011, N007, &mut self.c3);
        state.update_capacitor_z_state_gnd(N014, &mut self.c9);

        state.update_capacitor_z_state(N004, N005, &mut self.c4);
        state.update_capacitor_z_state(N004, N003, &mut self.c5);
        state.update_capacitor_z_state(N009, N001, &mut self.c6);
        state.update_capacitor_z_state(N009, N000, &mut self.c7);
        state.update_capacitor_z_state(N006, N013, &mut self.c8);

        state.update_capacitor_z_state(N009, N010, &mut self.v1a_cag);
        state.update_capacitor_z_state(N009, N011, &mut self.v1a_cak);
        state.update_capacitor_z_state(N010, N011, &mut self.v1a_cgk);

        state.update_capacitor_z_state(N012, N013, &mut self.v1b_cag);
        state.update_capacitor_z_state(N012, N014, &mut self.v1b_cak);
        state.update_capacitor_z_state(N013, N014, &mut self.v1b_cgk);

        state.x[N012]
    }
}
