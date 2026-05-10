use math::{create_vec, vector::VecF};
use mna::{circuit::*, state::*, tonestack};
use components::triode::{self, Triode, TriodeModel, SimdState};
use components::linear::*;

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
    // --- v1a grid supply resistor
    pub r1: Resistor,

    // --- v1a plate supply resistor
    pub r4: Resistor,

    // --- v1a cathode bypass
    pub r2: Resistor,
    pub r3: Resistor,
    pub c2: Capacitor,
    pub c3: Capacitor, // highpass for low-freq

    // --- eq sections
    pub r5: Resistor,
    pub r6: Resistor,
    pub c4: Capacitor,
    pub c5: Capacitor,
    pub c6: Capacitor,
    pub c7: Capacitor,
    pub c_bright: Capacitor,

    // pub rtop_vol1: f64,
    // pub rbot_vol1: f64,
    // pub rtop_treble: f64,
    // pub rbot_treble: f64,
    // pub r_bass: f64,
    // pub r_mid: f64,
    pub vol: Potentiometer2,
    pub treble: Potentiometer2,
    pub bass: Potentiometer1,
    pub mid: Potentiometer1,

    // --- v1b plate supply resistor
    pub r8: Resistor,

    // --- v1b cathode bypass
    pub r9: Resistor,
    pub c9: Capacitor,

    pub bass_shift: bool,
    pub treble_shift: bool,
    pub bright: bool,

    // pub cap_z_state: CapZState,
    // pub triode_z_state: TriodeZState,
    pub v1a: Triode,
    pub v1b: Triode,
}

const R_VOL1: f64 = 1e6;
const R_BASS: f64 = 250e3;
const R_MIDDLE: f64 = 10e3;
const R_TREBBLE: f64 = 250e3;

impl V1aV1b {
    /// val between 0-1
    pub fn set_volume1(&mut self, scale: f64) {
        self.vol.update(R_VOL1, scale);
        // self.rtop_vol1 = (R_VOL1 * (1.0 - scale)).max(1e-3);
        // self.rbot_vol1 = (R_VOL1 * scale).max(1e-3);
    }

    /// val between 0-1
    pub fn set_treble(&mut self, scale: f64) {
        self.treble.update(R_TREBBLE, scale);
        // self.rtop_treble = (R_TREBBLE * (1.0 - scale)).max(1e-3);
        // self.rbot_treble = (R_TREBBLE * scale).max(1e-3);
    }

    /// val between 0-1
    pub fn set_bass(&mut self, scale: f64) {
        self.bass.update(R_BASS, scale);
        // self.r_bass = (R_BASS * scale).max(1e-3);
    }

    /// val between 0-1
    pub fn set_middle(&mut self, scale: f64) {
        self.mid.update(R_MIDDLE, scale);
        // self.r_mid = (R_MIDDLE * scale).max(1e-3);
    }

    pub fn bass_shift(&mut self, active: bool) {
        // active = closed
        self.bass_shift = active
    }

    pub fn trebble_shift(&mut self, active: bool) {
        // active = closed
        self.treble_shift = active
    }

    pub fn rhythm_bright(&mut self, active: bool) {
        // active = closed
        self.bright = active
    }

    pub fn set_v1a(&mut self, model: TriodeModel) {
        self.v1a.model = model
    }

    pub fn set_v1b(&mut self, model: TriodeModel) {
        self.v1b.model = model
    }
}

impl Circuit<NODES, ELEM, LEN> for V1aV1b {
    const INIT: Self = Self {
        r1: Resistor::new(1e6),
        r2: Resistor::new(1.5e3),
        r3: Resistor::new(15e3),
        r4: Resistor::new(150e3),
        r5: Resistor::new(100e3),
        r6: Resistor::new(10e6),
        r8: Resistor::new(100e3),
        r9: Resistor::new(1.5e3),

        // rtop_vol1: R_VOL1 * (1.0 - 0.75),
        // rbot_vol1: R_VOL1 * 0.75,
        // rtop_treble: R_TREBBLE * (1.0 - 0.8),
        // rbot_treble: R_TREBBLE * 0.8,
        // r_bass: R_BASS * 0.25,
        // r_mid: R_MIDDLE * 0.33,

        vol: Potentiometer2::new(R_VOL1, 0.75),
        treble: Potentiometer2::new(R_TREBBLE, 0.8),
        bass: Potentiometer1::new(R_BASS, 0.25),
        mid: Potentiometer1::new(R_MIDDLE, 0.33),

        c2: Capacitor::new(0.47e-6),
        c3: Capacitor::new(15e-6),
        c4: Capacitor::new(0.047e-6),
        c5: Capacitor::new(0.1e-6),
        c6: Capacitor::new(250e-12),
        c7: Capacitor::new(750e-12),
        c9: Capacitor::new(15e-6),
        c_bright: Capacitor::new(180e-12),

        bass_shift: false,
        treble_shift: true,
        bright: false,

        // cap_z_state: vecf!(),
        // triode_z_state: vecf!(),
        v1a: Triode::new(TriodeModel::Rsd1),
        v1b: Triode::new(TriodeModel::Rsd1),
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        mna.stamp_voltage_source_a_gnd(N000, 0);
        mna.stamp_voltage_source_a_gnd(N010, 1);

        mna.stamp_switch_ideal_gnd(N003, SWITCHES, 0, self.bass_shift);
        mna.stamp_switch_ideal(N005, N006, SWITCHES, 1, self.treble_shift);
        mna.stamp_switch_ideal(N007, N011, SWITCHES, 2, self.bright);

        mna.stamp_resistor_gnd(N000, &self.r1);
        mna.stamp_resistor_gnd(N002, &self.r2);
        mna.stamp_resistor_gnd(N003, &self.r3);    // bass_shift -> 22e3
        mna.stamp_resistor(N010, N001, &self.r4);
        mna.stamp_resistor(N001, N004, &self.r5);
        mna.stamp_resistor(N005, N006, &self.r6); // treble-shift
        mna.stamp_resistor(N010, N014, &self.r8);
        mna.stamp_resistor_gnd(N015, &self.r9);

        // mna.stamp_resistor(N006, N007, self.rtop_treble);
        // mna.stamp_resistor(N007, N008, self.rbot_treble);
        // mna.stamp_resistor(N008, N009, self.r_bass);
        // mna.stamp_resistor_gnd(N009, self.r_mid);
        // mna.stamp_resistor(N007, N013, self.rtop_vol1);
        // mna.stamp_resistor_gnd(N013, self.rbot_vol1);

        mna.stamp_potentiometer2(N006, N007, N008, &self.treble);
        mna.stamp_potentiometer1(N008, N009, &self.bass);
        mna.stamp_potentiometer1_gnd(N009, &self.mid);
        mna.stamp_potentiometer2_gnd(N007, N013, &self.vol);

        mna.stamp_capacitor_gnd(N002, &self.c2);
        mna.stamp_capacitor(N002, N003, &self.c3); // bass_shift -> 22e-6
        mna.stamp_capacitor(N004, N009, &self.c4);
        mna.stamp_capacitor(N004, N008, &self.c5);
        mna.stamp_capacitor(N001, N006, &self.c6);
        mna.stamp_capacitor(N001, N005, &self.c7);
        mna.stamp_capacitor(N011, N013, &self.c_bright);
        mna.stamp_capacitor_gnd(N015, &self.c9);

        mna.stamp_capacitor(N001, N000, &self.v1a.cag);
        mna.stamp_capacitor(N001, N002, &self.v1a.cak);
        mna.stamp_capacitor(N000, N002, &self.v1a.cgk);

        mna.stamp_capacitor(N014, N013, &self.v1b.cag);
        mna.stamp_capacitor(N014, N015, &self.v1b.cak);
        mna.stamp_capacitor(N013, N015, &self.v1b.cgk);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_voltage_source_b(1, VE3);

        mna.stamp_capacitor_z_state_gnd(N002, &self.c2);   // self.c2;
        mna.stamp_capacitor_z_state(N002, N003, &self.c3);  // self.c3;
        mna.stamp_capacitor_z_state(N004, N009, &self.c4);  // self.c4;
        mna.stamp_capacitor_z_state(N004, N008, &self.c5);  // self.c5;
        mna.stamp_capacitor_z_state(N001, N006, &self.c6);  // self.c6;
        mna.stamp_capacitor_z_state(N001, N005, &self.c7);  // self.c7;
        mna.stamp_capacitor_z_state(N011, N013, &self.c_bright);  // self.c_bright;
        mna.stamp_capacitor_z_state_gnd(N015, &self.c9);   // self.c9;

        mna.stamp_capacitor_z_state(N001, N000, &self.v1a.cag); // Triode::CAG;
        mna.stamp_capacitor_z_state(N001, N002, &self.v1a.cak); // Triode::CAK;
        mna.stamp_capacitor_z_state(N000, N002, &self.v1a.cgk); // Triode::CGK;

        mna.stamp_capacitor_z_state(N014, N013, &self.v1b.cag); // Triode::CAG;
        mna.stamp_capacitor_z_state(N014, N015, &self.v1b.cak); // Triode::CAK;
        mna.stamp_capacitor_z_state(N013, N015, &self.v1b.cgk); // Triode::CGK;
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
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
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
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
    fn process(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) -> f64 {
        mna.solve(self, v_in, N000);

        mna.update_capacitor_z_state_gnd(N002, &mut self.c2);
        mna.update_capacitor_z_state(N002, N003, &mut self.c3);
        mna.update_capacitor_z_state(N004, N009, &mut self.c4);
        mna.update_capacitor_z_state(N004, N008, &mut self.c5);
        mna.update_capacitor_z_state(N001, N006, &mut self.c6);
        mna.update_capacitor_z_state(N001, N005, &mut self.c7);
        mna.update_capacitor_z_state(N011, N013, &mut self.c_bright);
        mna.update_capacitor_z_state_gnd(N015, &mut self.c9);

        mna.update_capacitor_z_state(N001, N000, &mut self.v1a.cag);
        mna.update_capacitor_z_state(N001, N002, &mut self.v1a.cak);
        mna.update_capacitor_z_state(N000, N002, &mut self.v1a.cgk);

        mna.update_capacitor_z_state(N014, N013, &mut self.v1b.cag);
        mna.update_capacitor_z_state(N014, N015, &mut self.v1b.cak);
        mna.update_capacitor_z_state(N013, N015, &mut self.v1b.cgk);

        mna.x[N014]
    }
}

#[cfg(test)]
mod stage1 {
    use super::*;

    // #[test]
    // fn s1() {
    //     let mut c = Stage1::new();
    //     c.circuit.rhythm_bright(true);
    //     c.circuit.trebble_shift(false);

    //     let inputs = [0.0, 5.0, 10.0];
    //     let mut outputs = [0.0, 0.0, 0.0];
    //     for i in 0..3 {
    //         outputs[i] = c.process(inputs[i]);
    //     }
    //     #[cfg(feature = "stats")] c.mna.print_stats("stage 1", 3.0);
    //     println!("{inputs:?} => {outputs:?}");
    //     println!("N011: {:.2}", c.mna.x[N011]);
    //     println!("N005: {:.2}", c.mna.x[N005]);
    //     println!("N006: {:.2}", c.mna.x[N006]);
    // }

    #[test]
    fn linear() {
        let mut c = Stage1::new();
        c.circuit.stamp_linear(&mut c.mna);
        println!("{:?}", c.mna.a_linear)
    }
}
