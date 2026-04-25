use math::{vecf, create_vec, vector::VecF};
use mna::{circuit::*, state::*, tonestack};
use components::triode::*;

use crate::VE;

const N003: usize = 0;
const N004: usize = 1;
const N005: usize = 2;
const N006: usize = 3;
const N007: usize = 4;
const N008: usize = 5;
const N009: usize = 6;
const N010: usize = 7;
const N011: usize = 8;
const N012: usize = 9;

const N000: usize = 10;
const N001: usize = 11;
const N002: usize = 12;
const N013: usize = 13;
const N014: usize = 14;
const N015: usize = 15;

const NODES: usize = 16;
const VS: usize = 2;
const ELEM: usize = NODES + VS;
const LEN: usize = ELEM * ELEM;

create_vec!(CapZState => [f64; 14]);
tonestack!(Stage1, V1AV1B, NODES, VS);

pub struct V1AV1B {
    pub r1: f64,
    pub r2: f64,
    pub r3: f64,
    pub r4: f64,
    pub r5: f64,
    pub r6: f64,
    pub r7: f64,
    pub r8: f64,
    pub r9: f64,

    pub rtop_vol1: f64,
    pub rbot_vol1: f64,
    pub rtop_treble: f64,
    pub rbot_treble: f64,
    pub r_bass: f64,
    pub r_mid: f64,

    pub c2: f64,
    pub c3: f64,
    pub c4: f64,
    pub c5: f64,
    pub c6: f64,
    pub c7: f64,
    pub c9: f64,
    pub c_bright: f64,

    pub bass_shift: bool,
    pub treble_shift: bool,
    pub bright: bool,

    pub cap_z_state: CapZState,
    pub v1a: TriodeModel,
    pub v1b: TriodeModel,

    pub lead: bool,
    pub channel_config: ChannelConfig,
}

pub struct ChannelConfig {
    pub rtop_volume: VecF<2>,
    pub rbot_volume: VecF<2>,
    pub rtop_treble: VecF<2>,
    pub rbot_treble: VecF<2>,
    pub r_bass: VecF<2>,
    pub r_mid: VecF<2>,
    pub bass_shift: [bool; 2],
    pub treble_shift: [bool; 2],
    pub bright: [bool; 2],
}

const DEFAULT_CONFIG: ChannelConfig = ChannelConfig {
    rtop_volume: vecf!([R_VOL1 * (1.0 - (0.7 * 0.7)); 2]),
    rbot_volume: vecf!([R_VOL1 * (0.7 * 0.7); 2]),
    rtop_treble: vecf!([R_TREBBLE * (1.0 - (0.8 * 0.8)); 2]),
    rbot_treble: vecf!([R_TREBBLE * (1.0 - 0.8); 2]),
    r_bass: vecf!([R_BASS * (0.25 * 0.25); 2]),
    r_mid: vecf!([R_MIDDLE * (0.33 * 0.33); 2]),
    bass_shift: [false; 2],
    treble_shift: [true; 2],
    bright: [false; 2],
};

const R_VOL1: f64 = 1e6;
const R_BASS: f64 = 250e3;
const R_MIDDLE: f64 = 10e3;
const R_TREBBLE: f64 = 250e3;

impl V1AV1B {
    pub fn lead_channel(&mut self, active: bool) {
        if active != self.lead {
            self.lead = active;
        }
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_volume1(&mut self, val: f64) {
        let val = val * val;
        self.rtop_vol1 = (R_VOL1 * (1.0 - val)).max(1e-3);
        self.rbot_vol1 = (R_VOL1 * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_treble(&mut self, val: f64) {
        let val = val * val;
        self.rtop_treble = (R_TREBBLE * (1.0 - val)).max(1e-3);
        self.rbot_treble = (R_TREBBLE * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_bass(&mut self, val: f64) {
        let val = val * val;
        self.r_bass = (R_BASS * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_middle(&mut self, val: f64) {
        let val = val * val;
        self.r_mid = (R_MIDDLE * val).max(1e-3);
    }

    #[inline(always)]
    pub fn bass_shift(&mut self, active: bool) {
        // active = closed
        self.bass_shift = active
    }

    #[inline(always)]
    pub fn trebble_shift(&mut self, active: bool) {
        // active = closed
        self.treble_shift = active
    }

    #[inline(always)]
    pub fn rhythm_bright(&mut self, active: bool) {
        // active = closed
        self.bright = active
    }
}

impl Circuit<NODES, ELEM, LEN> for V1AV1B {
    const INIT: Self = Self {
        r1: 1e6,
        r2: 1.5e3,
        r3: 15e3,
        r4: 150e3,
        r5: 100e3,
        r6: 10e6,
        r7: 100e3,
        r8: 100e3,
        r9: 1.5e3,

        rtop_vol1: R_VOL1 * (1.0 - (0.75 * 0.75)),
        rbot_vol1: R_VOL1 * (0.75 * 0.75),
        rtop_treble: R_TREBBLE * (1.0 - (0.8 * 0.8)),
        rbot_treble: R_TREBBLE * (0.8 * 0.8),
        r_bass: R_BASS * (0.25 * 0.25),
        r_mid: R_MIDDLE * (0.33 * 0.33),

        c2: 0.47e-6,
        c3: 22e-6,
        c4: 0.047e-6,
        c5: 0.1e-6,
        c6: 250e-12,
        c7: 750e-12,
        c9: 22e-6,
        c_bright: 180e-12,

        bass_shift: false,
        treble_shift: true,
        bright: false,

        cap_z_state: vecf!(),
        v1a: TriodeModel::Rsd1,
        v1b: TriodeModel::Rsd1,

        lead: true,
        channel_config: DEFAULT_CONFIG
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        mna.stamp_voltage_source_a(N000, GND, 0);
        mna.stamp_voltage_source_a(N010, GND, 1);

        mna.stamp_switch(N003, GND, self.bass_shift);
        mna.stamp_switch(N005, N006, self.treble_shift);
        mna.stamp_switch(N012, N013, self.bright);

        mna.stamp_resistor(N000, GND, self.r1);
        mna.stamp_resistor(N002, GND, self.r2);
        mna.stamp_resistor(N003, GND, self.r3);
        mna.stamp_resistor(N010, N001, self.r4);
        mna.stamp_resistor(N001, N004, self.r5);
        mna.stamp_resistor(N005, N006, self.r6);
        mna.stamp_resistor(N007, N011, self.r7);
        mna.stamp_resistor(N010, N014, self.r8);
        mna.stamp_resistor(N015, GND, self.r9);

        mna.stamp_resistor(N006, N007, self.rtop_treble);
        mna.stamp_resistor(N007, N008, self.rbot_treble);
        mna.stamp_resistor(N008, N009, self.r_bass);
        mna.stamp_resistor(N009, GND, self.r_mid);
        mna.stamp_resistor(N011, N013, self.rtop_vol1);
        mna.stamp_resistor(N013, GND, self.rbot_vol1);

        mna.stamp_capacitor(N002, GND, self.c2);
        mna.stamp_capacitor(N002, N003, self.c3);
        mna.stamp_capacitor(N004, N009, self.c4);
        mna.stamp_capacitor(N004, N008, self.c5);
        mna.stamp_capacitor(N001, N006, self.c6);
        mna.stamp_capacitor(N001, N005, self.c7);
        mna.stamp_capacitor(N012, N013, self.c_bright);
        mna.stamp_capacitor(N015, GND, self.c9);

        mna.stamp_capacitor(N000, N002, CGK);
        mna.stamp_capacitor(N001, N000, CAG);
        mna.stamp_capacitor(N001, N002, CAK);

        mna.stamp_capacitor(N013, N015, CGK);
        mna.stamp_capacitor(N014, N013, CAG);
        mna.stamp_capacitor(N014, N015, CAK);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_voltage_source_b(1, VE);

        mna.stamp_capacitor_z_state(N002, GND,  self.cap_z_state[0]);  // self.c2;
        mna.stamp_capacitor_z_state(N002, N003, self.cap_z_state[1]);  // self.c3;
        mna.stamp_capacitor_z_state(N004, N009, self.cap_z_state[2]);  // self.c4;
        mna.stamp_capacitor_z_state(N004, N008, self.cap_z_state[3]);  // self.c5;
        mna.stamp_capacitor_z_state(N001, N006, self.cap_z_state[4]);  // self.c6;
        mna.stamp_capacitor_z_state(N001, N005, self.cap_z_state[5]);  // self.c7;
        mna.stamp_capacitor_z_state(N012, N013, self.cap_z_state[6]);  // self.c_bright;
        mna.stamp_capacitor_z_state(N015, GND,  self.cap_z_state[7]);  // self.c9;

        mna.stamp_capacitor_z_state(N000, N002, self.cap_z_state[8]);  // Triode::CGK;
        mna.stamp_capacitor_z_state(N001, N000, self.cap_z_state[9]);  // Triode::CAG;
        mna.stamp_capacitor_z_state(N001, N002, self.cap_z_state[10]); // Triode::CAK;

        mna.stamp_capacitor_z_state(N013, N015, self.cap_z_state[11]); // Triode::CGK;
        mna.stamp_capacitor_z_state(N014, N013, self.cap_z_state[12]); // Triode::CAG;
        mna.stamp_capacitor_z_state(N014, N015, self.cap_z_state[13]); // Triode::CAK;
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>, mode: StampMode) {
        let v_p_1a = x[N001];
        let v_g_1a = x[N000];
        let v_k_1a = x[N002];

        let v_p_1b = x[N014];
        let v_g_1b = x[N013];
        let v_k_1b = x[N015];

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

        mna.stamp_current_source(N001, N002, i_p_1a);
        mna.stamp_current_source(N000, N002, i_g_1a);
        mna.stamp_current_source(N014, N015, i_p_1b);
        mna.stamp_current_source(N013, N015, i_g_1b);

        match mode {
            StampMode::AB(update_lu) => {
                mna.stamp_conductance(N001, N002, g_plate[0], update_lu);
                mna.stamp_conductance(N000, N002, g_grid[0], update_lu);
                mna.stamp_transconductance(N001, N000, N002, g_m[0], update_lu);

                mna.stamp_conductance(N014, N015, g_plate[1], update_lu);
                mna.stamp_conductance(N013, N015, g_grid[1], update_lu);
                mna.stamp_transconductance(N014, N013, N015, g_m[1], update_lu);
            },
            _ => {}
        }
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>, mode: StampMode) {
        let v_p_1a = x[N001];
        let v_g_1a = x[N000];
        let v_k_1a = x[N002];

        let v_p_1b = x[N014];
        let v_g_1b = x[N013];
        let v_k_1b = x[N015];

        let state_1a = self.v1a.calc(v_p_1a - v_k_1a, v_g_1a - v_k_1a);
        let state_1b = self.v1b.calc(v_p_1b - v_k_1b, v_g_1b - v_k_1b);

        let i_p_1a = state_1a.ip - state_1a.g_plate * (v_p_1a - v_k_1a) - state_1a.g_m * (v_g_1a - v_k_1a);
        let i_g_1a = state_1a.ig - state_1a.g_grid * (v_g_1a - v_k_1a);
        let i_p_1b = state_1b.ip - state_1b.g_plate * (v_p_1b - v_k_1b) - state_1b.g_m * (v_g_1b - v_k_1b);
        let i_g_1b = state_1b.ig - state_1b.g_grid * (v_g_1b - v_k_1b);

        mna.stamp_current_source(N001, N002, i_p_1a);
        mna.stamp_current_source(N000, N002, i_g_1a);
        mna.stamp_current_source(N014, N015, i_p_1b);
        mna.stamp_current_source(N013, N015, i_g_1b);

        match mode {
            StampMode::AB(update_lu) => {
                mna.stamp_conductance(N001, N002, state_1a.g_plate, update_lu);
                mna.stamp_conductance(N000, N002, state_1a.g_grid, update_lu);
                mna.stamp_transconductance(N001, N000, N002, state_1a.g_m, update_lu);

                mna.stamp_conductance(N014, N015, state_1b.g_plate, update_lu);
                mna.stamp_conductance(N013, N015, state_1b.g_grid, update_lu);
                mna.stamp_transconductance(N014, N013, N015, state_1b.g_m, update_lu);
            },
            _ => {}
        }
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) -> f64 {
        mna.solve(self, v_in, N012);

        mna.update_capacitor_z_state(mna.x[N002], 0.0, self.c2, &mut self.cap_z_state[0]);
        mna.update_capacitor_z_state(mna.x[N002], mna.x[N003], self.c3, &mut self.cap_z_state[1]);
        mna.update_capacitor_z_state(mna.x[N004], mna.x[N009], self.c4, &mut self.cap_z_state[2]);
        mna.update_capacitor_z_state(mna.x[N004], mna.x[N008], self.c5, &mut self.cap_z_state[3]);
        mna.update_capacitor_z_state(mna.x[N001], mna.x[N006], self.c6, &mut self.cap_z_state[4]);
        mna.update_capacitor_z_state(mna.x[N001], mna.x[N005], self.c7, &mut self.cap_z_state[5]);
        mna.update_capacitor_z_state(mna.x[N012], mna.x[N013], self.c_bright, &mut self.cap_z_state[6]);
        mna.update_capacitor_z_state(mna.x[N015], 0.0, self.c9, &mut self.cap_z_state[7]);

        mna.update_capacitor_z_state(mna.x[N000], mna.x[N002], CGK, &mut self.cap_z_state[8]);
        mna.update_capacitor_z_state(mna.x[N001], mna.x[N000], CAG, &mut self.cap_z_state[9]);
        mna.update_capacitor_z_state(mna.x[N001], mna.x[N002], CAK, &mut self.cap_z_state[10]);

        mna.update_capacitor_z_state(mna.x[N013], mna.x[N015], CGK, &mut self.cap_z_state[11]);
        mna.update_capacitor_z_state(mna.x[N014], mna.x[N013], CAG, &mut self.cap_z_state[12]);
        mna.update_capacitor_z_state(mna.x[N014], mna.x[N015], CAK, &mut self.cap_z_state[13]);

        mna.x[N014]
    }
}
