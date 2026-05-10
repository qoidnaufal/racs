use math::{vecf, create_vec};
use math::vector::*;
use mna::{circuit::*, state::*, tonestack};
use components::triode::{self, TriodeModel, Triode, SimdState};
use components::linear::*;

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
const CACHE: usize = ELEM + ELEM + ELEM;

// const CH_CAPS: usize = 5;
create_vec!(CapZState => [f64; 9]);
create_vec!(ChannelZState => [f64; 15]);
tonestack!(Stage1, V1AV1B, NODES, VS);

pub struct V1AV1B {
    pub r1: Resistor,
    pub r2: Resistor,
    pub r3: Resistor,
    pub r4: Resistor,
    pub r7: Resistor,
    pub r9: Resistor,

    pub c2: Capacitor,
    pub c3: Capacitor,
    pub c9: Capacitor,

    pub config: Configs,

    pub r5: Resistor,
    pub r6: Resistor,
    pub c4: Capacitor,
    pub c5: Capacitor,
    pub c6: Capacitor,
    pub c7: Capacitor,
    pub c8: Capacitor,

    pub channel: Channel,
    pub cached_x: VecF<CACHE>,
    pub cache_index: Option<usize>,

    pub v1a: Triode,
    pub v1b: Triode,
}

const R_GAIN: f64 = 1e6;
const R_BASS: f64 = 250e3;
const R_MIDDLE: f64 = 10e3;
const R_TREBBLE: f64 = 250e3;

pub struct ChannelConfig {
    pub gain: Potentiometer2,
    pub trebble: Potentiometer2,
    pub mid: Potentiometer1,
    pub bass: Potentiometer1,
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
            gain: Potentiometer2::new(R_GAIN, gain),
            trebble: Potentiometer2::new(R_TREBBLE, trebble),
            mid: Potentiometer1::new(R_MIDDLE, mid),
            bass: Potentiometer1::new(R_BASS, bass),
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

// const DEFAULT_GAIN_TOP: f64 = R_GAIN * (1.0 - 0.75);
// const DEFAULT_GAIN_BOT: f64 = R_GAIN * 0.75;
// const DEFAULT_TREBLE_TOP: f64 = R_TREBBLE * (1.0 - 0.8);
// const DEFAULT_TREBLE_BOT: f64 = R_TREBBLE * 0.8;
// const DEFAULT_MIDDLE: f64 = R_MIDDLE * 0.33;
// const DEFAULT_BASS: f64 = R_BASS * 0.25;

const DEFAULT_CONFIG: Configs = Configs {
    ch1: ChannelConfig::new(0.5, 0.6, 0.33, 0.3, false, false, true),
    ch2: ChannelConfig::new(0.5, 0.6, 0.46, 0.3, true, true, false),
    ch3: ChannelConfig::new(0.75, 0.8, 0.33, 0.25, true, true, false),
};

impl V1AV1B {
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

    #[inline]
    pub fn set_channel(&mut self, channel: Channel) {
        if channel != self.channel {
            self.cache_index = Some(self.channel as usize);
            self.channel = channel;
        }
    }

    #[inline(always)]
    fn swap_state_if_necessary(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        if let Some(idx) = self.cache_index.take() {
            unsafe {
                core::ptr::copy_nonoverlapping(
                    mna.x.data.as_ptr(),
                    self.cached_x.data.as_mut_ptr().add(idx * ELEM),
                    ELEM
                );
                core::ptr::copy_nonoverlapping(
                    self.cached_x.data.as_ptr().add(self.channel as usize * ELEM),
                    mna.x.data.as_mut_ptr(),
                    ELEM
                );
            }
        }
    }
}

impl Circuit<NODES, ELEM, LEN> for V1AV1B {
    const INIT: Self = Self {
        r1: Resistor::new(1e6),
        r2: Resistor::new(1.5e3),
        r3: Resistor::new(15e3),
        r4: Resistor::new(150e3),
        r7: Resistor::new(100e3),
        r9: Resistor::new(1.5e3),

        c2: Capacitor::new(0.47e-6),
        c3: Capacitor::new(15e-6),
        c9: Capacitor::new(15e-6),

        config: DEFAULT_CONFIG,

        r5: Resistor::new(100e3),
        r6: Resistor::new(10e6),

        c4: Capacitor::new(0.047e-6),
        c5: Capacitor::new(0.1e-6),
        c6: Capacitor::new(250e-12),
        c7: Capacitor::new(750e-12),
        c8: Capacitor::new(120e-12),

        cached_x: vecf!(),
        cache_index: None,
        channel: Channel::Lead,

        v1a: Triode::new(TriodeModel::Rsd1),
        v1b: Triode::new(TriodeModel::Rsd1),
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        mna.stamp_voltage_source_a_gnd(N010, 0);
        mna.stamp_voltage_source_a_gnd(N008, 1);

        match self.channel {
            Channel::Rhythm1 => {
                mna.stamp_switch_ideal(N002, N006, SWITCHES, 0, self.config.ch1.bright);
                mna.stamp_switch_ideal(N000, N001, SWITCHES, 1, self.config.ch1.treble_shift);
                mna.stamp_switch_ideal_gnd(N007, SWITCHES, 2, self.config.ch1.bass_shift);

                mna.stamp_potentiometer2_gnd(N002, N013, &self.config.ch1.gain);
                mna.stamp_potentiometer2(N001, N002, N003, &self.config.ch1.trebble);
                mna.stamp_potentiometer1(N003, N005, &self.config.ch1.bass);
                mna.stamp_potentiometer1_gnd(N005, &self.config.ch1.mid);
            },
            Channel::Rhythm2 => {
                mna.stamp_switch_ideal(N002, N006, SWITCHES, 0, self.config.ch2.bright);
                mna.stamp_switch_ideal(N000, N001, SWITCHES, 1, self.config.ch2.treble_shift);
                mna.stamp_switch_ideal_gnd(N007, SWITCHES, 2, self.config.ch2.bass_shift);

                mna.stamp_potentiometer2_gnd(N002, N013, &self.config.ch2.gain);
                mna.stamp_potentiometer2(N001, N002, N003, &self.config.ch2.trebble);
                mna.stamp_potentiometer1(N003, N005, &self.config.ch2.bass);
                mna.stamp_potentiometer1_gnd(N005, &self.config.ch2.mid);
            },
            Channel::Lead => {
                mna.stamp_switch_ideal(N002, N006, SWITCHES, 0, false);
                mna.stamp_switch_ideal(N000, N001, SWITCHES, 1, self.config.ch3.treble_shift);
                mna.stamp_switch_ideal_gnd(N007, SWITCHES, 2, self.config.ch3.bass_shift);

                mna.stamp_potentiometer2_gnd(N002, N013, &self.config.ch3.gain);
                mna.stamp_potentiometer2(N001, N002, N003, &self.config.ch3.trebble);
                mna.stamp_potentiometer1(N003, N005, &self.config.ch3.bass);
                mna.stamp_potentiometer1_gnd(N005, &self.config.ch3.mid);
            },
        }

        mna.stamp_resistor_gnd(N010, &self.r1);
        mna.stamp_resistor_gnd(N011, &self.r2);
        mna.stamp_resistor_gnd(N007, &self.r3);
        mna.stamp_resistor(N008, N009, &self.r4);
        mna.stamp_resistor(N008, N012, &self.r7);
        mna.stamp_resistor_gnd(N014, &self.r9);

        mna.stamp_capacitor_gnd(N011, &self.c2);
        mna.stamp_capacitor(N011, N007, &self.c3);
        mna.stamp_capacitor_gnd(N014, &self.c9);

        mna.stamp_resistor(N009, N004, &self.r5);
        mna.stamp_resistor(N000, N001, &self.r6);

        mna.stamp_capacitor(N004, N005, &self.c4);
        mna.stamp_capacitor(N004, N003, &self.c5);
        mna.stamp_capacitor(N009, N001, &self.c6);
        mna.stamp_capacitor(N009, N000, &self.c7);
        mna.stamp_capacitor(N006, N013, &self.c8);

        mna.stamp_capacitor(N009, N010, &self.v1a.cag);
        mna.stamp_capacitor(N009, N011, &self.v1a.cak);
        mna.stamp_capacitor(N010, N011, &self.v1a.cgk);

        mna.stamp_capacitor(N012, N013, &self.v1b.cag);
        mna.stamp_capacitor(N012, N014, &self.v1b.cak);
        mna.stamp_capacitor(N013, N014, &self.v1b.cgk);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_voltage_source_b(1, VE);

        mna.stamp_capacitor_z_state_gnd(N011, &self.c2);    // self.c2;
        mna.stamp_capacitor_z_state(N011, N007, &self.c3);  // self.c3;
        mna.stamp_capacitor_z_state_gnd(N014, &self.c9);    // self.c9;

        mna.stamp_capacitor_z_state(N004, N005, &self.c4);  // self.c4;
        mna.stamp_capacitor_z_state(N004, N003, &self.c5);  // self.c5;
        mna.stamp_capacitor_z_state(N009, N001, &self.c6);  // self.c6;
        mna.stamp_capacitor_z_state(N009, N000, &self.c7);  // self.c7;
        mna.stamp_capacitor_z_state(N006, N013, &self.c8);  // self.c8;

        mna.stamp_capacitor_z_state(N009, N010, &self.v1a.cag);  // Triode::CAG;
        mna.stamp_capacitor_z_state(N009, N011, &self.v1a.cak);  // Triode::CAK;
        mna.stamp_capacitor_z_state(N010, N011, &self.v1a.cgk);  // Triode::CGK;

        mna.stamp_capacitor_z_state(N012, N013, &self.v1b.cag);  // Triode::CAG;
        mna.stamp_capacitor_z_state(N012, N014, &self.v1b.cak);  // Triode::CAK;
        mna.stamp_capacitor_z_state(N013, N014, &self.v1b.cgk);  // Triode::CGK;
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let v_p_1a = x[N009];
        let v_g_1a = x[N010];
        let v_k_1a = x[N011];

        let v_p_1b = x[N012];
        let v_g_1b = x[N013];
        let v_k_1b = x[N014];

        let SimdState {
            ig,
            ip,
            g_grid,
            g_plate,
            g_m,
        } = triode::calc_simd_2(
            self.v1a.model,
            self.v1b.model,
            [v_p_1a - v_k_1a, v_p_1b - v_k_1b],
            [v_g_1a - v_k_1a, v_g_1b - v_k_1b]
        );

        let i_p_1a = ip[0] - g_plate[0] * (v_p_1a - v_k_1a) - g_m[0] * (v_g_1a - v_k_1a);
        let i_g_1a = ig[0] - g_grid[0] * (v_g_1a - v_k_1a);
        let i_p_1b = ip[1] - g_plate[1] * (v_p_1b - v_k_1b) - g_m[1] * (v_g_1b - v_k_1b);
        let i_g_1b = ig[1] - g_grid[1] * (v_g_1b - v_k_1b);

        mna.stamp_current_source(N009, N011, i_p_1a);
        mna.stamp_current_source(N010, N011, i_g_1a);
        mna.stamp_current_source(N012, N014, i_p_1b);
        mna.stamp_current_source(N013, N014, i_g_1b);

        mna.stamp_conductance(N009, N011, g_plate[0]);
        mna.stamp_conductance(N010, N011, g_grid[0]);
        mna.stamp_transconductance(N009, N010, N011, g_m[0]);

        mna.stamp_conductance(N012, N014, g_plate[1]);
        mna.stamp_conductance(N013, N014, g_grid[1]);
        mna.stamp_transconductance(N012, N013, N014, g_m[1]);
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let v_p_1a = x[N009];
        let v_g_1a = x[N010];
        let v_k_1a = x[N011];

        let v_p_1b = x[N012];
        let v_g_1b = x[N013];
        let v_k_1b = x[N014];

        let state_1a = self.v1a.calc(v_p_1a - v_k_1a, v_g_1a - v_k_1a);
        let state_1b = self.v1b.calc(v_p_1b - v_k_1b, v_g_1b - v_k_1b);

        let i_p_1a = state_1a.ip - state_1a.g_plate * (v_p_1a - v_k_1a) - state_1a.g_m * (v_g_1a - v_k_1a);
        let i_g_1a = state_1a.ig - state_1a.g_grid * (v_g_1a - v_k_1a);
        let i_p_1b = state_1b.ip - state_1b.g_plate * (v_p_1b - v_k_1b) - state_1b.g_m * (v_g_1b - v_k_1b);
        let i_g_1b = state_1b.ig - state_1b.g_grid * (v_g_1b - v_k_1b);

        mna.stamp_current_source(N009, N011, i_p_1a);
        mna.stamp_current_source(N010, N011, i_g_1a);
        mna.stamp_current_source(N012, N014, i_p_1b);
        mna.stamp_current_source(N013, N014, i_g_1b);

        mna.stamp_conductance(N009, N011, state_1a.g_plate);
        mna.stamp_conductance(N010, N011, state_1a.g_grid);
        mna.stamp_transconductance(N009, N010, N011, state_1a.g_m);

        mna.stamp_conductance(N012, N014, state_1b.g_plate);
        mna.stamp_conductance(N013, N014, state_1b.g_grid);
        mna.stamp_transconductance(N012, N013, N014, state_1b.g_m);
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) -> f64 {
        self.swap_state_if_necessary(mna);
        mna.solve(self, v_in, N009);

        mna.update_capacitor_z_state_gnd(N011, &mut self.c2);
        mna.update_capacitor_z_state(N011, N007, &mut self.c3);
        mna.update_capacitor_z_state_gnd(N014, &mut self.c9);

        mna.update_capacitor_z_state(N004, N005, &mut self.c4);
        mna.update_capacitor_z_state(N004, N003, &mut self.c5);
        mna.update_capacitor_z_state(N009, N001, &mut self.c6);
        mna.update_capacitor_z_state(N009, N000, &mut self.c7);
        mna.update_capacitor_z_state(N006, N013, &mut self.c8);

        mna.update_capacitor_z_state(N009, N010, &mut self.v1a.cag);
        mna.update_capacitor_z_state(N009, N011, &mut self.v1a.cak);
        mna.update_capacitor_z_state(N010, N011, &mut self.v1a.cgk);

        mna.update_capacitor_z_state(N012, N013, &mut self.v1b.cag);
        mna.update_capacitor_z_state(N012, N014, &mut self.v1b.cak);
        mna.update_capacitor_z_state(N013, N014, &mut self.v1b.cgk);

        mna.x[N012]
    }
}

#[cfg(test)]
mod stage1 {
    use super::*;

    #[test]
    fn s1() {
        let mut c = Stage1::new();

        let inputs = [0.0, 0.5, 1.0];
        let mut outputs = [0.0, 0.0, 0.0];
        for i in 0..3 {
            outputs[i] = c.process(inputs[i]);
        }
        #[cfg(feature = "stats")] c.mna.print_stats("stage 1", 3.0);
        println!("{inputs:?} => {outputs:?}");
    }
}
