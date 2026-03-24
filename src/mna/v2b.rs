use crate::triode::{Triode, TriodeModel};
use crate::vector::VecF;

use super::state::{MnaState, StampMode, GND};
use super::tonestack::*;

const V_N002: usize = 0;     // V2B Grid (Input)
const V_N036: usize = 1;     // V2B Cathode
const V_N021: usize = 2;     // V2B Plate
const V_N006: usize = 3;     // Power Supply Node (VC2)
const V_P001: usize = 4;     // Output coupling intermediate node
const V_N022: usize = 5;     // Intermediate node in load network
const V_N032: usize = 6;     // New node in the final load
const V_N023: usize = 7;     // New final output node (V2A Grid)

const NS: usize = 8;
const VS: usize = 2;
const M: usize = NS + VS;
const LEN: usize = M * M;

const VC2: f64 = 410.0;

crate::sub_circuit!(V2BStage, V2B, 8, 2);
crate::create_vec!(Vec4 => [f64; 4]);

pub struct V2B {
    pub r12 : f64, pub r13 : f64,
    pub r16 : f64, pub r46 : f64, // ???
    pub r101: f64, pub r102: f64,
    pub r103: f64, pub r105: f64,

    pub ra_lead_master: f64, // needs to be stamped

    pub c9: f64,

    /// State variables for capacitors (z-domain history)
    /// [[0]] c9   plate coupling  V_P001 - V_N021
    /// [[1]] Cgk  grid(V_N002)  - cathode(V_N036)
    /// [[2]] Cag  plate(V_N021) - grid(V_N002)
    /// [[3]] Cak  plate(V_N021) - cathode(V_N036)
    pub cap_z_state: Vec4,
    pub lead_master: bool,
    pub triode_model: TriodeModel,
}

impl Block<NS, VS, M, LEN> for V2B {
    const INIT: Self = Self {
        r12: 2.2e3,
        r13: 100e3,
        r16: 1.5e3,
        r46: 47e3,
        r101: 4.7e3,
        r102: 150e3,
        r103: 47e3,
        r105: 47e3,
        ra_lead_master: 250e3,
        c9: 0.047e-6,
        cap_z_state: crate::vecf!(),
        lead_master: false,
        triode_model: TriodeModel::Rsd1,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
        mna.stamp_voltage_source_a(V_N002, GND, 0);
        mna.stamp_voltage_source_a(V_N006, GND, 1);

        mna.b_linear[NS + 1] = VC2;

        mna.stamp_resistor_linear(V_N021, V_N006, self.r13);
        mna.stamp_resistor_linear(V_N036, GND,    self.r16);
        mna.stamp_resistor_linear(V_N022, V_P001, self.r105);
        mna.stamp_resistor_linear(V_N022, GND,    self.r46);
        mna.stamp_resistor_linear(V_N022, V_N032, self.r102);
        mna.stamp_resistor_linear(V_N032, GND,    self.r101);
        mna.stamp_resistor_linear(V_N023, V_N032, self.r12);
        mna.stamp_resistor_linear(V_N023, GND,    self.r103);

        mna.stamp_capacitor_a(V_P001, V_N021, self.c9);

        
        // Triode parasitic capacitances: plate=V_N021, grid=V_N002, cathode=V_N036
        mna.stamp_capacitor_a(V_N002, V_N036, Triode::CGK);
        mna.stamp_capacitor_a(V_N021, V_N002, Triode::CAG);
        mna.stamp_capacitor_a(V_N021, V_N036, Triode::CAK);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_capacitor_b(V_P001, V_N021, self.cap_z_state[0]);

        // Triode parasitic history currents
        mna.stamp_capacitor_b(V_N002, V_N036, self.cap_z_state[1]); // Cgk
        mna.stamp_capacitor_b(V_N021, V_N002, self.cap_z_state[2]); // Cag
        mna.stamp_capacitor_b(V_N021, V_N036, self.cap_z_state[3]); // Cak
    }

    #[inline(always)]
    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
        let v_p = x[V_N021] - x[V_N036];
        let v_g = x[V_N002] - x[V_N036];
        let ts = Triode::calculate(v_p, v_g, self.triode_model);

        let i_p_lin = ts.ip - ts.g_p * v_p - ts.g_g * v_g;
        mna.stamp_current_source(V_N021, V_N036, i_p_lin);
        let i_g_lin = ts.ig - ts.g_ig * v_g;
        mna.stamp_current_source(V_N002, V_N036, i_g_lin);

        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(V_N021, V_N036, ts.g_p);
            mna.stamp_conductance(V_N002, V_N036, ts.g_ig);
            mna.a[V_N021][V_N002] += ts.g_g;
            mna.a[V_N021][V_N036] -= ts.g_g;
            mna.a[V_N036][V_N002] -= ts.g_g;
            mna.a[V_N036][V_N036] += ts.g_g;
        }
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) -> f64 {
        mna.solve(self, v_in);
        
        // Circuit capacitor state update
        mna.update_capacitor_state(mna.x[V_P001], mna.x[V_N021], self.c9, &mut self.cap_z_state[0]);

        // Triode parasitic capacitance state updates
        mna.update_capacitor_state(mna.x[V_N002], mna.x[V_N036], Triode::CGK, &mut self.cap_z_state[1]);
        mna.update_capacitor_state(mna.x[V_N021], mna.x[V_N002], Triode::CAG, &mut self.cap_z_state[2]);
        mna.update_capacitor_state(mna.x[V_N021], mna.x[V_N036], Triode::CAK, &mut self.cap_z_state[3]);

        mna.x[V_N023]
    }
}
