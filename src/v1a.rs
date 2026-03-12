use crate::mna::MNA;
use crate::unit::*;
use crate::vector::VecF64;
use crate::triode::Triode;
use crate::mna::StampMode;
use crate::tonestack::*;
use crate::{vecf64, GND};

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
const I_VIN : usize = 10;

crate::sub_circuit!(V1AStage, V1A, ns: 10, vs: 1);

pub struct V1A {
    pub r1:   Resistance,
    pub r2:   Resistance,
    pub r4:   Resistance,
    pub r5:   Resistance,
    pub r5a:  Resistance,

    pub c1:   Capacitance,
    pub c2:   Capacitance,
    pub c3:   Capacitance,
    pub c4:   Capacitance,
    pub c5:   Capacitance,
    pub c6:   Capacitance,
    pub c13b: Capacitance,
    
    // Potentiometers
    pub ra_volume1: Resistance,
    pub rc_volume1: Resistance,
    pub ra_treble:  Resistance,
    pub rc_treble:  Resistance,
    pub ra_bass:    Resistance,
    pub ra_mid:     Resistance,
    
    // State variables for capacitors (z-domain history)
    pub cap_z_state: VecF64<7>,
}

/// Ns: 10, Vs: 1, M: 11, PAD: 12
impl V1A {
    pub const VE: f64 = 405.0;
    pub const R_VOLUME: f64 = 1e6;
    pub const R_BASS: f64 = 250e3;
    pub const R_MIDDLE: f64 = 10e3;
    pub const R_TREBBLE: f64 = 150e3;

    pub const DEFAULT: Self = Self {
        r1: Resistance(1e6),
        r2: Resistance(1.5e3),
        r4: Resistance(150e3),
        r5: Resistance(100e3),
        r5a: Resistance(100e3),
        c1: Capacitance(0.47e-6),
        c2: Capacitance(22e-6),
        c3: Capacitance(0.047e-6),
        c4: Capacitance(0.1e-6),
        c5: Capacitance(250e-12),
        c6: Capacitance(750e-12),
        c13b: Capacitance(180e-12),
        ra_volume1: Resistance(Self::R_VOLUME * (1.0 - (0.75 * 0.75))),
        rc_volume1: Resistance(Self::R_VOLUME * (0.75 * 0.75)),
        ra_treble: Resistance(Self::R_TREBBLE * (1.0 - (0.8 * 0.8))),
        rc_treble: Resistance(Self::R_TREBBLE * (0.8 * 0.8)),
        ra_bass: Resistance(Self::R_BASS * (0.25 * 0.25)),
        ra_mid: Resistance(Self::R_MIDDLE * (0.33 * 0.33)),
        cap_z_state: vecf64!(),
    };

    pub const fn new() -> Self {
        Self::DEFAULT
    }

    pub fn set_volume1(&mut self, volume: f64) {
        let val = volume.powi(2);
        self.ra_volume1.set(Self::R_VOLUME * (1.0 - val));
        self.rc_volume1.set(Self::R_VOLUME * val);
    }

    pub fn set_bass(&mut self, bass: f64) {
        self.ra_bass.set(Self::R_BASS * bass.powi(2));
    }

    pub fn set_middle(&mut self, middle: f64) {
        self.ra_mid.set(Self::R_MIDDLE * middle.powi(2));
    }

    pub fn set_treble(&mut self, treble: f64) {
        let val = treble.powi(2);
        self.ra_treble.set(Self::R_TREBBLE * (1.0 - val));
        self.rc_treble.set(Self::R_TREBBLE * val);
    }
}

impl SubCircuit<10, 11, 12> for V1A {
    const INIT: Self = Self::DEFAULT;

    fn stamp_linear(&self, mna: &mut MNA<10, 11, 12>) {
        // Stamp the input signal source
        mna.stamp_voltage_source_a(V_N019, GND, 0);

        // Stamp all resistors, as they only change when a pot moves.
        // The power supply contribution is also linear.
        mna.stamp_resistor_linear(V_N004, GND, self.r4);
        mna.b_linear[V_N004 as usize] += Self::VE / self.r4.0;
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
    }

    fn stamp_dynamic(&self, mna: &mut MNA<10, 11, 12>, v_in: Voltage) {
        // Stamp the input signal source
        mna.stamp_voltage_source_b(0, v_in);

        // Stamp only the dynamic history current of the capacitors
        mna.stamp_capacitor_b(V_N033, GND, Capacitance(self.cap_z_state[0]));      // C1
        mna.stamp_capacitor_b(V_N033, GND, Capacitance(self.cap_z_state[1]));      // C2
        mna.stamp_capacitor_b(V_N028, V_N015, Capacitance(self.cap_z_state[2]));   // C3
        mna.stamp_capacitor_b(V_N016, V_N015, Capacitance(self.cap_z_state[3]));   // C4
        mna.stamp_capacitor_b(V_N005, V_N004, Capacitance(self.cap_z_state[4]));   // C5
        mna.stamp_capacitor_b(V_N005, V_N004, Capacitance(self.cap_z_state[5]));   // C6
        mna.stamp_capacitor_b(V_N020, V_N008, Capacitance(self.cap_z_state[6]));   // C13B
    }

    fn stamp_non_linear(&self, mna: &mut MNA<10, 11, 12>, mode: StampMode) {
        let v_p = mna.x[V_N004];
        let v_g = mna.x[V_N019];
        let v_c = mna.x[V_N033];

        // WARN: use Koren's model for now
        let ts = Triode::koren(Voltage(v_p - v_c), Voltage(v_g - v_c));

        let i_p_lin = ts.ip - ts.g_p * (v_p - v_c) - ts.g_g * (v_g - v_c);
        mna.stamp_current_source(V_N004, V_N033, Current(i_p_lin));

        let i_g_lin = ts.ig - ts.g_ig * (v_g - v_c);
        mna.stamp_current_source(V_N019, V_N033, Current(i_g_lin));

        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(V_N004, V_N033, Conductance(ts.g_p));
            mna.stamp_conductance(V_N019, V_N033, Conductance(ts.g_ig));

            mna.a[V_N004][V_N019] += ts.g_g;
            mna.a[V_N004][V_N033] -= ts.g_g;

            mna.a[V_N033][V_N019] -= ts.g_g;
            mna.a[V_N033][V_N033] += ts.g_g;
        }
    }

    fn process(&mut self, mna: &mut MNA<10, 11, 12>, v_in: f64) -> f64 {
        self.solve_non_linear_adaptive_line_search(mna, v_in);

        mna.update_capacitor_state(mna.x[V_N033], 0.0, self.c1, &mut self.cap_z_state[0]);
        mna.update_capacitor_state(mna.x[V_N033], 0.0, self.c2, &mut self.cap_z_state[1]);
        mna.update_capacitor_state(mna.x[V_N028], mna.x[V_N015], self.c3, &mut self.cap_z_state[2]);
        mna.update_capacitor_state(mna.x[V_N016], mna.x[V_N015], self.c4, &mut self.cap_z_state[3]);
        mna.update_capacitor_state(mna.x[V_N005], mna.x[V_N004], self.c5, &mut self.cap_z_state[4]);
        mna.update_capacitor_state(mna.x[V_N005], mna.x[V_N004], self.c6, &mut self.cap_z_state[5]);
        mna.update_capacitor_state(mna.x[V_N020], mna.x[V_N008], self.c13b, &mut self.cap_z_state[6]);

        mna.x[V_N020]
    }
}
