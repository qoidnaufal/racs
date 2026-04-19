use math::{vecf, create_vec, vector::VecF};
use mna::{block::*, state::*, tonestack};
use components::triode::*;

use crate::VE;
use crate::Sample;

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
const N111: usize = 11;
const N011: usize = 12;
const N012: usize = 13;
const N013: usize = 14;
const N014: usize = 15;
const N015: usize = 16;
const N026: usize = 17;

const NS: usize = 18;
const VS: usize = 2;
// const S: usize = 3;
const M: usize = NS + VS;
const LEN: usize = M * M;

create_vec!(CapZState => [Sample; 17]);
tonestack!(Stage1, V1AV1B, NS, VS);

pub struct V1AV1B {
    pub r1: Sample,
    pub r2: Sample,
    pub r3: Sample,
    pub r4: Sample,
    pub r5: Sample,
    pub r5a: Sample,
    pub r6: Sample,
    pub r7: Sample,
    pub r8: Sample,

    pub rtop_vol1: Sample,
    pub rbot_vol1: Sample,
    pub rtop_treble: Sample,
    pub rbot_treble: Sample,
    pub r_bass: Sample,
    pub r_mid: Sample,

    pub r_bright: Sample,

    pub c1: Sample,
    pub c2: Sample,
    pub c3: Sample,
    pub c4: Sample,
    pub c5: Sample,
    pub c6: Sample,
    pub c13: Sample,
    pub c13b: Sample,

    pub cap_z_state: CapZState,
    pub v1a: TriodeModel,
    pub v1b: TriodeModel,

    // --- rhythm path ---

    pub r9: Sample,
    pub r10: Sample,
    pub r11: Sample,

    pub c7: Sample,
    pub c10: Sample,
    pub c11: Sample,
}

const R_VOL1: Sample = 1e6;
const R_BASS: Sample = 250e3;
const R_MIDDLE: Sample = 10e3;
const R_TREBBLE: Sample = 250e3;

impl V1AV1B {
    /// val between 0-1
    #[inline(always)]
    pub fn set_volume1(&mut self, val: Sample) {
        // let val = val * val;
        self.rtop_vol1 = (R_VOL1 * (1.0 - val)).max(1e-3);
        self.rbot_vol1 = (R_VOL1 * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_treble(&mut self, val: Sample) {
        // let val = val * val;
        self.rtop_treble = (R_TREBBLE * (1.0 - val)).max(1e-3);
        self.rbot_treble = (R_TREBBLE * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_bass(&mut self, val: Sample) {
        // let val = val * val;
        self.r_bass = (R_BASS * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_middle(&mut self, val: Sample) {
        // let val = val * val;
        self.r_mid = (R_MIDDLE * val).max(1e-3);
    }

    #[inline(always)]
    pub fn bass_shift(&mut self, active: bool) {
        if active {
            self.r3 = 15e3;
        } else {
            self.r3 = 1e-3;
        }
    }

    #[inline(always)]
    pub fn trebble_shift(&mut self, active: bool) {
        if active {
            self.r6 = 1e-3;
        } else {
            self.r6 = 10e6;
        }
    }

    #[inline(always)]
    pub fn rhythm_bright(&mut self, active: bool) {
        if active {
            self.r_bright = 1.0
        } else {
            self.r_bright = 100e6
        }
    }
}

impl Circuit<NS, VS, M, LEN> for V1AV1B {
    const INIT: Self = Self {
        r1: 1e6,
        r2: 1.5e3,
        r3: 1e-3, // bass shift inactive
        r4: 150e3,
        r5: 100e3,
        r5a: 100e3,
        r6: 1e-3, // treble shift active
        r7: 1.5e3,
        r8: 100e3,

        // rtop_vol1: R_VOL1 * (1.0 - (0.75 * 0.75)),
        // rbot_vol1: R_VOL1 * (0.75 * 0.75),
        // rtop_treble: R_TREBBLE * (1.0 - (0.8 * 0.8)),
        // rbot_treble: R_TREBBLE * (0.8 * 0.8),
        // r_bass: R_BASS * (0.25 * 0.25),
        // r_mid: R_MIDDLE * (0.33 * 0.33),

        rtop_vol1: R_VOL1 * (1.0 - 0.75),
        rbot_vol1: R_VOL1 * 0.75,
        rtop_treble: R_TREBBLE * (1.0 - 0.8),
        rbot_treble: R_TREBBLE * 0.8,
        r_bass: R_BASS * 0.25,
        r_mid: R_MIDDLE * 0.33,

        r_bright: 100e6, // rhythm bright inactive

        c1: 0.47e-6,
        c2: 22e-6,
        c3: 0.047e-6,
        c4: 0.1e-6,
        c5: 250e-12,
        c6: 750e-12,
        c13b: 180e-12,
        c13: 22e-6,

        cap_z_state: vecf!(),
        v1a: TriodeModel::Rsd1,
        v1b: TriodeModel::Rsd1,

        // --- rhythm path ---

        r9: 100e3,
        r10: 3.3e6,
        r11: 680e3,

        c7: 0.1e-6,
        c10: 20e-12,
        c11: 47e-12,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
        mna.stamp_voltage_source_a(N000, GND, 0);
        mna.stamp_voltage_source_a(N014, GND, 1);

        mna.stamp_resistor_linear(N000, GND, self.r1);
        mna.stamp_resistor_linear(N001, GND, self.r2);
        mna.stamp_resistor_linear(N003, GND, self.r3);
        mna.stamp_resistor_linear(N014, N002, self.r4);
        mna.stamp_resistor_linear(N002, N004, self.r5);
        mna.stamp_resistor_linear(N007, N010, self.r5a);
        mna.stamp_resistor_linear(N005, N006, self.r6);
        mna.stamp_resistor_linear(N012, GND, self.r7);
        mna.stamp_resistor_linear(N014, N013, self.r8);

        mna.stamp_resistor_linear(N006, N007, self.rtop_treble);
        mna.stamp_resistor_linear(N007, N008, self.rbot_treble);
        mna.stamp_resistor_linear(N008, N009, self.r_bass);
        mna.stamp_resistor_linear(N009, GND, self.r_mid);
        mna.stamp_resistor_linear(N010, N011, self.rtop_vol1);
        mna.stamp_resistor_linear(N011, GND, self.rbot_vol1);

        mna.stamp_resistor_linear(N010, N111, self.r_bright);

        mna.stamp_capacitor_a(N001, GND, self.c1);
        mna.stamp_capacitor_a(N001, N003, self.c2);
        mna.stamp_capacitor_a(N004, N009, self.c3);
        mna.stamp_capacitor_a(N004, N008, self.c4);
        mna.stamp_capacitor_a(N002, N006, self.c5);
        mna.stamp_capacitor_a(N002, N006, self.c6);
        mna.stamp_capacitor_a(N111, N011, self.c13b);
        mna.stamp_capacitor_a(N012, GND, self.c13);

        mna.stamp_capacitor_a(N000, N001, CGK);
        mna.stamp_capacitor_a(N002, N000, CAG);
        mna.stamp_capacitor_a(N002, N001, CAK);

        mna.stamp_capacitor_a(N011, N012, CGK);
        mna.stamp_capacitor_a(N013, N011, CAG);
        mna.stamp_capacitor_a(N013, N012, CAK);

        // --- rhythm path ---

        mna.stamp_resistor_linear(N015, GND, self.r9);
        mna.stamp_resistor_linear(N015, N026, self.r10);
        mna.stamp_resistor_linear(N026, GND, self.r11);

        mna.stamp_capacitor_a(N013, N015, self.c7);
        mna.stamp_capacitor_a(N015, N026, self.c10);
        mna.stamp_capacitor_a(N026, GND, self.c11);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: Sample) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_voltage_source_b(1, VE);

        mna.stamp_capacitor_b(N001, GND, self.cap_z_state[0]);   // self.c1;
        mna.stamp_capacitor_b(N001, GND, self.cap_z_state[1]);   // self.c2;
        mna.stamp_capacitor_b(N004, N009, self.cap_z_state[2]);  // self.c3;
        mna.stamp_capacitor_b(N004, N008, self.cap_z_state[3]);  // self.c4;
        mna.stamp_capacitor_b(N002, N006, self.cap_z_state[4]);  // self.c5;
        mna.stamp_capacitor_b(N002, N006, self.cap_z_state[5]);  // self.c6;
        mna.stamp_capacitor_b(N111, N011, self.cap_z_state[6]);  // self.c13b;
        mna.stamp_capacitor_b(N012, GND, self.cap_z_state[7]);   // self.c13;

        mna.stamp_capacitor_b(N000, N001, self.cap_z_state[8]);  // Triode::CGK;
        mna.stamp_capacitor_b(N002, N000, self.cap_z_state[9]);  // Triode::CAG;
        mna.stamp_capacitor_b(N002, N001, self.cap_z_state[10]); // Triode::CAK;

        mna.stamp_capacitor_b(N011, N012, self.cap_z_state[11]); // Triode::CGK;
        mna.stamp_capacitor_b(N013, N011, self.cap_z_state[12]); // Triode::CAG;
        mna.stamp_capacitor_b(N013, N012, self.cap_z_state[13]); // Triode::CAK;

        // --- rhythm path ---

        mna.stamp_capacitor_b(N013, N015, self.cap_z_state[14]); // self.c7
        mna.stamp_capacitor_b(N015, N026, self.cap_z_state[15]); // self.c10
        mna.stamp_capacitor_b(N026, GND, self.cap_z_state[16]);  // self.c11
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
        let v_p_1a = x[N002];
        let v_g_1a = x[N000];
        let v_k_1a = x[N001];

        let v_p_1b = x[N013];
        let v_g_1b = x[N011];
        let v_k_1b = x[N012];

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

        mna.stamp_current_source(N002, N001, i_p_1a);
        mna.stamp_current_source(N000, N001, i_g_1a);
        mna.stamp_current_source(N013, N012, i_p_1b);
        mna.stamp_current_source(N011, N012, i_g_1b);

        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(N002, N001, g_plate[0]);
            mna.stamp_conductance(N000, N001, g_grid[0]);
            mna.stamp_transconductance(N002, N000, N001, g_m[0]);

            mna.stamp_conductance(N013, N012, g_plate[1]);
            mna.stamp_conductance(N011, N012, g_grid[1]);
            mna.stamp_transconductance(N013, N011, N012, g_m[1]);
        }
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
        let v_p_1a = x[N002];
        let v_g_1a = x[N000];
        let v_k_1a = x[N001];

        let v_p_1b = x[N013];
        let v_g_1b = x[N011];
        let v_k_1b = x[N012];

        let state_1a = self.v1a.calc(v_p_1a - v_k_1a, v_g_1a - v_k_1a);
        let state_1b = self.v1b.calc(v_p_1b - v_k_1b, v_g_1b - v_k_1b);

        let i_p_1a = state_1a.ip - state_1a.g_plate * (v_p_1a - v_k_1a) - state_1a.g_m * (v_g_1a - v_k_1a);
        let i_g_1a = state_1a.ig - state_1a.g_grid * (v_g_1a - v_k_1a);
        let i_p_1b = state_1b.ip - state_1b.g_plate * (v_p_1b - v_k_1b) - state_1b.g_m * (v_g_1b - v_k_1b);
        let i_g_1b = state_1b.ig - state_1b.g_grid * (v_g_1b - v_k_1b);

        mna.stamp_current_source(N002, N001, i_p_1a);
        mna.stamp_current_source(N000, N001, i_g_1a);
        mna.stamp_current_source(N013, N012, i_p_1b);
        mna.stamp_current_source(N011, N012, i_g_1b);

        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(N002, N001, state_1a.g_plate);
            mna.stamp_conductance(N000, N001, state_1a.g_grid);
            mna.stamp_transconductance(N002, N000, N001, state_1a.g_m);

            mna.stamp_conductance(N013, N012, state_1b.g_plate);
            mna.stamp_conductance(N011, N012, state_1b.g_grid);
            mna.stamp_transconductance(N013, N011, N012, state_1b.g_m);
        }
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: Sample) -> Sample {
        mna.solve(self, v_in);

        mna.update_capacitor_state(mna.x[N001], 0.0, self.c1, &mut self.cap_z_state[0]);
        mna.update_capacitor_state(mna.x[N001], mna.x[N003], self.c2, &mut self.cap_z_state[1]);
        mna.update_capacitor_state(mna.x[N004], mna.x[N009], self.c3, &mut self.cap_z_state[2]);
        mna.update_capacitor_state(mna.x[N004], mna.x[N008], self.c4, &mut self.cap_z_state[3]);
        mna.update_capacitor_state(mna.x[N002], mna.x[N006], self.c5, &mut self.cap_z_state[4]);
        mna.update_capacitor_state(mna.x[N002], mna.x[N006], self.c6, &mut self.cap_z_state[5]);
        mna.update_capacitor_state(mna.x[N111], mna.x[N011], self.c13b, &mut self.cap_z_state[6]);
        mna.update_capacitor_state(mna.x[N012], 0.0, self.c13, &mut self.cap_z_state[7]);

        mna.update_capacitor_state(mna.x[N000], mna.x[N001], CGK, &mut self.cap_z_state[8]);
        mna.update_capacitor_state(mna.x[N002], mna.x[N000], CAG, &mut self.cap_z_state[9]);
        mna.update_capacitor_state(mna.x[N002], mna.x[N001], CAK, &mut self.cap_z_state[10]);

        mna.update_capacitor_state(mna.x[N011], mna.x[N012], CGK, &mut self.cap_z_state[11]);
        mna.update_capacitor_state(mna.x[N013], mna.x[N011], CAG, &mut self.cap_z_state[12]);
        mna.update_capacitor_state(mna.x[N013], mna.x[N012], CAK, &mut self.cap_z_state[13]);

        // --- rhythm path ---

        mna.update_capacitor_state(mna.x[N013], mna.x[N015], self.c7, &mut self.cap_z_state[14]);
        mna.update_capacitor_state(mna.x[N015], mna.x[N026], self.c10, &mut self.cap_z_state[15]);
        mna.update_capacitor_state(mna.x[N026], 0.0, self.c11, &mut self.cap_z_state[16]);

        mna.x[N013]
    }
}
