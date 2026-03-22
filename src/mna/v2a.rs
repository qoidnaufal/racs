use crate::triode::*;
use crate::vector::VecF;

use super::tonestack::*;
use super::state::*;

const V_N012: usize = 0; // V2A Plate
const V_N023: usize = 1; // V2A Grid (Input)
const V_N031: usize = 2; // V2A Cathode
const V_N006: usize = 3; // Power Supply Node
const V_N013: usize = 4; // Intermediate coupling node
const V_N014: usize = 5; // Final Output node (Master Volume wiper)

const NS: usize = 6;
const VS: usize = 2;
const M: usize = NS + VS;
const LEN: usize = M * M;

crate::sub_circuit!(V2AStage, V2A, 6, 2);
crate::create_vec!(Vec6 => [f64; 6]);

const VC2: f64 = 410.0;
// const R_MASTER: f64 = 100e3;
const R_MASTER: f64 = 1e6;

pub struct V2A {
    pub r19: f64,
    pub r104: f64,
    pub r106: f64,

    pub c12: f64,
    pub c15: f64,
    pub c16: f64,

    pub ra_master: f64,
    pub rc_master: f64, // why this one is not used?

    // State variables for capacitors (z-domain history)
    // [0] c15  cathode bypass   V_N031 - GND
    // [1] c16  cathode bypass   V_N031 - GND
    // [2] c12  plate coupling   V_N013 - V_N012
    // [3] Cgk  grid(V_N023)  - cathode(V_N031)
    // [4] Cag  plate(V_N012) - grid(V_N023)
    // [5] Cak  plate(V_N012) - cathode(V_N031)
    pub cap_z_state: Vec6,
    pub triode_model: TriodeModel,
}

impl V2A {
    #[inline(always)]
    pub fn set_master(&mut self, val: f64) {
        let p = val.powi(2);
        let master = R_MASTER * p;
        self.ra_master = master.max(1e-3);
    }
}

impl Block<NS, VS, M, LEN> for V2A {
    const INIT: Self = Self {
        r19: 120e3,
        r104: 1e3,
        r106: 15e3,
        c12: 0.047e-6,
        c15: 15e-6,
        c16: 0.47e-6,
        ra_master: R_MASTER * (0.5 * 0.5),
        rc_master: R_MASTER,
        cap_z_state: crate::vecf!(),
        triode_model: TriodeModel::Rsd1,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
        // --- Stamp static parts of Voltage Sources into A_linear ---
        mna.stamp_voltage_source_a(V_N023, GND, 0); // inputVoltage
        mna.stamp_voltage_source_a(V_N006, GND, 1); // VC2

        // --- Stamp all Resistors ---
        mna.stamp_resistor_linear(V_N012, V_N006, self.r19);
        mna.stamp_resistor_linear(V_N031, GND, self.r104);
        mna.stamp_resistor_linear(V_N013, V_N014, self.r106);
        mna.stamp_resistor_linear(V_N014, GND, self.ra_master); // Includes the master volume pot

        // --- Stamp static (conductance) part of Capacitors ---
        mna.stamp_capacitor_a(V_N031, GND, self.c15);
        mna.stamp_capacitor_a(V_N031, GND, self.c16);
        mna.stamp_capacitor_a(V_N013, V_N012, self.c12);

        // Triode parasitic capacitances: plate=V_N012, grid=V_N023, cathode=V_N031
        mna.stamp_capacitor_a(V_N023, V_N031, Triode::CGK);
        mna.stamp_capacitor_a(V_N012, V_N023, Triode::CAG);
        mna.stamp_capacitor_a(V_N012, V_N031, Triode::CAK);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) {
        // Set the dynamic input voltage value in the b vector
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_voltage_source_b(1, VC2);

        // Stamp the dynamic history currents of the capacitors
        mna.stamp_capacitor_b(V_N031, GND, self.cap_z_state[0]);
        mna.stamp_capacitor_b(V_N031, GND, self.cap_z_state[1]);
        mna.stamp_capacitor_b(V_N013, V_N012, self.cap_z_state[2]);

        // Triode parasitic history currents
        mna.stamp_capacitor_b(V_N023, V_N031, self.cap_z_state[3]);
        mna.stamp_capacitor_b(V_N012, V_N023, self.cap_z_state[4]);
        mna.stamp_capacitor_b(V_N012, V_N031, self.cap_z_state[5]);
    }

    #[inline(always)]
    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
        // XV2A: Plate=N012, Grid=N023, Cathode=N031
        let v_p = x[V_N012];
        let v_g = x[V_N023];
        let v_c = x[V_N031];
        let ts = Triode::calculate(v_p - v_c, v_g - v_c, self.triode_model);

        let i_p_lin = ts.ip - ts.g_p * (v_p - v_c) - ts.g_g * (v_g - v_c);
        mna.stamp_current_source(V_N012, V_N031, i_p_lin);
        let i_g_lin = ts.ig - ts.g_ig * (v_g - v_c);
        mna.stamp_current_source(V_N023, V_N031, i_g_lin);

        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(V_N012, V_N031, ts.g_p);
            mna.stamp_conductance(V_N023, V_N031, ts.g_ig);
            mna.a[V_N012][V_N023] += ts.g_g;
            mna.a[V_N012][V_N031] -= ts.g_g;
            mna.a[V_N031][V_N023] -= ts.g_g;
            mna.a[V_N031][V_N031] += ts.g_g;
        }
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) -> f64 {
        mna.solve(self, v_in);

        mna.update_capacitor_state(mna.x[V_N031], 0.0, self.c15, &mut self.cap_z_state[0]);
        mna.update_capacitor_state(mna.x[V_N031], 0.0, self.c16, &mut self.cap_z_state[1]);
        mna.update_capacitor_state(mna.x[V_N013], mna.x[V_N012], self.c12, &mut self.cap_z_state[2]);

        // Triode parasitic capacitance state updates
        mna.update_capacitor_state(mna.x[V_N023], mna.x[V_N031], Triode::CGK, &mut self.cap_z_state[3]);
        mna.update_capacitor_state(mna.x[V_N012], mna.x[V_N023], Triode::CAG, &mut self.cap_z_state[4]);
        mna.update_capacitor_state(mna.x[V_N012], mna.x[V_N031], Triode::CAK, &mut self.cap_z_state[5]);

        // Final output is the voltage at the master volume wiper
        mna.x[V_N014]
    }
}
