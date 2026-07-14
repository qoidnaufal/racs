use math::vecf;
use math::vector::*;
use math::matrix::Matrix;
use mna::circuit::*;
use mna::state::NonLinearState;
use mna::components::triode::*;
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

const N010: usize = 9;
const N009: usize = 10;
const N011: usize = 11;
const N013: usize = 12;
const N012: usize = 13;
const N014: usize = 14;

const SWITCHES: usize = 3;
const NODES: usize = 15 + SWITCHES;
const VS: usize = 2;
const ELEM: usize = NODES + VS;
const LEN: usize = ELEM * ELEM;

pub struct Stage1 {
    capacitors: Capacitors,
    pub config: Configs,

    pub channel: Channel,
    pub cached_x: [VecF<ELEM>; 3],
    pub cache_index: Option<usize>,

    pub v1a: TriodeModel,
    pub v1b: TriodeModel,
    triode_params: DZMultiParams<2>,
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

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    pub fn stamp_nl_neon(&self, state: &mut <Self as Mna>::State) {
        let TriodeSimdOutput {
            ig_eq,
            ip_eq,
            g_grid,
            g_gp: _,
            g_m,
            g_plate,
            det_inv: _,
        } = TriodeSimdOutput::dempwolf_zolzer_x2(
            &self.triode_params,
            [state.next_x[N009], state.next_x[N012]],
            [state.next_x[N010], state.next_x[N013]],
            [state.next_x[N011], state.next_x[N014]]
        );

        state.stamp_current_source(N009, N011, ig_eq[0]);
        state.stamp_current_source(N010, N011, ip_eq[0]);
        state.stamp_current_source(N012, N014, ig_eq[1]);
        state.stamp_current_source(N013, N014, ip_eq[1]);

        state.stamp_triode_conductance(N009, N010, N011, g_grid[0], g_plate[0], g_m[0]);
        state.stamp_triode_conductance(N012, N013, N014, g_grid[1], g_plate[1], g_m[1]);
    }

    #[inline(always)]
    pub fn stamp_nl(&self, state: &mut <Self as Mna>::State) {
        let v_g_1a = state.next_x[N009];
        let v_p_1a = state.next_x[N010];
        let v_k_1a = state.next_x[N011];

        let v_g_1b = state.next_x[N012];
        let v_p_1b = state.next_x[N013];
        let v_k_1b = state.next_x[N014];

        let state_1a = self.v1a.dempwolf_zolzer(v_g_1a - v_k_1a, v_p_1a - v_k_1a);
        let state_1b = self.v1b.dempwolf_zolzer(v_g_1b - v_k_1b, v_p_1b - v_k_1b);

        state.stamp_current_source(N009, N011, state_1a.ig_eq);
        state.stamp_current_source(N010, N011, state_1a.ip_eq);
        state.stamp_current_source(N012, N014, state_1b.ig_eq);
        state.stamp_current_source(N013, N014, state_1b.ip_eq);

        state.stamp_triode_conductance(N009, N010, N011, state_1a.g_grid, state_1a.g_plate, state_1a.g_m);
        state.stamp_triode_conductance(N012, N013, N014, state_1b.g_grid, state_1b.g_plate, state_1b.g_m);
    }
}

mna::build_capacitors!(
    Capacitors, NonLinearState, NODES, ELEM, LEN, {
        c2: 0.47e-6  => (N011,),
        c3: 15e-6    => (N011, N007),
        c9: 15e-6    => (N014,),

        c4: 0.047e-6 => (N004, N005),
        c5: 0.1e-6   => (N004, N003),
        c6: 250e-12  => (N010, N001),
        c7: 750e-12  => (N010, N000),
        c8: 120e-12  => (N006, N012),

        v1a_cag: CAG => (N010, N009),
        v1a_cak: CAK => (N010, N011),
        v1a_cgk: CGK => (N009, N011),

        v1b_cag: CAG => (N013, N012),
        v1b_cak: CAK => (N013, N014),
        v1b_cgk: CGK => (N012, N014),
    }
);

impl Mna for Stage1 {
    type State = NonLinearState<NODES, ELEM, LEN>;

    fn new(sample_rate: f64) -> Self {
        Self {
            capacitors: Capacitors::new(sample_rate),
            config: DEFAULT_CONFIG,
            cached_x: [vecf!(); 3],
            cache_index: None,
            channel: Channel::Lead,

            v1a: TriodeModel::Rsd1,
            v1b: TriodeModel::Rsd1,
            triode_params: DZMultiParams::new([TriodeModel::Rsd1, TriodeModel::Rsd1]),
        }
    }

    fn stamp_resistors(&self, state: &mut Self::State) {
        state.set_resistors(
            mna::build_resistor!(
                ELEM, NODES, {
                    r1: 1e6   => (N009,),
                    r2: 1.5e3 => (N011,),
                    r3: 15e3  => (N007,),
                    r4: 150e3 => (N008, N010),
                    r5: 100e3 => (N010, N004),
                    r6: 10e6  => (N000, N001),
                    r7: 100e3 => (N008, N013),
                    r9: 1.5e3 => (N014,),
                }
            )
        );
    }

    fn update_sample_rate(&mut self, new: f64, old: f64) {
        self.capacitors.update_sample_rate(new, old);
    }

    fn stamp_linear(&self, state: &mut Self::State) {
        state.stamp_voltage_source_a_gnd(N009, 0);
        state.stamp_voltage_source_a_gnd(N008, 1);
        self.capacitors.stamp(state);

        match self.channel {
            Channel::Rhythm1 => {
                state.stamp_switch_ideal(N002, N006, SWITCHES, 0, self.config.ch1.bright);
                state.stamp_switch_ideal(N000, N001, SWITCHES, 1, self.config.ch1.treble_shift);
                state.stamp_switch_ideal_gnd(N007, SWITCHES, 2, self.config.ch1.bass_shift);

                state.stamp_potentiometer_gnd(N002, N012, &self.config.ch1.gain);
                state.stamp_potentiometer(N001, N002, N003, &self.config.ch1.trebble);
                state.stamp_vari_resistor(N003, N005, &self.config.ch1.bass);
                state.stamp_vari_resistor_gnd(N005, &self.config.ch1.mid);
            },
            Channel::Rhythm2 => {
                state.stamp_switch_ideal(N002, N006, SWITCHES, 0, self.config.ch2.bright);
                state.stamp_switch_ideal(N000, N001, SWITCHES, 1, self.config.ch2.treble_shift);
                state.stamp_switch_ideal_gnd(N007, SWITCHES, 2, self.config.ch2.bass_shift);

                state.stamp_potentiometer_gnd(N002, N012, &self.config.ch2.gain);
                state.stamp_potentiometer(N001, N002, N003, &self.config.ch2.trebble);
                state.stamp_vari_resistor(N003, N005, &self.config.ch2.bass);
                state.stamp_vari_resistor_gnd(N005, &self.config.ch2.mid);
            },
            Channel::Lead => {
                state.stamp_switch_ideal(N002, N006, SWITCHES, 0, false);
                state.stamp_switch_ideal(N000, N001, SWITCHES, 1, self.config.ch3.treble_shift);
                state.stamp_switch_ideal_gnd(N007, SWITCHES, 2, self.config.ch3.bass_shift);

                state.stamp_potentiometer_gnd(N002, N012, &self.config.ch3.gain);
                state.stamp_potentiometer(N001, N002, N003, &self.config.ch3.trebble);
                state.stamp_vari_resistor(N003, N005, &self.config.ch3.bass);
                state.stamp_vari_resistor_gnd(N005, &self.config.ch3.mid);
            },
        }
    }

    fn stamp_reactive_state(&self, state: &mut Self::State) {
        self.capacitors.stamp_z_state(state);
    }

    fn set_input(&self, state: &mut Self::State, input: f64) {
        state.set_input(0, input);
        state.set_input(1, VE);
    }

    fn stamp_non_linear(&self, state: &mut Self::State) {
        #[cfg(target_feature = "neon")]
        self.stamp_nl_neon(state);

        #[cfg(not(target_feature = "neon"))]
        self.stamp_nl(state);
    }

    fn process(&mut self, state: &mut Self::State) -> f64 {
        self.swap_state_if_necessary(state);
        state.solve(self, N010);
        self.capacitors.update_z_state(state);

        state.x[N013]
    }
}
