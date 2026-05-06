use math::{vecf, vecb, create_vec};
use math::vector::*;
use mna::{circuit::*, state::*, tonestack};
use components::triode::*;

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

const CH_CAPS: usize = 5;
create_vec!(CapZState => [f64; 9]);
create_vec!(ChannelZState => [f64; 15]);
tonestack!(Stage1, V1AV1B, NODES, VS);

pub struct V1AV1B {
    pub r1: f64,
    pub r2: f64,
    pub r3: f64,
    pub r4: f64,
    pub r7: f64,
    pub r9: f64,

    pub c2: f64,
    pub c3: f64,
    pub c9: f64,

    pub config: ChannelConfig,

    pub r5: f64,
    pub r6: f64,
    pub c4: f64,
    pub c5: f64,
    pub c6: f64,
    pub c7: f64,
    pub c8: f64,

    pub cap_z_state: CapZState,
    pub ch_z_state: ChannelZState,
    pub channel: Channel,
    pub cached_x: VecF<CACHE>,
    pub cache_index: Option<usize>,

    pub v1a: TriodeModel,
    pub v1b: TriodeModel,
}

const R_GAIN: f64 = 1e6;
const R_BASS: f64 = 250e3;
const R_MIDDLE: f64 = 10e3;
const R_TREBBLE: f64 = 250e3;

pub struct ChannelConfig {
    /// indexes:
    /// 0: gain_top, 1: gain_bot,
    /// 2: treble_top, 3: treble_bot,
    /// 4: middle, 5: bass,
    pub pots: VecF<18>,
    /// indexes:
    /// 0: bright, 1: treble_shift, 2: bass_shift
    pub switches: VecBool<9>,
}

const DEFAULT_GAIN_TOP: f64 = R_GAIN * (1.0 - 0.75);
const DEFAULT_GAIN_BOT: f64 = R_GAIN * 0.75;
const DEFAULT_TREBLE_TOP: f64 = R_TREBBLE * (1.0 - 0.8);
const DEFAULT_TREBLE_BOT: f64 = R_TREBBLE * 0.8;
const DEFAULT_MIDDLE: f64 = R_MIDDLE * 0.33;
const DEFAULT_BASS: f64 = R_BASS * 0.25;

const DEFAULT_CONFIG: ChannelConfig = ChannelConfig {
    pots: vecf!([
        DEFAULT_GAIN_TOP, DEFAULT_GAIN_BOT, DEFAULT_TREBLE_TOP, DEFAULT_TREBLE_BOT, DEFAULT_MIDDLE, DEFAULT_BASS,
        DEFAULT_GAIN_TOP, DEFAULT_GAIN_BOT, DEFAULT_TREBLE_TOP, DEFAULT_TREBLE_BOT, DEFAULT_MIDDLE, DEFAULT_BASS,
        DEFAULT_GAIN_TOP, DEFAULT_GAIN_BOT, DEFAULT_TREBLE_TOP, DEFAULT_TREBLE_BOT, DEFAULT_MIDDLE, DEFAULT_BASS,
    ]),
    switches: vecb!([
        true, false, true,
        true, true, false,
        false, true, false,
    ]),
};

// ================================================================
// Channel1: Rhythm1
// ================================================================

impl V1AV1B {
    /// val between 0-1
    #[inline]
    pub fn set_gain1(&mut self, val: f64) -> bool {
        self.config.pots[0] = (R_GAIN * (1.0 - val)).max(1e-3);
        self.config.pots[1] = (R_GAIN * val).max(1e-3);
        self.channel.is_rhythm1_channel()
    }

    /// val between 0-1
    #[inline]
    pub fn set_treble1(&mut self, val: f64) -> bool {
        self.config.pots[2] = (R_TREBBLE * (1.0 - val)).max(1e-3);
        self.config.pots[3] = (R_TREBBLE * val).max(1e-3);
        self.channel.is_rhythm1_channel()
    }

    /// val between 0-1
    #[inline]
    pub fn set_middle1(&mut self, val: f64) -> bool {
        self.config.pots[4] = (R_MIDDLE * val).max(1e-3);
        self.channel.is_rhythm1_channel()
    }

    /// val between 0-1
    #[inline]
    pub fn set_bass1(&mut self, val: f64) -> bool {
        self.config.pots[5] = (R_BASS * val).max(1e-3);
        self.channel.is_rhythm1_channel()
    }

    #[inline]
    pub fn toggle_bright1(&mut self, active: bool) -> bool {
        // active = closed
        self.config.switches[0] = active;
        self.channel.is_rhythm1_channel()
    }

    #[inline]
    pub fn toggle_trebble_shift1(&mut self, active: bool) -> bool {
        // active = closed
        self.config.switches[1] = active;
        self.channel.is_rhythm1_channel()
    }

    #[inline]
    pub fn toggle_bass_shift1(&mut self, active: bool) -> bool {
        // active = closed
        self.config.switches[2] = active;
        self.channel.is_rhythm1_channel()
    }
}

// ================================================================
// Channel2: Rhythm2
// ================================================================

impl V1AV1B {
    /// val between 0-1
    #[inline]
    pub fn set_gain2(&mut self, val: f64) -> bool {
        self.config.pots[6] = (R_GAIN * (1.0 - val)).max(1e-3);
        self.config.pots[7] = (R_GAIN * val).max(1e-3);
        self.channel.is_rhythm2_channel()
    }

    /// val between 0-1
    #[inline]
    pub fn set_treble2(&mut self, val: f64) -> bool {
        self.config.pots[8] = (R_TREBBLE * (1.0 - val)).max(1e-3);
        self.config.pots[9] = (R_TREBBLE * val).max(1e-3);
        self.channel.is_rhythm2_channel()
    }

    /// val between 0-1
    #[inline]
    pub fn set_middle2(&mut self, val: f64) -> bool {
        self.config.pots[10] = (R_MIDDLE * val).max(1e-3);
        self.channel.is_rhythm2_channel()
    }

    /// val between 0-1
    #[inline]
    pub fn set_bass2(&mut self, val: f64) -> bool {
        self.config.pots[11] = (R_BASS * val).max(1e-3);
        self.channel.is_rhythm2_channel()
    }

    #[inline]
    pub fn toggle_bright2(&mut self, active: bool) -> bool {
        // active = closed
        self.config.switches[3] = active;
        self.channel.is_rhythm2_channel()
    }

    #[inline]
    pub fn toggle_trebble_shift2(&mut self, active: bool) -> bool {
        // active = closed
        self.config.switches[4] = active;
        self.channel.is_rhythm2_channel()
    }

    #[inline]
    pub fn toggle_bass_shift2(&mut self, active: bool) -> bool {
        // active = closed
        self.config.switches[5] = active;
        self.channel.is_rhythm2_channel()
    }
}

// ================================================================
// Channel3: Lead
// ================================================================

impl V1AV1B {
    /// val between 0-1
    #[inline]
    pub fn set_treble3(&mut self, val: f64) -> bool {
        self.config.pots[14] = (R_TREBBLE * (1.0 - val)).max(1e-3);
        self.config.pots[15] = (R_TREBBLE * val).max(1e-3);
        self.channel.is_lead_channel()
    }

    /// val between 0-1
    #[inline]
    pub fn set_bass3(&mut self, val: f64) -> bool {
        self.config.pots[16] = (R_BASS * val).max(1e-3);
        self.channel.is_lead_channel()
    }

    /// val between 0-1
    #[inline]
    pub fn set_middle3(&mut self, val: f64) -> bool {
        self.config.pots[17] = (R_MIDDLE * val).max(1e-3);
        self.channel.is_lead_channel()
    }

    #[inline]
    pub fn toggle_trebble_shift3(&mut self, active: bool) -> bool {
        // active = closed
        self.config.switches[7] = active;
        self.channel.is_lead_channel()
    }

    #[inline]
    pub fn toggle_bass_shift3(&mut self, active: bool) -> bool {
        // active = closed
        self.config.switches[8] = active;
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
        r1: 1e6,
        r2: 1.5e3,
        r3: 15e3,
        r4: 150e3,
        r7: 100e3,
        r9: 1.5e3,

        c2: 0.47e-6,
        c3: 15e-6,
        c9: 15e-6,

        config: DEFAULT_CONFIG,

        r5: 100e3,
        r6: 10e6,

        c4: 0.047e-6,
        c5: 0.1e-6,
        c6: 250e-12,
        c7: 750e-12,
        c8: 120e-12,

        cap_z_state: vecf!(),
        ch_z_state: vecf!(),

        cached_x: vecf!(),
        cache_index: None,
        channel: Channel::Lead,

        v1a: TriodeModel::Rsd1,
        v1b: TriodeModel::Rsd1,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        mna.stamp_voltage_source_a_gnd(N010, 0);
        mna.stamp_voltage_source_a_gnd(N008, 1);

        let offset = self.channel as usize * 3;

        mna.stamp_switch_ideal(N002, N006, SWITCHES, 0, self.config.switches[offset + 0]);
        mna.stamp_switch_ideal(N000, N001, SWITCHES, 1, self.config.switches[offset + 1]);
        mna.stamp_switch_ideal_gnd(N007, SWITCHES, 2, self.config.switches[offset + 2]);

        mna.stamp_resistor_gnd(N010, self.r1);
        mna.stamp_resistor_gnd(N011, self.r2);
        mna.stamp_resistor_gnd(N007, self.r3);
        mna.stamp_resistor(N008, N009, self.r4);
        mna.stamp_resistor(N008, N012, self.r7);
        mna.stamp_resistor_gnd(N014, self.r9);

        mna.stamp_capacitor_gnd(N011, self.c2);
        mna.stamp_capacitor(N011, N007, self.c3);
        mna.stamp_capacitor_gnd(N014, self.c9);

        let offset = self.channel as usize * 6;

        mna.stamp_resistor(N002, N013, self.config.pots[offset + 0]);
        mna.stamp_resistor_gnd(N013, self.config.pots[offset + 1]);
        mna.stamp_resistor(N001, N002, self.config.pots[offset + 2]);
        mna.stamp_resistor(N002, N003, self.config.pots[offset + 3]);
        mna.stamp_resistor_gnd(N005, self.config.pots[offset + 4]);
        mna.stamp_resistor(N003, N005, self.config.pots[offset + 5]);

        mna.stamp_resistor(N009, N004, self.r5);
        mna.stamp_resistor(N000, N001, self.r6);

        mna.stamp_capacitor(N004, N005, self.c4);
        mna.stamp_capacitor(N004, N003, self.c5);
        mna.stamp_capacitor(N009, N001, self.c6);
        mna.stamp_capacitor(N009, N000, self.c7);
        mna.stamp_capacitor(N006, N013, self.c8);

        mna.stamp_capacitor(N009, N010, CAG);
        mna.stamp_capacitor(N009, N011, CAK);
        mna.stamp_capacitor(N010, N011, CGK);

        mna.stamp_capacitor(N012, N013, CAG);
        mna.stamp_capacitor(N012, N014, CAK);
        mna.stamp_capacitor(N013, N014, CGK);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_voltage_source_b(1, VE);

        mna.stamp_capacitor_z_state_gnd(N011, self.cap_z_state[0]);    // self.c2;
        mna.stamp_capacitor_z_state(N011, N007, self.cap_z_state[1]);  // self.c3;
        mna.stamp_capacitor_z_state_gnd(N014, self.cap_z_state[2]);    // self.c9;

        mna.stamp_capacitor_z_state(N009, N010, self.cap_z_state[3]);  // Triode::CAG;
        mna.stamp_capacitor_z_state(N009, N011, self.cap_z_state[4]);  // Triode::CAK;
        mna.stamp_capacitor_z_state(N010, N011, self.cap_z_state[5]);  // Triode::CGK;

        mna.stamp_capacitor_z_state(N012, N013, self.cap_z_state[6]);  // Triode::CAG;
        mna.stamp_capacitor_z_state(N012, N014, self.cap_z_state[7]);  // Triode::CAK;
        mna.stamp_capacitor_z_state(N013, N014, self.cap_z_state[8]);  // Triode::CGK;

        let offset = self.channel as usize * CH_CAPS;

        mna.stamp_capacitor_z_state(N004, N005, self.ch_z_state[offset + 0]);  // self.c4;
        mna.stamp_capacitor_z_state(N004, N003, self.ch_z_state[offset + 1]);  // self.c5;
        mna.stamp_capacitor_z_state(N009, N001, self.ch_z_state[offset + 2]);  // self.c6;
        mna.stamp_capacitor_z_state(N009, N000, self.ch_z_state[offset + 3]);  // self.c7;
        mna.stamp_capacitor_z_state(N006, N013, self.ch_z_state[offset + 4]);  // self.c8;
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear_b(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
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
        } = Triode::calc_simd_2(
            self.v1a,
            self.v1b,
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
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear_ab(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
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
        } = Triode::calc_simd_2(
            self.v1a,
            self.v1b,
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
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear_with_lu(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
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
        } = Triode::calc_simd_2(
            self.v1a,
            self.v1b,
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

        mna.stamp_conductance_with_lu(N009, N011, g_plate[0]);
        mna.stamp_conductance_with_lu(N010, N011, g_grid[0]);
        mna.stamp_transconductance_with_lu(N009, N010, N011, g_m[0]);

        mna.stamp_conductance_with_lu(N012, N014, g_plate[1]);
        mna.stamp_conductance_with_lu(N013, N014, g_grid[1]);
        mna.stamp_transconductance_with_lu(N012, N013, N014, g_m[1]);
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear_b(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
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
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear_ab(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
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
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear_with_lu(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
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

        mna.stamp_conductance_with_lu(N009, N011, state_1a.g_plate);
        mna.stamp_conductance_with_lu(N010, N011, state_1a.g_grid);
        mna.stamp_transconductance_with_lu(N009, N010, N011, state_1a.g_m);

        mna.stamp_conductance_with_lu(N012, N014, state_1b.g_plate);
        mna.stamp_conductance_with_lu(N013, N014, state_1b.g_grid);
        mna.stamp_transconductance_with_lu(N012, N013, N014, state_1b.g_m);
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) -> f64 {
        self.swap_state_if_necessary(mna);
        mna.solve(self, v_in, N009);

        mna.update_capacitor_z_state_gnd(mna.x[N011], self.c2, &mut self.cap_z_state[0]);
        mna.update_capacitor_z_state(mna.x[N011], mna.x[N007], self.c3, &mut self.cap_z_state[1]);
        mna.update_capacitor_z_state_gnd(mna.x[N014], self.c9, &mut self.cap_z_state[2]);

        mna.update_capacitor_z_state(mna.x[N009], mna.x[N010], CAG, &mut self.cap_z_state[3]);
        mna.update_capacitor_z_state(mna.x[N009], mna.x[N011], CAK, &mut self.cap_z_state[4]);
        mna.update_capacitor_z_state(mna.x[N010], mna.x[N011], CGK, &mut self.cap_z_state[5]);

        mna.update_capacitor_z_state(mna.x[N012], mna.x[N013], CAG, &mut self.cap_z_state[6]);
        mna.update_capacitor_z_state(mna.x[N012], mna.x[N014], CAK, &mut self.cap_z_state[7]);
        mna.update_capacitor_z_state(mna.x[N013], mna.x[N014], CGK, &mut self.cap_z_state[8]);

        let offset = self.channel as usize * CH_CAPS;

        mna.update_capacitor_z_state(mna.x[N004], mna.x[N005], self.c4, &mut self.ch_z_state[offset + 0]);
        mna.update_capacitor_z_state(mna.x[N004], mna.x[N003], self.c5, &mut self.ch_z_state[offset + 1]);
        mna.update_capacitor_z_state(mna.x[N009], mna.x[N001], self.c6, &mut self.ch_z_state[offset + 2]);
        mna.update_capacitor_z_state(mna.x[N009], mna.x[N000], self.c7, &mut self.ch_z_state[offset + 3]);
        mna.update_capacitor_z_state(mna.x[N006], mna.x[N013], self.c8, &mut self.ch_z_state[offset + 4]);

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
