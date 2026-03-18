use crate::vector::VecF64;
use crate::triode::Triode;
use crate::vecf64;

use super::tonestack::*;
use super::solver::{MnaSolver, StampMode, GND};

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

crate::sub_circuit!(V1AStage, V1A, 10, 1);
// crate::create_vec!(f64 => Vec7, 7); // TODO: expand to Vec10
crate::create_vec!(f64 => Vec10, 10); // TODO: expand to Vec10

pub struct V1A {
    pub r1:   f64,
    pub r2:   f64,
    pub r4:   f64,
    pub r5:   f64,
    pub r5a:  f64,

    pub c1:   f64,
    pub c2:   f64,
    pub c3:   f64,
    pub c4:   f64,
    pub c5:   f64,
    pub c6:   f64,
    pub c13b: f64,
    
    // Potentiometers
    pub ra_volume1: f64,
    pub rc_volume1: f64,
    pub ra_treble:  f64,
    pub rc_treble:  f64,
    pub ra_bass:    f64,
    pub ra_mid:     f64,
    
    // State variables for capacitors (z-domain history)
    // [0] C1, [1] C2, [2] C3, [3] C4, [4] C5, [5] C6, [6] C13B,
    // [7] Cgk, [8] Cag, [9] Cak
    pub cap_z_state: Vec10,
    // pub cap_z_state: Vec7,
}

const VE: f64 = 405.0;
const R_VOLUME: f64 = 1e6;
const R_BASS: f64 = 250e3;
const R_MIDDLE: f64 = 10e3;
const R_TREBBLE: f64 = 150e3;

impl V1A {
    pub const DEFAULT: Self = Self {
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
        ra_bass: R_BASS * (0.25 * 0.25),
        ra_mid: R_MIDDLE * (0.33 * 0.33),
        cap_z_state: vecf64!(),
    };

    pub const fn new() -> Self {
        Self::DEFAULT
    }

    #[inline(always)]
    pub fn set_volume1(&mut self, volume: f64) {
        let val = volume.powi(2);
        self.ra_volume1 = R_VOLUME * (1.0 - val);
        self.rc_volume1 = R_VOLUME * val;
    }

    #[inline(always)]
    pub fn set_bass(&mut self, bass: f64) {
        self.ra_bass = R_BASS * bass.powi(2);
    }

    #[inline(always)]
    pub fn set_middle(&mut self, middle: f64) {
        self.ra_mid = R_MIDDLE * middle.powi(2);
    }

    #[inline(always)]
    pub fn set_treble(&mut self, treble: f64) {
        let val = treble.powi(2);
        self.ra_treble = R_TREBBLE * (1.0 - val);
        self.rc_treble = R_TREBBLE * val;
    }
}

impl ToneStack<NS, VS, M, LEN> for V1A {
    const INIT: Self = Self::DEFAULT;

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaSolver<NS, VS, M, LEN>) {
        // Stamp the input signal source
        mna.stamp_voltage_source_a(V_N019, GND, 0);

        // Stamp all resistors, as they only change when a pot moves.
        // The power supply contribution is also linear.
        mna.stamp_resistor_linear(V_N004, GND, self.r4);
        mna.b_linear[V_N004 as usize] += VE / self.r4;
        mna.stamp_resistor_linear(V_N033, GND, self.r2);
        mna.stamp_resistor_linear(V_N019, GND, self.r1);
        mna.stamp_resistor_linear(V_N004, V_N015, self.r5);
        mna.stamp_resistor_linear(V_N008, V_N007, self.r5a);
        mna.stamp_resistor_linear(V_N020, V_N008, self.ra_volume1);
        mna.stamp_resistor_linear(GND, V_N020, self.rc_volume1);
        mna.stamp_resistor_linear(V_N005, V_N007, self.ra_treble);
        mna.stamp_resistor_linear(V_N007, V_N016, self.rc_treble);
        mna.stamp_resistor_linear(V_N016, V_N028, self.ra_bass);
        mna.stamp_resistor_linear(V_N028, GND, self.ra_mid);

        // Stamp the constant, linear part of the capacitors
        mna.stamp_capacitor_a(V_N033, GND, self.c1);
        mna.stamp_capacitor_a(V_N033, GND, self.c2);
        mna.stamp_capacitor_a(V_N028, V_N015, self.c3);
        mna.stamp_capacitor_a(V_N016, V_N015, self.c4);
        mna.stamp_capacitor_a(V_N005, V_N004, self.c5);
        mna.stamp_capacitor_a(V_N005, V_N004, self.c6);
        mna.stamp_capacitor_a(V_N020, V_N008, self.c13b);

        // Stamp the constant, linear part of the triode parasitic capacitances
        mna.stamp_capacitor_a(V_N019, V_N033, Triode::CGK); // Cgk: grid-cathode
        mna.stamp_capacitor_a(V_N004, V_N019, Triode::CAG); // Cag: plate-grid
        mna.stamp_capacitor_a(V_N004, V_N033, Triode::CAK); // Cak: plate-cathode
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaSolver<NS, VS, M, LEN>, v_in: f64) {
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
    fn stamp_non_linear(&self, x: &VecF64<M>, mna: &mut MnaSolver<NS, VS, M, LEN>, mode: StampMode) {
        let v_p = x[V_N004];
        let v_g = x[V_N019];
        let v_c = x[V_N033];

        let ts = Triode::calulate(v_p - v_c, v_g - v_c);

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
    fn process(&mut self, mna: &mut MnaSolver<NS, VS, M, LEN>, v_in: f64) -> f64 {
        self.solve(mna, v_in);

        mna.update_capacitor_state(mna.x[V_N033], 0.0,           self.c1,   &mut self.cap_z_state[0]);
        mna.update_capacitor_state(mna.x[V_N033], 0.0,           self.c2,   &mut self.cap_z_state[1]);
        mna.update_capacitor_state(mna.x[V_N028], mna.x[V_N015], self.c3,   &mut self.cap_z_state[2]);
        mna.update_capacitor_state(mna.x[V_N016], mna.x[V_N015], self.c4,   &mut self.cap_z_state[3]);
        mna.update_capacitor_state(mna.x[V_N005], mna.x[V_N004], self.c5,   &mut self.cap_z_state[4]);
        mna.update_capacitor_state(mna.x[V_N005], mna.x[V_N004], self.c6,   &mut self.cap_z_state[5]);
        mna.update_capacitor_state(mna.x[V_N020], mna.x[V_N008], self.c13b, &mut self.cap_z_state[6]);

        // Update history state for triode parasitic capacitances
        mna.update_capacitor_state(mna.x[V_N019], mna.x[V_N033], Triode::CGK, &mut self.cap_z_state[7]); // Cgk
        mna.update_capacitor_state(mna.x[V_N004], mna.x[V_N019], Triode::CAG, &mut self.cap_z_state[8]); // Cag
        mna.update_capacitor_state(mna.x[V_N004], mna.x[V_N033], Triode::CAK, &mut self.cap_z_state[9]); // Cak

        mna.x[V_N020]
    }
}
