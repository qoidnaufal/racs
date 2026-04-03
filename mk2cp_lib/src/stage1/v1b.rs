use components::triode::*;
use math::vector::VecF;
use math::vecf;
use mna::block::*;
use mna::state::*;

use crate::VE;

const V_N020: usize = 0;
const V_N009: usize = 1;
const V_N027: usize = 2;
const V_N001: usize = 3;
const V_N003: usize = 4;

// const NS: usize = 5;
// const VS: usize = 2;
// const M: usize = NS + VS;
// const LEN: usize = M * M;

// math::create_vec!(CapZState => [f64; 5]);
// mna::sub_circuit!(V1BStage, V1B, 5, 2);

// ================================================================
// New: rhythm path
// ================================================================

const V_N002: usize = 5;

const NS: usize = 6;
const VS: usize = 2;
const M: usize = NS + VS;
const LEN: usize = M * M;

math::create_vec!(CapZState => [f64; 7]);
mna::sub_circuit!(V1BStage, V1B, 6, 2);

pub struct V1B {
    pub r7: f64,
    pub r8: f64,
    pub r9: f64,
    pub c7: f64,
    pub c13: f64,
    pub cap_z_state: CapZState,
    pub triode_v1b: TriodeModel,
    pub r10: f64,
    pub r11: f64,

    // ============================
    // New: rhythm path
    // ============================

    pub c10: f64,
    pub c11: f64,
}

impl Block<NS, VS, M, LEN> for V1B {
    const INIT: Self = Self {
        r7: 1.5e3,
        r8: 100e3,
        r9: 100e3,
        // c7: 0.1e-6,
        // c13: 22e-6,
        c7: 0.047e-6,
        c13: 15e-6,
        cap_z_state: vecf!(),
        triode_v1b: TriodeModel::Ehx,

        // ============================
        // New: rhythm path
        // ============================

        r10: 3.3e6,
        r11: 680e3,
        c10: 10e-12,
        c11: 47e-12,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
        mna.stamp_voltage_source_a(V_N020, GND, 0);
        mna.stamp_voltage_source_a(V_N003, GND, 1);

        mna.stamp_resistor_linear(V_N027, GND, self.r7);
        mna.stamp_resistor_linear(V_N001, GND, self.r9);
        mna.stamp_resistor_linear(V_N003, V_N009, self.r8);

        mna.stamp_capacitor_a(V_N027, GND, self.c13);
        mna.stamp_capacitor_a(V_N009, V_N001, self.c7);

        mna.stamp_capacitor_a(V_N020, V_N027, Triode::CGK);
        mna.stamp_capacitor_a(V_N009, V_N020, Triode::CAG);
        mna.stamp_capacitor_a(V_N009, V_N027, Triode::CAK);

        // ================================================================
        // New: rhythm path
        // ================================================================

        mna.stamp_resistor_linear(V_N001, V_N002, self.r10);
        mna.stamp_resistor_linear(V_N002, GND, self.r11);
        mna.stamp_capacitor_a(V_N001, V_N002, self.c10);
        mna.stamp_capacitor_a(V_N002, GND, self.c11);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_voltage_source_b(1, VE);

        mna.stamp_capacitor_b(V_N027, GND, self.cap_z_state[0]);
        mna.stamp_capacitor_b(V_N009, V_N001, self.cap_z_state[1]);

        mna.stamp_capacitor_b(V_N020, V_N027, self.cap_z_state[2]);
        mna.stamp_capacitor_b(V_N009, V_N020, self.cap_z_state[3]);
        mna.stamp_capacitor_b(V_N009, V_N027, self.cap_z_state[4]);

        // ================================================================
        // New: rhythm path
        // ================================================================

        mna.stamp_capacitor_b(V_N001, V_N002, self.cap_z_state[5]);
        mna.stamp_capacitor_b(V_N002, GND, self.cap_z_state[6]);
    }

    #[inline(always)]
    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
        let v_p = x[V_N009];
        let v_g = x[V_N020];
        let v_k = x[V_N027];
        let ts = Triode::calculate(v_p - v_k, v_g - v_k, self.triode_v1b);

        let i_p_lin = ts.ip - ts.g_plate * (v_p - v_k) - ts.g_m * (v_g - v_k);
        mna.stamp_current_source(V_N009, V_N027, i_p_lin);

        let i_g_lin = ts.ig - ts.g_grid * (v_g - v_k);
        mna.stamp_current_source(V_N020, V_N027, i_g_lin);

        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(V_N009, V_N027, ts.g_plate);
            mna.stamp_conductance(V_N020, V_N027, ts.g_grid);
            mna.stamp_transconductance(V_N009, V_N020, V_N027, ts.g_m);
        }
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) -> f64 {
        mna.solve(self, v_in);

        mna.update_capacitor_state(mna.x[V_N027], 0.0, self.c13, &mut self.cap_z_state[0]);
        mna.update_capacitor_state(mna.x[V_N009], mna.x[V_N001], self.c7, &mut self.cap_z_state[1]);

        mna.update_capacitor_state(mna.x[V_N020], mna.x[V_N027], Triode::CGK, &mut self.cap_z_state[2]);
        mna.update_capacitor_state(mna.x[V_N009], mna.x[V_N020], Triode::CAG, &mut self.cap_z_state[3]);
        mna.update_capacitor_state(mna.x[V_N009], mna.x[V_N027], Triode::CAK, &mut self.cap_z_state[4]);

        // ================================================================
        // New: rhythm path
        // ================================================================
        mna.update_capacitor_state(mna.x[V_N001], mna.x[V_N002], self.c10, &mut self.cap_z_state[5]);
        mna.update_capacitor_state(mna.x[V_N002], 0.0, self.c11, &mut self.cap_z_state[6]);

        mna.x[V_N001]
    }
}
