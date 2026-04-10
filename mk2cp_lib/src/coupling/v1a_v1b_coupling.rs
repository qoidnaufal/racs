use math::{vecf, create_vec, vector::VecF};
use mna::{block::*, state::*, sub_circuit};
use components::triode::*;

use crate::VE;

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

const NS: usize = 15;
const VS: usize = 2;
const M: usize = NS + VS;
const LEN: usize = M * M;

create_vec!(CapZState => [f64; 8]);
sub_circuit!(Stage1, V1AV1B, 15, 2);

pub struct V1AV1B {
    pub r1: f64,
    pub r2: f64,
    pub r3: f64,
    pub r4: f64,
    pub r5: f64,
    pub r6: f64,
    pub r7: f64,
    pub r8: f64,

    pub r_bass_shift: f64,
    pub r_trebble_shift: f64,
    pub r_bright: f64,
    pub rtop_vol1: f64,
    pub rbot_vol1: f64,
    pub rtop_treble: f64,
    pub rbot_treble: f64,
    pub r_bass: f64,
    pub r_mid: f64,

    pub c1: f64,
    pub c2: f64,
    pub c3: f64,
    pub c4: f64,
    pub c5: f64,
    pub c6: f64,
    pub c8: f64,
    pub c13: f64,

    pub cap_z_state: CapZState,
    pub v1a_triode: TriodeModel,
    pub v1b_triode: TriodeModel,
}

const R_VOL1: f64 = 1e6;
const R_BASS: f64 = 250e3;
const R_MIDDLE: f64 = 10e3;
const R_TREBBLE: f64 = 250e3;

impl V1AV1B {
    /// val between 0-1
    #[inline(always)]
    pub fn set_volume1(&mut self, val: f64) {
        // let val = val * val;
        self.rtop_vol1 = (R_VOL1 * (1.0 - val)).max(1e-3);
        self.rbot_vol1 = (R_VOL1 * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_treble(&mut self, val: f64) {
        // let val = val * val;
        self.rtop_treble = (R_TREBBLE * (1.0 - val)).max(1e-3);
        self.rbot_treble = (R_TREBBLE * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_bass(&mut self, val: f64) {
        // let val = val * val;
        self.r_bass = (R_BASS * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_middle(&mut self, val: f64) {
        // let val = val * val;
        self.r_mid = (R_MIDDLE * val).max(1e-3);
    }

    #[inline(always)]
    pub fn bass_shift(&mut self, active: bool) {
        if active {
            self.r_bass_shift = 100e6;
        } else {
            self.r_bass_shift = 1.0;
        }
    }

    #[inline(always)]
    pub fn trebble_shift(&mut self, active: bool) {
        if active {
            self.r_trebble_shift = 100e6;
        } else {
            self.r_trebble_shift = 1.0;
        }
    }

    #[inline(always)]
    pub fn bright_switch(&mut self, active: bool) {
        if active {
            self.r_trebble_shift = 1.0
        } else {
            self.r_trebble_shift = 100e6
        }
    }
}

impl Block<NS, VS, M, LEN> for V1AV1B {
    const INIT: Self = Self {
        r1: 1e6,
        r2: 1.5e3,
        r3: 15e3,
        r4: 150e3,
        r_bass_shift: 1.0,
        c1: 0.47e-6,
        c2: 15e-6,
        r5: 100e3,
        r6: 10e6,
        r_trebble_shift: 1.0,
        r_bright: 1.0,
        rtop_vol1: R_VOL1 * (1.0 - 0.75),
        rbot_vol1: R_VOL1 * 0.75,
        rtop_treble: R_TREBBLE * (1.0 - 0.6),
        rbot_treble: R_TREBBLE * 0.6,
        r_bass: R_BASS * 0.3,
        r_mid: R_MIDDLE * 0.45,
        c3: 0.047e-6,
        c4: 0.1e-6,
        c5: 250e-12,
        c6: 750e-12,
        c8: 180e-12,
        r7: 1.5e3,
        r8: 100e3,
        c13: 15e-6,
        cap_z_state: vecf!(),
        v1a_triode: TriodeModel::Rsd1,
        v1b_triode: TriodeModel::Rsd1,
    };

    fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
        mna.stamp_voltage_source_a(N000, GND, 0);
        mna.stamp_voltage_source_a(N014, GND, 1);
        mna.b[NS + 1] = VE;

        mna.stamp_resistor_linear(N000, GND, self.r1);
        mna.stamp_resistor_linear(N001, GND, self.r2);
        mna.stamp_resistor_linear(N003, GND, self.r3);
        mna.stamp_resistor_linear(N002, N014, self.r4);
        mna.stamp_resistor_linear(N002, N004, self.r5);
        mna.stamp_resistor_linear(N005, N006, self.r6);
        mna.stamp_resistor_linear(N012, GND, self.r7);
        mna.stamp_resistor_linear(N013, N014, self.r8);

        mna.stamp_resistor_linear(N007, N011, self.rtop_vol1);
        mna.stamp_resistor_linear(N011, GND, self.rbot_vol1);
        mna.stamp_resistor_linear(N006, N007, self.rtop_treble);
        mna.stamp_resistor_linear(N007, N008, self.rbot_treble);
        mna.stamp_resistor_linear(N008, N009, self.r_bass);
        mna.stamp_resistor_linear(N009, GND, self.r_mid);

        mna.stamp_resistor_linear(N003, GND, self.r_bass_shift);
        mna.stamp_resistor_linear(N005, N006, self.r_trebble_shift);
        mna.stamp_resistor_linear(N010, N011, self.r_bright);

        mna.stamp_capacitor_a(N001, GND, self.c1);
        mna.stamp_capacitor_a(N001, N003, self.c2);
        mna.stamp_capacitor_a(N004, N009, self.c3);
        mna.stamp_capacitor_a(N004, N008, self.c4);
        mna.stamp_capacitor_a(N002, N006, self.c5);
        mna.stamp_capacitor_a(N002, N005, self.c6);
        mna.stamp_capacitor_a(N007, N010, self.c8);
        mna.stamp_capacitor_a(N012, GND, self.c13);

        // mna.stamp_capacitor_a(N000, N001, Triode::CGK);
        // mna.stamp_capacitor_a(N002, N000, Triode::CAG);
        // mna.stamp_capacitor_a(N002, N001, Triode::CAK);

        // mna.stamp_capacitor_a(N011, N012, Triode::CGK);
        // mna.stamp_capacitor_a(N013, N011, Triode::CAG);
        // mna.stamp_capacitor_a(N013, N012, Triode::CAK);
    }

    fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);

        mna.stamp_capacitor_b(N001, GND, self.cap_z_state[0]);  // self.c1;
        mna.stamp_capacitor_b(N001, N003, self.cap_z_state[1]); // self.c2;
        mna.stamp_capacitor_b(N004, N009, self.cap_z_state[2]); // self.c3;
        mna.stamp_capacitor_b(N004, N008, self.cap_z_state[3]); // self.c4;
        mna.stamp_capacitor_b(N002, N006, self.cap_z_state[4]); // self.c5;
        mna.stamp_capacitor_b(N002, N005, self.cap_z_state[5]); // self.c6;
        mna.stamp_capacitor_b(N007, N010, self.cap_z_state[6]); // self.c8;
        mna.stamp_capacitor_b(N012, GND, self.cap_z_state[7]);  // self.c13;

        // mna.stamp_capacitor_b(N000, N001, self.cap_z_state[8]);  // Triode::CGK;
        // mna.stamp_capacitor_b(N002, N000, self.cap_z_state[9]);  // Triode::CAG;
        // mna.stamp_capacitor_b(N002, N001, self.cap_z_state[10]); // Triode::CAK;

        // mna.stamp_capacitor_b(N011, N012, self.cap_z_state[11]); // Triode::CGK;
        // mna.stamp_capacitor_b(N013, N011, self.cap_z_state[12]); // Triode::CAG;
        // mna.stamp_capacitor_b(N013, N012, self.cap_z_state[13]); // Triode::CAK;
    }

    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
        let v_p_1a = x[N002];
        let v_g_1a = x[N000];
        let v_k_1a = x[N001];

        let v_p_1b = x[N013];
        let v_g_1b = x[N011];
        let v_k_1b = x[N012];

        let state_1a = Triode::calculate(v_p_1a - v_k_1a, v_g_1a - v_k_1a, self.v1a_triode);
        let state_1b = Triode::calculate(v_p_1b - v_k_1b, v_g_1b - v_k_1b, self.v1b_triode);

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

    fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) -> f64 {
        mna.solve(self, v_in);

        mna.update_capacitor_state(mna.x[N001], mna.x[GND], self.c1, &mut self.cap_z_state[0]);
        mna.update_capacitor_state(mna.x[N001], mna.x[N003], self.c2, &mut self.cap_z_state[1]);
        mna.update_capacitor_state(mna.x[N004], mna.x[N009], self.c3, &mut self.cap_z_state[2]);
        mna.update_capacitor_state(mna.x[N004], mna.x[N008], self.c4, &mut self.cap_z_state[3]);
        mna.update_capacitor_state(mna.x[N002], mna.x[N006], self.c5, &mut self.cap_z_state[4]);
        mna.update_capacitor_state(mna.x[N002], mna.x[N005], self.c6, &mut self.cap_z_state[5]);
        mna.update_capacitor_state(mna.x[N007], mna.x[N010], self.c8, &mut self.cap_z_state[6]);
        mna.update_capacitor_state(mna.x[N012], mna.x[GND], self.c13, &mut self.cap_z_state[7]);

        // mna.update_capacitor_state(mna.x[N000], mna.x[N001], Triode::CGK, &mut self.cap_z_state[8]);
        // mna.update_capacitor_state(mna.x[N002], mna.x[N000], Triode::CAG, &mut self.cap_z_state[9]);
        // mna.update_capacitor_state(mna.x[N002], mna.x[N001], Triode::CAK, &mut self.cap_z_state[10]);

        // mna.update_capacitor_state(mna.x[N011], mna.x[N012], Triode::CGK, &mut self.cap_z_state[11]);
        // mna.update_capacitor_state(mna.x[N013], mna.x[N011], Triode::CAG, &mut self.cap_z_state[12]);
        // mna.update_capacitor_state(mna.x[N013], mna.x[N012], Triode::CAK, &mut self.cap_z_state[13]);

        mna.x[N013]
    }
}
