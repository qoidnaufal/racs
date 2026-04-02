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

const NS: usize = 5;
const VS: usize = 2;
const M: usize = NS + VS;
const LEN: usize = M * M;

math::create_vec!(VecF5 => [f64; 5]);
mna::sub_circuit!(V1BStage, V1B, 5, 2);

pub struct V1B {
    pub r7: f64,
    pub r8: f64,
    pub r9: f64,
    pub c7: f64,
    pub c13: f64,
    pub cap_z_state: VecF5,
    pub triode: TriodeModel,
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
        triode: TriodeModel::Ehx,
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
    }

    #[inline(always)]
    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
        let v_p = x[V_N009];
        let v_g = x[V_N020];
        let v_k = x[V_N027];
        let ts = Triode::calculate(v_p - v_k, v_g - v_k, self.triode);

        let i_p_lin = ts.ip - ts.g_plate * (v_p - v_k) - ts.g_trans * (v_g - v_k);
        mna.stamp_current_source(V_N009, V_N027, i_p_lin);

        let i_g_lin = ts.ig - ts.g_grid * (v_g - v_k);
        mna.stamp_current_source(V_N020, V_N027, i_g_lin);

        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(V_N009, V_N027, ts.g_plate);
            mna.stamp_conductance(V_N020, V_N027, ts.g_grid);

            mna.a[V_N009 * M + V_N020] += ts.g_trans;
            mna.a[V_N009 * M + V_N027] -= ts.g_trans;

            mna.a[V_N027 * M + V_N020] -= ts.g_trans;
            mna.a[V_N027 * M + V_N027] += ts.g_trans;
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
        mna.x[V_N001]
    }
}
