use math::{vecf, create_vec, vector::VecF};
use mna::{circuit::*, state::*, tonestack};
use components::triode::*;

use crate::VE3;

const N003: usize = 0;
const N004: usize = 1;
const N005: usize = 2;
const N006: usize = 3;
const N007: usize = 4;
const N008: usize = 5;
const N009: usize = 6;
const N010: usize = 7;
const N011: usize = 8;

const N000: usize = 9;
const N001: usize = 10;
const N002: usize = 11;
const N013: usize = 12;
const N014: usize = 13;
const N015: usize = 14;

const SWITCHES: usize = 3;
const NODES: usize = 15 + SWITCHES;
const VS: usize = 2;
const ELEM: usize = NODES + VS;
const LEN: usize = ELEM * ELEM;

create_vec!(CapZState => [f64; 8]);
create_vec!(TriodeZState => [f64; 6]);
tonestack!(Stage1, V1aV1b, NODES, VS);

pub struct V1aV1b {
    // --- v1a plate supply resistor
    // pub r1: f64,

    // --- v1a cathode bypass
    // pub r2: f64,
    // pub r3: f64,
    // pub c2: f64,
    // pub c3: f64, // highpass for low-freq

    // --- eq sections
    // pub r4: f64,
    // pub r5: f64,
    // pub r6: f64,
    // pub c4: f64,
    // pub c5: f64,
    // pub c6: f64,
    // pub c7: f64,
    // pub c_bright: f64,

    pub rtop_vol1: f64,
    pub rbot_vol1: f64,
    pub rtop_treble: f64,
    pub rbot_treble: f64,
    pub r_bass: f64,
    pub r_mid: f64,

    // --- v1b plate supply resistor
    // pub r8: f64,

    // --- v1b cathode bypass
    // pub r9: f64,
    // pub c9: f64,

    pub bass_shift: bool,
    pub treble_shift: bool,
    pub bright: bool,

    pub cap_z_state: CapZState,
    pub triode_z_state: TriodeZState,
    pub v1a: TriodeModel,
    pub v1b: TriodeModel,
}

const R_VOL1: f64 = 1e6;
const R_BASS: f64 = 250e3;
const R_MIDDLE: f64 = 10e3;
const R_TREBBLE: f64 = 250e3;

impl V1aV1b {
    /// val between 0-1
    #[inline(always)]
    pub fn set_volume1(&mut self, val: f64) {
        self.rtop_vol1 = (R_VOL1 * (1.0 - val)).max(1e-3);
        self.rbot_vol1 = (R_VOL1 * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_treble(&mut self, val: f64) {
        self.rtop_treble = (R_TREBBLE * (1.0 - val)).max(1e-3);
        self.rbot_treble = (R_TREBBLE * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_bass(&mut self, val: f64) {
        self.r_bass = (R_BASS * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_middle(&mut self, val: f64) {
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

impl Circuit<NODES, ELEM, LEN> for V1aV1b {
    const INIT: Self = Self {
        // r1: 1e6,
        // r2: 1.5e3,
        // r3: 15e3,
        // r4: 150e3,
        // r5: 100e3,
        // r6: 10e6,
        // r8: 100e3,
        // r9: 1.5e3,

        rtop_vol1: R_VOL1 * (1.0 - 0.75),
        rbot_vol1: R_VOL1 * 0.75,
        rtop_treble: R_TREBBLE * (1.0 - 0.8),
        rbot_treble: R_TREBBLE * 0.8,
        r_bass: R_BASS * 0.25,
        r_mid: R_MIDDLE * 0.33,

        // c2: 0.47e-6,
        // c3: 15e-6,
        // c4: 0.047e-6,
        // c5: 0.1e-6,
        // c6: 250e-12,
        // c7: 750e-12,
        // c9: 15e-6,
        // c_bright: 120e-12,

        bass_shift: false,
        treble_shift: true,
        bright: false,

        cap_z_state: vecf!(),
        triode_z_state: vecf!(),
        v1a: TriodeModel::Rsd1,
        v1b: TriodeModel::Rsd1,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        mna.stamp_voltage_source_a_gnd(N000, 0);
        mna.stamp_voltage_source_a_gnd(N010, 1);

        mna.stamp_switch_ideal_gnd(N003, SWITCHES, 0, self.bass_shift);
        mna.stamp_switch_ideal(N005, N006, SWITCHES, 1, self.treble_shift);
        mna.stamp_switch_ideal(N007, N011, SWITCHES, 2, self.bright);

        mna.stamp_resistor_gnd(N000, 1e6);     // r1
        mna.stamp_resistor_gnd(N002, 1.5e3);   // r2
        mna.stamp_resistor_gnd(N003, 15e3);    // r3
        mna.stamp_resistor(N010, N001, 150e3); // r4
        mna.stamp_resistor(N001, N004, 100e3); // r5
        mna.stamp_resistor(N005, N006, 10e6);  // r6 -> treble-shift
        mna.stamp_resistor(N010, N014, 100e3); // r8
        mna.stamp_resistor_gnd(N015, 1.5e3);   // r9

        mna.stamp_resistor(N006, N007, self.rtop_treble);
        mna.stamp_resistor(N007, N008, self.rbot_treble);
        mna.stamp_resistor(N008, N009, self.r_bass);
        mna.stamp_resistor_gnd(N009, self.r_mid);
        mna.stamp_resistor(N007, N013, self.rtop_vol1);
        mna.stamp_resistor_gnd(N013, self.rbot_vol1);

        mna.stamp_capacitor_gnd(N002, 0.47e-6);    // c2
        mna.stamp_capacitor(N002, N003, 15e-6);    // c3
        mna.stamp_capacitor(N004, N009, 0.047e-6); // c4
        mna.stamp_capacitor(N004, N008, 0.1e-6);   // c5
        mna.stamp_capacitor(N001, N006, 250e-12);  // c6
        mna.stamp_capacitor(N001, N005, 750e-12);  // c7
        mna.stamp_capacitor(N011, N013, 120e-12);  // c_bright
        mna.stamp_capacitor_gnd(N015, 15e-6);      // c9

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
        mna.stamp_voltage_source_b(1, VE3);

        mna.stamp_capacitor_z_state_gnd(N002,  self.cap_z_state[0]);   // self.c2;
        mna.stamp_capacitor_z_state(N002, N003, self.cap_z_state[1]);  // self.c3;
        mna.stamp_capacitor_z_state(N004, N009, self.cap_z_state[2]);  // self.c4;
        mna.stamp_capacitor_z_state(N004, N008, self.cap_z_state[3]);  // self.c5;
        mna.stamp_capacitor_z_state(N001, N006, self.cap_z_state[4]);  // self.c6;
        mna.stamp_capacitor_z_state(N001, N005, self.cap_z_state[5]);  // self.c7;
        mna.stamp_capacitor_z_state(N011, N013, self.cap_z_state[6]);  // self.c_bright;
        mna.stamp_capacitor_z_state_gnd(N015,  self.cap_z_state[7]);   // self.c9;

        mna.stamp_capacitor_z_state(N000, N002, self.triode_z_state[0]);  // Triode::CGK;
        mna.stamp_capacitor_z_state(N001, N000, self.triode_z_state[1]);  // Triode::CAG;
        mna.stamp_capacitor_z_state(N001, N002, self.triode_z_state[2]); // Triode::CAK;

        mna.stamp_capacitor_z_state(N013, N015, self.triode_z_state[3]); // Triode::CGK;
        mna.stamp_capacitor_z_state(N014, N013, self.triode_z_state[4]); // Triode::CAG;
        mna.stamp_capacitor_z_state(N014, N015, self.triode_z_state[5]); // Triode::CAK;
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear_b(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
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
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear_ab(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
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

        mna.stamp_conductance(N001, N002, g_plate[0]);
        mna.stamp_conductance(N000, N002, g_grid[0]);
        mna.stamp_transconductance(N001, N000, N002, g_m[0]);

        mna.stamp_conductance(N014, N015, g_plate[1]);
        mna.stamp_conductance(N013, N015, g_grid[1]);
        mna.stamp_transconductance(N014, N013, N015, g_m[1]);
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear_with_lu(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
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

        mna.stamp_conductance_with_lu(N001, N002, g_plate[0]);
        mna.stamp_conductance_with_lu(N000, N002, g_grid[0]);
        mna.stamp_transconductance_with_lu(N001, N000, N002, g_m[0]);

        mna.stamp_conductance_with_lu(N014, N015, g_plate[1]);
        mna.stamp_conductance_with_lu(N013, N015, g_grid[1]);
        mna.stamp_transconductance_with_lu(N014, N013, N015, g_m[1]);
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear_b(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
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
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear_ab(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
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

        mna.stamp_conductance(N001, N002, state_1a.g_plate);
        mna.stamp_conductance(N000, N002, state_1a.g_grid);
        mna.stamp_transconductance(N001, N000, N002, state_1a.g_m);

        mna.stamp_conductance(N014, N015, state_1b.g_plate);
        mna.stamp_conductance(N013, N015, state_1b.g_grid);
        mna.stamp_transconductance(N014, N013, N015, state_1b.g_m);
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear_with_lu(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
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

        mna.stamp_conductance_with_lu(N001, N002, state_1a.g_plate);
        mna.stamp_conductance_with_lu(N000, N002, state_1a.g_grid);
        mna.stamp_transconductance_with_lu(N001, N000, N002, state_1a.g_m);

        mna.stamp_conductance_with_lu(N014, N015, state_1b.g_plate);
        mna.stamp_conductance_with_lu(N013, N015, state_1b.g_grid);
        mna.stamp_transconductance_with_lu(N014, N013, N015, state_1b.g_m);
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) -> f64 {
        mna.solve(self, v_in, N000);

        mna.update_capacitor_z_state_gnd(mna.x[N002], 0.47e-6, &mut self.cap_z_state[0]); // c2
        mna.update_capacitor_z_state(mna.x[N002], mna.x[N003], 15e-6, &mut self.cap_z_state[1]); // c3
        mna.update_capacitor_z_state(mna.x[N004], mna.x[N009], 0.047e-6, &mut self.cap_z_state[2]); // c4
        mna.update_capacitor_z_state(mna.x[N004], mna.x[N008], 0.1e-6, &mut self.cap_z_state[3]); // c5
        mna.update_capacitor_z_state(mna.x[N001], mna.x[N006], 250e-12, &mut self.cap_z_state[4]); // c6
        mna.update_capacitor_z_state(mna.x[N001], mna.x[N005], 750e-12, &mut self.cap_z_state[5]); // c7
        mna.update_capacitor_z_state(mna.x[N011], mna.x[N013], 120e-12, &mut self.cap_z_state[6]); // c_bright
        mna.update_capacitor_z_state_gnd(mna.x[N015], 15e-6, &mut self.cap_z_state[7]); // c9

        mna.update_capacitor_z_state(mna.x[N000], mna.x[N002], CGK, &mut self.triode_z_state[0]);
        mna.update_capacitor_z_state(mna.x[N001], mna.x[N000], CAG, &mut self.triode_z_state[1]);
        mna.update_capacitor_z_state(mna.x[N001], mna.x[N002], CAK, &mut self.triode_z_state[2]);

        mna.update_capacitor_z_state(mna.x[N013], mna.x[N015], CGK, &mut self.triode_z_state[3]);
        mna.update_capacitor_z_state(mna.x[N014], mna.x[N013], CAG, &mut self.triode_z_state[4]);
        mna.update_capacitor_z_state(mna.x[N014], mna.x[N015], CAK, &mut self.triode_z_state[5]);

        mna.x[N014]
    }
}

#[cfg(test)]
mod stage1 {
    use super::*;

    #[test]
    fn s1() {
        let mut c = Stage1::new();
        c.circuit.rhythm_bright(true);
        c.circuit.trebble_shift(false);

        let inputs = [0.0, 5.0, 10.0];
        let mut outputs = [0.0, 0.0, 0.0];
        for i in 0..3 {
            outputs[i] = c.process(inputs[i]);
        }
        #[cfg(feature = "stats")] c.mna.print_stats("stage 1", 3.0);
        println!("{inputs:?} => {outputs:?}");
        println!("N011: {:.2}", c.mna.x[N011]);
        println!("N005: {:.2}", c.mna.x[N005]);
        println!("N006: {:.2}", c.mna.x[N006]);
    }
}
