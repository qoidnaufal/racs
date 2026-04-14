use components::triode::*;
use math::vector::VecF;
use math::vecf;
use mna::block::*;
use mna::state::*;

use crate::VC;

const N013: usize = 0;
const N015: usize = 1;
const N016: usize = 2;
const N017: usize = 3;
const N018: usize = 4;
const N019: usize = 5;
const N020: usize = 6;
const N021: usize = 7;
const N022: usize = 8;
const N023: usize = 9;
const N024: usize = 10;
const N025: usize = 11;
const N026: usize = 12;
const N027: usize = 13;
// const N028: usize = 14;

const NS: usize = 14;
const VS: usize = 2;
const M: usize = NS + VS;
const LEN: usize = M * M;

math::create_vec!(CapZState => [f64; 17]);
// math::create_vec!(CapZState => [f64; 10]);
mna::sub_circuit!(Stage2, V3BV4A, NS, VS);

pub struct V3BV4A {
    // ============================
    // Rhythm path
    // ============================

    pub r9: f64,
    pub r10: f64,
    pub r11: f64,

    pub c7: f64,
    pub c10: f64,
    pub c11: f64,

    // ============================
    // Lead path
    // ============================

    pub r21: f64,
    pub r22: f64,
    pub r23: f64,
    pub r24: f64,
    pub r25: f64,
    pub r26: f64,
    pub r27: f64,
    pub r29: f64,
    pub r30: f64,
    pub r31: f64,
    pub r32: f64,

    pub rtop_gain: f64,
    pub rbot_gain: f64,

    // pub c21: f64,
    pub c22: f64,
    pub c23: f64,
    pub c24: f64,
    pub c25: f64,
    pub c29: f64,
    pub c30: f64,
    pub c31: f64,
    pub c32: f64,

    pub cap_z_state: CapZState,

    pub v3b: TriodeModel,
    pub v4a: TriodeModel,
}

impl V3BV4A {
    #[inline(always)]
    pub fn set_gain(&mut self, val: f64) {
        // let val = val * val;
        self.rtop_gain = R_GAIN * (1.0 - val);
        self.rbot_gain = R_GAIN * val;

        if self.rtop_gain < 1.0 { self.rtop_gain = 1.0 }
        if self.rbot_gain < 1.0 { self.rbot_gain = 1.0 }
    }

    #[inline(always)]
    pub fn bright_lead(&mut self, active: bool) {
        if active {
            self.r29 = 1e-3;
        } else {
            self.r29 = 15e3;
        }
    }
}

const R_GAIN: f64 = 1e6;

impl Block<NS, VS, M, LEN> for V3BV4A {
    const INIT: Self = Self {
        // ============================
        // Rhythm path
        // ============================
        r9: 100e3,
        r10: 3.3e6,
        r11: 680e3,

        c7: 0.1e-6,
        c10: 20e-12,
        c11: 47e-12,

        // ============================
        // Lead path
        // ============================
        r21: 680e3,
        r22: 475e3,
        r23: 1.5e3,
        r24: 68e3,
        r25: 270e3,
        r26: 82e3,
        r27: 274e3,
        r29: 1e-3, // inactive
        r30: 3.3e3,
        r31: 220e3,
        r32: 100e3,

        rtop_gain: R_GAIN * (1.0 - (0.5 * 0.5)),
        rbot_gain: R_GAIN * (0.5 * 0.5),

        // rtop_gain: R_GAIN * (1.0 - 0.5),
        // rbot_gain: R_GAIN * 0.5,

        // c21: 0.02e-6,
        c22: 120e-12,
        c23: 2.2e-6,
        c24: 1000e-12,
        c25: 0.022e-6,
        c29: 0.22e-6,
        c30: 0.047e-6,
        c31: 250e-12,
        c32: 500e-12,

        cap_z_state: vecf!(),
        v3b: TriodeModel::Rsd1,
        v4a: TriodeModel::Rsd1,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
        mna.stamp_voltage_source_a(N013, GND, 0);
        mna.stamp_voltage_source_a(N027, GND, 1);
        // mna.b_linear[NS + 1] = VC;

        // ================================================================
        // Rhythm path
        // ================================================================

        mna.stamp_resistor_linear(N015, GND, self.r9);
        mna.stamp_resistor_linear(N015, N026, self.r10);
        mna.stamp_resistor_linear(N026, GND, self.r11);

        mna.stamp_capacitor_a(N013, N015, self.c7);
        mna.stamp_capacitor_a(N015, N026, self.c10);
        mna.stamp_capacitor_a(N026, GND, self.c11);

        // ================================================================
        // Lead path
        // ================================================================

        mna.stamp_resistor_linear(N015, N016, self.r21);
        mna.stamp_resistor_linear(N017, GND, self.r22);
        mna.stamp_resistor_linear(N018, GND, self.r23);
        mna.stamp_resistor_linear(N021, GND, self.r24);
        mna.stamp_resistor_linear(N020, N021, self.r25);
        mna.stamp_resistor_linear(N027, N019, self.r26);
        mna.stamp_resistor_linear(N027, N023, self.r27);
        mna.stamp_resistor_linear(N024, GND, self.r29);
        mna.stamp_resistor_linear(N022, GND, self.r30);
        mna.stamp_resistor_linear(N025, N026, self.r31);
        mna.stamp_resistor_linear(N026, GND, self.r32);

        mna.stamp_resistor_linear(N016, N017, self.rtop_gain);
        mna.stamp_resistor_linear(N017, GND, self.rbot_gain);

        // mna.stamp_capacitor_a(N015, N028, self.c21);
        mna.stamp_capacitor_a(N017, N018, self.c22);
        mna.stamp_capacitor_a(N018, GND, self.c23);
        mna.stamp_capacitor_a(N021, GND, self.c24);
        mna.stamp_capacitor_a(N019, N020, self.c25);
        mna.stamp_capacitor_a(N022, N024, self.c29);
        mna.stamp_capacitor_a(N023, N025, self.c30);
        mna.stamp_capacitor_a(N025, N026, self.c31);
        mna.stamp_capacitor_a(N026, GND, self.c32);

        mna.stamp_capacitor_a(N017, N018, CGK);
        mna.stamp_capacitor_a(N019, N017, CAG);
        mna.stamp_capacitor_a(N019, N018, CAK);

        mna.stamp_capacitor_a(N021, N022, CGK);
        mna.stamp_capacitor_a(N023, N021, CAG);
        mna.stamp_capacitor_a(N023, N022, CAK);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_voltage_source_b(1, VC);

        // ================================================================
        // Rhythm path
        // ================================================================

        mna.stamp_capacitor_b(N013, N015, self.cap_z_state[0]); // self.c7
        mna.stamp_capacitor_b(N015, N026, self.cap_z_state[1]); // self.c10
        mna.stamp_capacitor_b(N026, GND, self.cap_z_state[2]);  // self.c11

        // ================================================================
        // Lead path
        // ================================================================

        // mna.stamp_capacitor_b(N015, N028, self.cap_z_state[3]); // self.c21
        mna.stamp_capacitor_b(N017, N018, self.cap_z_state[3]); // self.c22
        mna.stamp_capacitor_b(N018, GND, self.cap_z_state[4]);  // self.c23
        mna.stamp_capacitor_b(N021, GND, self.cap_z_state[5]);  // self.c24
        mna.stamp_capacitor_b(N019, N020, self.cap_z_state[6]); // self.c25
        mna.stamp_capacitor_b(N022, N024, self.cap_z_state[7]); // self.c29
        mna.stamp_capacitor_b(N023, N025, self.cap_z_state[8]); // self.c30
        mna.stamp_capacitor_b(N025, N026, self.cap_z_state[9]); // self.c31
        mna.stamp_capacitor_b(N026, GND, self.cap_z_state[10]); // self.c32

        mna.stamp_capacitor_b(N017, N018, self.cap_z_state[11]); // Triode::CGK
        mna.stamp_capacitor_b(N019, N017, self.cap_z_state[12]); // Triode::CAG
        mna.stamp_capacitor_b(N019, N018, self.cap_z_state[13]); // Triode::CAK

        mna.stamp_capacitor_b(N021, N022, self.cap_z_state[14]); // Triode::CGK
        mna.stamp_capacitor_b(N023, N021, self.cap_z_state[15]); // Triode::CAG
        mna.stamp_capacitor_b(N023, N022, self.cap_z_state[16]); // Triode::CAK
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
        let v_p = x[N019];
        let v_g = x[N017];
        let v_k = x[N018];

        let v_p_4a = x[N023];
        let v_g_4a = x[N021];
        let v_k_4a = x[N022];

        let SimdState {
            ig,
            ip,
            g_grid,
            g_plate,
            g_m,
        } = Triode::calc_simd_2(
            self.v3b,
            self.v4a,
            [v_p - v_k, v_p_4a - v_k_4a],
            [v_g - v_k, v_g_4a - v_k_4a],
        );

        let i_p3b_lin = ip[0] - g_plate[0] * (v_p - v_k) - g_m[0] * (v_g - v_k);
        let i_g3b_lin = ig[0] - g_grid[0] * (v_g - v_k);
        let i_p4a_lin = ip[1] - g_plate[1] * (v_p_4a - v_k_4a) - g_m[1] * (v_g_4a - v_k_4a);
        let i_g4a_lin = ig[1] - g_grid[1] * (v_g_4a - v_k_4a);

        mna.stamp_current_source(N019, N018, i_p3b_lin);
        mna.stamp_current_source(N017, N018, i_g3b_lin);
        mna.stamp_current_source(N023, N022, i_p4a_lin);
        mna.stamp_current_source(N021, N022, i_g4a_lin);

        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(N019, N018, g_plate[0]);
            mna.stamp_conductance(N017, N018, g_grid[0]);
            mna.stamp_transconductance(N019, N017, N018, g_m[0]);

            mna.stamp_conductance(N023, N022, g_plate[1]);
            mna.stamp_conductance(N021, N022, g_grid[1]);
            mna.stamp_transconductance(N023, N021, N022, g_m[1]);
        }
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
        let v_p = x[N019];
        let v_g = x[N017];
        let v_k = x[N018];

        let v_p_4a = x[N023];
        let v_g_4a = x[N021];
        let v_k_4a = x[N022];

        let ts = self.v3b.calc(v_p - v_k, v_g - v_k);
        let ts_4a = self.v4a.calc(v_p_4a - v_k_4a, v_g_4a - v_k_4a);

        let i_p3b_lin = ts.ip - ts.g_plate * (v_p - v_k) - ts.g_m * (v_g - v_k);
        let i_g3b_lin = ts.ig - ts.g_grid * (v_g - v_k);
        let i_p4a_lin = ts_4a.ip - ts_4a.g_plate * (v_p_4a - v_k_4a) - ts_4a.g_m * (v_g_4a - v_k_4a);
        let i_g4a_lin = ts_4a.ig - ts_4a.g_grid * (v_g_4a - v_k_4a);

        mna.stamp_current_source(N019, N018, i_p3b_lin);
        mna.stamp_current_source(N017, N018, i_g3b_lin);
        mna.stamp_current_source(N023, N022, i_p4a_lin);
        mna.stamp_current_source(N021, N022, i_g4a_lin);

        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(N019, N018, ts.g_plate);
            mna.stamp_conductance(N017, N018, ts.g_grid);
            mna.stamp_transconductance(N019, N017, N018, ts.g_m);

            mna.stamp_conductance(N023, N022, ts_4a.g_plate);
            mna.stamp_conductance(N021, N022, ts_4a.g_grid);
            mna.stamp_transconductance(N023, N021, N022, ts_4a.g_m);
        }
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) -> f64 {
        mna.solve(self, v_in);

        // ================================================================
        // Rhythm path
        // ================================================================

        mna.update_capacitor_state(mna.x[N013], mna.x[N015], self.c7, &mut self.cap_z_state[0]);
        mna.update_capacitor_state(mna.x[N015], mna.x[N026], self.c10, &mut self.cap_z_state[1]);
        mna.update_capacitor_state(mna.x[N026], 0.0, self.c11, &mut self.cap_z_state[2]);

        // ================================================================
        // Lead path
        // ================================================================

        // mna.update_capacitor_state(mna.x[N015], mna.x[N028], self.c21, &mut self.cap_z_state[3]);
        mna.update_capacitor_state(mna.x[N017], mna.x[N018], self.c22, &mut self.cap_z_state[3]);
        mna.update_capacitor_state(mna.x[N018], 0.0, self.c23, &mut self.cap_z_state[4]);
        mna.update_capacitor_state(mna.x[N021], 0.0, self.c24, &mut self.cap_z_state[5]);
        mna.update_capacitor_state(mna.x[N019], mna.x[N020], self.c25, &mut self.cap_z_state[6]);
        mna.update_capacitor_state(mna.x[N022], mna.x[N024], self.c29, &mut self.cap_z_state[7]);
        mna.update_capacitor_state(mna.x[N023], mna.x[N025], self.c30, &mut self.cap_z_state[8]);
        mna.update_capacitor_state(mna.x[N025], mna.x[N026], self.c31, &mut self.cap_z_state[9]);
        mna.update_capacitor_state(mna.x[N026], 0.0, self.c32, &mut self.cap_z_state[10]);

        mna.update_capacitor_state(mna.x[N017], mna.x[N018], CGK, &mut self.cap_z_state[11]);
        mna.update_capacitor_state(mna.x[N019], mna.x[N017], CAG, &mut self.cap_z_state[12]);
        mna.update_capacitor_state(mna.x[N019], mna.x[N018], CAK, &mut self.cap_z_state[13]);

        mna.update_capacitor_state(mna.x[N021], mna.x[N022], CGK, &mut self.cap_z_state[14]);
        mna.update_capacitor_state(mna.x[N023], mna.x[N021], CAG, &mut self.cap_z_state[15]);
        mna.update_capacitor_state(mna.x[N023], mna.x[N022], CAK, &mut self.cap_z_state[16]);

        mna.x[N026]
    }
}
