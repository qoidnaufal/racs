use components::triode::*;
use math::vector::VecF;
use math::vecf;
use mna::block::*;
use mna::state::*;

use crate::VE;

const V_N019: usize = 0;
const V_N033: usize = 1;
const V_N004: usize = 2;
const V_N003: usize = 3;
const V_N010: usize = 4;

const NS: usize = 5;
const VS: usize = 2;
const M: usize = NS + VS;
const LEN: usize = M * M;

mna::sub_circuit!(V1AStage, V1A, 5, 2);
math::create_vec!(VecF5 => [f64; 5]);

pub struct V1A {
    pub r1: f64,
    pub r2: f64,
    pub r3: f64,
    pub r4: f64,
    pub r_bass_shift: f64,

    pub c1: f64,
    pub c2: f64,

    pub cap_z_state: VecF5,
    pub triode: TriodeModel,
}

impl V1A {
    #[inline(always)]
    pub fn bass_shift(&mut self, active: bool) {
        if active {
            self.r_bass_shift = 1.0;
        } else {
            self.r_bass_shift = 1e12;
        }
    }
}

impl Block<NS, VS, M, LEN> for V1A {
    const INIT: Self = Self {
        r1: 1e6,
        r2: 1.5e3,
        r3: 15e3,
        r4: 150e3,
        r_bass_shift: 1e12,
        c1: 0.47e-6,
        // c2: 22e-6,
        c2: 15e-6,
        cap_z_state: vecf!(),
        triode: TriodeModel::Ehx,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
        mna.stamp_voltage_source_a(V_N019, GND, 0);
        mna.stamp_voltage_source_a(V_N003, GND, 1);

        mna.stamp_resistor_linear(V_N019, GND, self.r1);
        mna.stamp_resistor_linear(V_N033, GND, self.r2);
        mna.stamp_resistor_linear(V_N010, GND, self.r3);
        mna.stamp_resistor_linear(V_N004, V_N003, self.r4);
        mna.stamp_resistor_linear(V_N010, GND, self.r_bass_shift);

        mna.stamp_capacitor_a(V_N033, GND, self.c1);
        mna.stamp_capacitor_a(V_N033, V_N010, self.c2);

        mna.stamp_capacitor_a(V_N019, V_N033, Triode::CGK);
        mna.stamp_capacitor_a(V_N004, V_N019, Triode::CAG);
        mna.stamp_capacitor_a(V_N004, V_N033, Triode::CAK);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_voltage_source_b(1, VE);

        mna.stamp_capacitor_b(V_N033, GND, self.cap_z_state[0]);
        mna.stamp_capacitor_b(V_N033, V_N010, self.cap_z_state[1]);

        mna.stamp_capacitor_b(V_N019, V_N033, self.cap_z_state[2]);
        mna.stamp_capacitor_b(V_N004, V_N019, self.cap_z_state[3]);
        mna.stamp_capacitor_b(V_N004, V_N033, self.cap_z_state[4]);
    }

    #[inline(always)]
    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
        let v_p = x[V_N004];
        let v_g = x[V_N019];
        let v_k = x[V_N033];

        let ts = Triode::calculate(v_p - v_k, v_g - v_k, self.triode);

        let i_p_lin = ts.ip - ts.g_plate * (v_p - v_k) - ts.g_trans * (v_g - v_k);
        mna.stamp_current_source(V_N004, V_N033, i_p_lin);

        let i_g_lin = ts.ig - ts.g_grid * (v_g - v_k);
        mna.stamp_current_source(V_N019, V_N033, i_g_lin);

        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(V_N004, V_N033, ts.g_plate);
            mna.stamp_conductance(V_N019, V_N033, ts.g_grid);

            mna.a[V_N004 * M + V_N019] += ts.g_trans;
            mna.a[V_N004 * M + V_N033] -= ts.g_trans;

            mna.a[V_N033 * M + V_N019] -= ts.g_trans;
            mna.a[V_N033 * M + V_N033] += ts.g_trans;
        }
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) -> f64 {
        mna.solve(self, v_in);

        mna.update_capacitor_state(mna.x[V_N033], 0.0, self.c1, &mut self.cap_z_state[0]);
        mna.update_capacitor_state(mna.x[V_N033], mna.x[V_N010], self.c2, &mut self.cap_z_state[1]);

        mna.update_capacitor_state(mna.x[V_N019], mna.x[V_N033], Triode::CGK, &mut self.cap_z_state[2]);
        mna.update_capacitor_state(mna.x[V_N004], mna.x[V_N019], Triode::CAG, &mut self.cap_z_state[3]);
        mna.update_capacitor_state(mna.x[V_N004], mna.x[V_N033], Triode::CAK, &mut self.cap_z_state[4]);

        mna.x[V_N004]
    }
}
