use crate::vector::VecF;
use crate::triode::{Triode, TriodeModel};
use crate::vecf;

use super::tonestack::*;
use super::state::{MnaState, StampMode, GND};

const V_N004: usize = 0;
const V_N033: usize = 1;
const V_N015: usize = 2;
const V_N005: usize = 3;
const V_N008: usize = 4;
const V_N007: usize = 5;
const V_N016: usize = 6;
const V_N028: usize = 7;
const V_N020: usize = 8;
const V_N019: usize = 9;

const NS: usize = 10;
const VS: usize = 1;
const M: usize = NS + VS;
const LEN: usize = M * M;

const VE: f64 = 405.0;
const R_VOLUME: f64 = 1e6;
const R_BASS: f64 = 250e3;
const R_MIDDLE: f64 = 10e3;
const R_TREBBLE: f64 = 150e3;

crate::sub_circuit!(V1AStage, V1A, 10, 1);
crate::create_vec!(Vec10 => [f64; 10]);

#[derive(Clone, Copy)]
pub enum Channel {
    Ch1,
    Ch2,
    Ch3,
}

pub struct V1A {
    pub r1:   f64,
    pub r2:   f64,
    pub r4:   f64,
    pub r5:   f64,
    pub r5a:  f64,

    // --- missing:
    // r3: 15e3,    // bass shift
    // r6: 10e6,    // trebble shift
    // c8: 180e-12, // bright switch

    pub c1:   f64,
    pub c2:   f64,
    pub c3:   f64,
    pub c4:   f64,
    pub c5:   f64,
    pub c6:   f64,
    pub c13b: f64,
    
    // --- Potentiometers ---

    /// Rtop = R * (1 - k)
    pub ra_volume1: f64,
    /// Rbot = R * k
    pub rc_volume1: f64,

    /// Rtop = R * (1 - k)
    pub ra_treble:  f64,
    /// Rbot = R * k
    pub rc_treble:  f64,
    pub r_bass:    f64,
    pub r_mid:     f64,
    
    // State variables for capacitors (z-domain history)
    // [0] C1, [1] C2, [2] C3, [3] C4, [4] C5, [5] C6, [6] C13B,
    // [7] Cgk, [8] Cag, [9] Cak
    pub cap_z_state: Vec10,

    pub bass_shift: bool,
    pub treble_shift: bool,
    pub bright: bool,
    pub triode_model: TriodeModel,
}

impl V1A {
    /// val between 0-1
    #[inline(always)]
    pub fn set_volume1(&mut self, volume: f64) {
        let val = volume * volume;
        self.ra_volume1 = R_VOLUME * (1.0 - val);
        self.rc_volume1 = R_VOLUME * val;
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_bass(&mut self, bass: f64) {
        self.r_bass = R_BASS * (bass * bass);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_middle(&mut self, middle: f64) {
        self.r_mid = R_MIDDLE * (middle * middle);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_treble(&mut self, treble: f64) {
        let val = treble * treble;
        self.ra_treble = R_TREBBLE * (1.0 - val);
        self.rc_treble = R_TREBBLE * val;
    }
}

impl Block<NS, VS, M, LEN> for V1A {
    const INIT: Self = Self {
        r1: 1e6,
        r2: 1.5e3,
        r4: 150e3,
        r5: 100e3,
        r5a: 100e3,
        c1: 0.47e-6,
        c2: 22e-6,
        c3: 0.047e-6,
        c4: 0.1e-6,
        c5: 250e-12,
        c6: 750e-12,
        c13b: 180e-12,
        ra_volume1: R_VOLUME * (1.0 - (0.75 * 0.75)),
        rc_volume1: R_VOLUME * (0.75 * 0.75),
        ra_treble: R_TREBBLE * (1.0 - (0.8 * 0.8)),
        rc_treble: R_TREBBLE * (0.8 * 0.8),
        r_bass: R_BASS * (0.25 * 0.25),
        r_mid: R_MIDDLE * (0.33 * 0.33),
        cap_z_state: vecf!(),
        bass_shift: false,
        treble_shift: false,
        bright: false,
        triode_model: TriodeModel::Rsd1,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
        // Stamp the input signal source
        mna.stamp_voltage_source_a(V_N019, GND, 0);
        // mna.stamp_voltage_source_a(V_N003, GND, 1); // new

        // mna.b_linear[NS + 1] = VE;
        mna.b_linear[V_N004] = VE / self.r4;

        mna.stamp_resistor_linear(V_N004, GND, self.r4);
        mna.stamp_resistor_linear(V_N033, GND,    self.r2);
        mna.stamp_resistor_linear(V_N019, GND,    self.r1);
        mna.stamp_resistor_linear(V_N004, V_N015, self.r5);
        mna.stamp_resistor_linear(V_N008, V_N007, self.r5a);
        mna.stamp_resistor_linear(V_N020, V_N008, self.ra_volume1);
        mna.stamp_resistor_linear(GND,    V_N020, self.rc_volume1);
        mna.stamp_resistor_linear(V_N005, V_N007, self.ra_treble);
        mna.stamp_resistor_linear(V_N007, V_N016, self.rc_treble);
        mna.stamp_resistor_linear(V_N016, V_N028, self.r_bass);
        mna.stamp_resistor_linear(V_N028, GND,    self.r_mid);

        // if active -> (V_N033 - ???) * C2, (??? - GND) * R3

        // Stamp the constant, linear part of the capacitors
        mna.stamp_capacitor_a(V_N033, GND,    self.c1);
        mna.stamp_capacitor_a(V_N033, GND,    self.c2);
        mna.stamp_capacitor_a(V_N028, V_N015, self.c3);
        mna.stamp_capacitor_a(V_N016, V_N015, self.c4);
        mna.stamp_capacitor_a(V_N005, V_N004, self.c5);
        mna.stamp_capacitor_a(V_N005, V_N004, self.c6);
        mna.stamp_capacitor_a(V_N020, V_N008, self.c13b);

        // Stamp the constant, linear part of the triode parasitic capacitances
        mna.stamp_capacitor_a(V_N019, V_N033, Triode::CGK);
        mna.stamp_capacitor_a(V_N004, V_N019, Triode::CAG);
        mna.stamp_capacitor_a(V_N004, V_N033, Triode::CAK);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) {
        // Stamp the input signal source
        mna.stamp_voltage_source_b(0, v_in);

        // Stamp only the dynamic history current of the capacitors
        mna.stamp_capacitor_b(V_N033, GND, self.cap_z_state[0]);      // C1
        mna.stamp_capacitor_b(V_N033, GND, self.cap_z_state[1]);      // C2
        mna.stamp_capacitor_b(V_N028, V_N015, self.cap_z_state[2]);   // C3
        mna.stamp_capacitor_b(V_N016, V_N015, self.cap_z_state[3]);   // C4
        mna.stamp_capacitor_b(V_N005, V_N004, self.cap_z_state[4]);   // C5
        mna.stamp_capacitor_b(V_N005, V_N004, self.cap_z_state[5]);   // C6
        mna.stamp_capacitor_b(V_N020, V_N008, self.cap_z_state[6]);   // C13B

        // Stamp the dynamic history currents of the triode parasitic capacitances
        mna.stamp_capacitor_b(V_N019, V_N033, self.cap_z_state[7]); // Cgk
        mna.stamp_capacitor_b(V_N004, V_N019, self.cap_z_state[8]); // Cag
        mna.stamp_capacitor_b(V_N004, V_N033, self.cap_z_state[9]); // Cak

    }

    #[inline(always)]
    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
        let v_p = x[V_N004];
        let v_g = x[V_N019];
        let v_c = x[V_N033];

        let ts = Triode::calculate(v_p - v_c, v_g - v_c, self.triode_model);

        let i_p_lin = ts.ip - ts.g_p * (v_p - v_c) - ts.g_g * (v_g - v_c);
        mna.stamp_current_source(V_N004, V_N033, i_p_lin);

        let i_g_lin = ts.ig - ts.g_ig * (v_g - v_c);
        mna.stamp_current_source(V_N019, V_N033, i_g_lin);

        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(V_N004, V_N033, ts.g_p);
            mna.stamp_conductance(V_N019, V_N033, ts.g_ig);

            mna.a[V_N004][V_N019] += ts.g_g;
            mna.a[V_N004][V_N033] -= ts.g_g;

            mna.a[V_N033][V_N019] -= ts.g_g;
            mna.a[V_N033][V_N033] += ts.g_g;
        }
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) -> f64 {
        mna.solve(self, v_in);

        mna.update_capacitor_state(mna.x[V_N033], 0.0,           self.c1,   &mut self.cap_z_state[0]);
        mna.update_capacitor_state(mna.x[V_N033], 0.0,           self.c2,   &mut self.cap_z_state[1]);
        mna.update_capacitor_state(mna.x[V_N028], mna.x[V_N015], self.c3,   &mut self.cap_z_state[2]);
        mna.update_capacitor_state(mna.x[V_N016], mna.x[V_N015], self.c4,   &mut self.cap_z_state[3]);
        mna.update_capacitor_state(mna.x[V_N005], mna.x[V_N004], self.c5,   &mut self.cap_z_state[4]);
        mna.update_capacitor_state(mna.x[V_N005], mna.x[V_N004], self.c6,   &mut self.cap_z_state[5]);
        mna.update_capacitor_state(mna.x[V_N020], mna.x[V_N008], self.c13b, &mut self.cap_z_state[6]);

        // Update history state for triode parasitic capacitances
        mna.update_capacitor_state(mna.x[V_N019], mna.x[V_N033], Triode::CGK, &mut self.cap_z_state[7]);
        mna.update_capacitor_state(mna.x[V_N004], mna.x[V_N019], Triode::CAG, &mut self.cap_z_state[8]);
        mna.update_capacitor_state(mna.x[V_N004], mna.x[V_N033], Triode::CAK, &mut self.cap_z_state[9]);

        mna.x[V_N020]
    }
}
