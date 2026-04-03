use components::triode::*;
use math::vector::VecF;
use math::vecf;
use mna::block::*;
use mna::state::*;

use crate::VC;

const V_N001: usize = 0;
const V_N024: usize = 1;
const V_N029: usize = 2;
const V_N017: usize = 3;
const V_N035: usize = 4;
const V_N010: usize = 5;
const V_N018: usize = 6;
const V_N030: usize = 7;

// const NS: usize = 8;
// const VS: usize = 2;
// const M: usize = NS + VS;
// const LEN: usize = M * M;

// math::create_vec!(CapZState => [f64; 7]);
// mna::sub_circuit!(V3BStage, V3B, 8, 2);

// ================================================================
// New: rhythm path
// ================================================================

const V_N002: usize = 8;

const NS: usize = 9;
const VS: usize = 2;
const M: usize = NS + VS;
const LEN: usize = M * M;

math::create_vec!(CapZState => [f64; 9]);
mna::sub_circuit!(V3BStage, V3B, 9, 2);

pub struct V3B {
    pub r21: f64,
    pub r22: f64,
    pub r23: f64,
    pub r24: f64,
    pub r25: f64,
    pub r26: f64,

    pub rtop_gain: f64,
    pub rbot_gain: f64,

    pub c22: f64,
    pub c23: f64,
    pub c24: f64,
    pub c25: f64,

    pub cap_z_state: CapZState,

    pub triode: TriodeModel,

    // ============================
    // New: rhythm path
    // ============================

    pub r9: f64,
    pub r10: f64,
    pub r11: f64,
    pub c10: f64,
    pub c11: f64,
}

const R_GAIN: f64 = 1e6;

impl V3B {
    #[inline(always)]
    pub fn set_gain(&mut self, val: f64) {
        // let val = val * val;
        self.rtop_gain = R_GAIN * (1.0 - val);
        self.rbot_gain = R_GAIN * val;

        if self.rtop_gain < 1.0 { self.rtop_gain = 1.0 }
        if self.rbot_gain < 1.0 { self.rbot_gain = 1.0 }
    }
}

impl Block<NS, VS, M, LEN> for V3B {
    const INIT: Self = Self {
        r21: 680e3,
        r22: 475e3,
        r23: 1.5e3,
        r24: 68e3,
        r25: 270e3,
        r26: 82e3,

        rtop_gain: R_GAIN * (1.0 - 0.5),
        rbot_gain: R_GAIN * 0.5,
        c22: 120e-12,
        c23: 2.2e-6,
        c24: 1000e-12,
        c25: 0.022e-6,
        cap_z_state: vecf!(),
        triode: TriodeModel::Ehx,

        // ============================
        // New: rhythm path
        // ============================

        r9: 100e3,
        r10: 3.3e6,
        r11: 680e3,
        c10: 10e-12,
        c11: 47e-12,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
        mna.stamp_voltage_source_a(V_N001, GND, 0);
        mna.stamp_voltage_source_a(V_N010, GND, 1);

        mna.stamp_resistor_linear(V_N001, V_N024, self.r21);
        mna.stamp_resistor_linear(V_N010, V_N017, self.r26);
        mna.stamp_resistor_linear(V_N029, GND, self.r22);
        mna.stamp_resistor_linear(V_N035, GND, self.r23);
        mna.stamp_resistor_linear(V_N018, V_N030, self.r25);
        mna.stamp_resistor_linear(V_N030, GND, self.r24);

        mna.stamp_resistor_linear(V_N024, V_N029, self.rtop_gain);
        mna.stamp_resistor_linear(V_N029, GND, self.rbot_gain);

        mna.stamp_capacitor_a(V_N035, V_N029, self.c22);
        mna.stamp_capacitor_a(V_N035, GND, self.c23);
        mna.stamp_capacitor_a(V_N030, GND, self.c24);
        mna.stamp_capacitor_a(V_N017, V_N018, self.c25);

        mna.stamp_capacitor_a(V_N029, V_N035, Triode::CGK);
        mna.stamp_capacitor_a(V_N017, V_N029, Triode::CAG);
        mna.stamp_capacitor_a(V_N017, V_N035, Triode::CAK);

        // ================================================================
        // New: rhythm path
        // ================================================================

        mna.stamp_resistor_linear(V_N001, GND, self.r9);
        mna.stamp_resistor_linear(V_N001, V_N002, self.r10);
        mna.stamp_resistor_linear(V_N002, GND, self.r11);
        mna.stamp_capacitor_a(V_N001, V_N002, self.c10);
        mna.stamp_capacitor_a(V_N002, GND, self.c11);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_voltage_source_b(1, VC);

        mna.stamp_capacitor_b(V_N035, V_N029, self.cap_z_state[0]);
        mna.stamp_capacitor_b(V_N035, GND, self.cap_z_state[1]);
        mna.stamp_capacitor_b(V_N030, GND, self.cap_z_state[2]);
        mna.stamp_capacitor_b(V_N017, V_N018, self.cap_z_state[3]);

        mna.stamp_capacitor_b(V_N029, V_N035, self.cap_z_state[4]);
        mna.stamp_capacitor_b(V_N017, V_N029, self.cap_z_state[5]);
        mna.stamp_capacitor_b(V_N017, V_N035, self.cap_z_state[6]);

        // ================================================================
        // New: rhythm path
        // ================================================================

        mna.stamp_capacitor_b(V_N001, V_N002, self.cap_z_state[7]);
        mna.stamp_capacitor_b(V_N002, GND, self.cap_z_state[8]);
    }

    #[inline(always)]
    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
        let v_p = x[V_N017];
        let v_g = x[V_N029];
        let v_k = x[V_N035];
        let ts = Triode::calculate(v_p - v_k, v_g - v_k, self.triode);

        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(V_N017, V_N035, ts.g_plate);
            mna.stamp_conductance(V_N029, V_N035, ts.g_grid);
            mna.stamp_transconductance(V_N017, V_N029, V_N035, ts.g_m);
        }

        let i_p3b_lin = ts.ip
            - ts.g_plate * (v_p - v_k)
            - ts.g_m * (v_g - v_k);
        mna.stamp_current_source(V_N017, V_N035, i_p3b_lin);

        let i_g3b_lin = ts.ig - ts.g_grid * (v_g - v_k);
        mna.stamp_current_source(V_N029, V_N035, i_g3b_lin);
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) -> f64 {
        mna.solve(self, v_in);

        mna.update_capacitor_state(mna.x[V_N035], mna.x[V_N029], self.c22, &mut self.cap_z_state[0]);
        mna.update_capacitor_state(mna.x[V_N035], 0.0, self.c23, &mut self.cap_z_state[1]);
        mna.update_capacitor_state(mna.x[V_N030], 0.0, self.c24, &mut self.cap_z_state[2]);
        mna.update_capacitor_state(mna.x[V_N017], mna.x[V_N018], self.c25, &mut self.cap_z_state[3]);

        mna.update_capacitor_state(mna.x[V_N029], mna.x[V_N035], Triode::CGK, &mut self.cap_z_state[4]);
        mna.update_capacitor_state(mna.x[V_N017], mna.x[V_N029], Triode::CAG, &mut self.cap_z_state[5]);
        mna.update_capacitor_state(mna.x[V_N017], mna.x[V_N035], Triode::CAK, &mut self.cap_z_state[6]);

        // ================================================================
        // New: rhythm path
        // ================================================================

        mna.update_capacitor_state(mna.x[V_N001], mna.x[V_N002], self.c10, &mut self.cap_z_state[7]);
        mna.update_capacitor_state(mna.x[V_N002], 0.0, self.c11, &mut self.cap_z_state[8]);

        // this is the output for v4a,
        // the output from rhythm path (V_N002: 8) also
        // needs to be extracted separately
        // and add to v2a together with output from v4a
        mna.x[V_N030]
    }
}
