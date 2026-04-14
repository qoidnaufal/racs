use math::{vecf, create_vec, vector::VecF};
use mna::{block::*, state::*, sub_circuit};
use components::triode::*;

use crate::{VE, VC};

const N011: usize = 0;
const N012: usize = 1;
const N013: usize = 2;
const N014: usize = 3;
const N015: usize = 4;
const N016: usize = 5;
const N017: usize = 6;
const N018: usize = 7;
const N019: usize = 8;
const N026: usize = 9;
const N027: usize = 10;
const N028: usize = 11;

const NS: usize = 12;
const VS: usize = 3;
const M: usize = NS + VS;
const LEN: usize = M * M;

create_vec!(CapZState => [f64; 13]);
sub_circuit!(Stage12, V1BV3B, 12, 3);

pub struct V1BV3B {
    pub r7: f64,
    pub r8: f64,
    pub r9: f64,
    pub r10: f64,
    pub r11: f64,

    pub r21: f64,
    pub r22: f64,
    pub r23: f64,
    pub r26: f64,

    pub rtop_gain: f64,
    pub rbot_gain: f64,

    pub c7: f64,
    pub c10: f64,
    pub c11: f64,
    pub c13: f64,

    pub c21: f64,
    pub c22: f64,
    pub c23: f64,

    pub cap_z_state: CapZState,
    pub v1b: TriodeModel,
    pub v3b: TriodeModel,
}

const R_GAIN: f64 = 1e6;

impl Block<NS, VS, M, LEN> for V1BV3B {
    const INIT: Self = Self {
        r7: 1.5e3,
        r8: 100e3,
        r9: 100e3,
        r10: 3.3e6,
        r11: 680e3,
        r21: 680e3,
        r22: 475e3,
        r23: 1.5e3,
        r26: 82e3,

        rtop_gain: R_GAIN * (1.0 - 0.5),
        rbot_gain: R_GAIN * 0.5,

        c7: 0.1e-6,
        c10: 20e-12,
        c11: 47e-12,
        c13: 22e-6,
        c21: 0.02e-6,
        c22: 120e-12,
        c23: 2.2e-6,

        cap_z_state: vecf!(),
        v1b: TriodeModel::Rsd1,
        v3b: TriodeModel::Rsd1,
    };

    fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
        mna.stamp_voltage_source_a(N011, GND, 0);
        mna.stamp_voltage_source_a(N014, GND, 1);
        mna.stamp_voltage_source_a(N027, GND, 2);

        mna.stamp_resistor_linear(N012, GND, self.r7);
        mna.stamp_resistor_linear(N014, GND, self.r8);
        mna.stamp_resistor_linear(N015, GND, self.r9);
        mna.stamp_resistor_linear(N015, N026, self.r10);
        mna.stamp_resistor_linear(N026, GND, self.r11);
        mna.stamp_resistor_linear(N028, N016, self.r21);
        mna.stamp_resistor_linear(N017, GND, self.r22);
        mna.stamp_resistor_linear(N018, GND, self.r23);
        mna.stamp_resistor_linear(N027, N019, self.r26);

        mna.stamp_resistor_linear(N016, N017, self.rtop_gain);
        mna.stamp_resistor_linear(N017, GND, self.rbot_gain);

        mna.stamp_capacitor_a(N013, N015, self.c7);
        mna.stamp_capacitor_a(N015, N026, self.c10);
        mna.stamp_capacitor_a(N026, GND, self.c11);
        mna.stamp_capacitor_a(N013, N015, self.c13);

        mna.stamp_capacitor_a(N018, N017, self.c22);
        mna.stamp_capacitor_a(N018, GND, self.c23);

        mna.stamp_capacitor_a(N011, N012, CGK);
        mna.stamp_capacitor_a(N013, N011, CAG);
        mna.stamp_capacitor_a(N013, N012, CAK);

        mna.stamp_capacitor_a(N017, N018, CGK);
        mna.stamp_capacitor_a(N019, N017, CAG);
        mna.stamp_capacitor_a(N019, N018, CAK);
    }

    fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_voltage_source_b(1, VE);
        mna.stamp_voltage_source_b(2, VC);

        mna.stamp_capacitor_b(N013, N015, self.cap_z_state[0]);
        mna.stamp_capacitor_b(N015, N026, self.cap_z_state[1]);
        mna.stamp_capacitor_b(N026, GND, self.cap_z_state[2]);
        mna.stamp_capacitor_b(N013, N015, self.cap_z_state[3]);

        mna.stamp_capacitor_b(N018, N017, self.cap_z_state[4]);
        mna.stamp_capacitor_b(N018, GND, self.cap_z_state[5]);

        mna.stamp_capacitor_b(N011, N012, self.cap_z_state[6]);
        mna.stamp_capacitor_b(N013, N011, self.cap_z_state[7]);
        mna.stamp_capacitor_b(N013, N012, self.cap_z_state[8]);

        mna.stamp_capacitor_b(N017, N018, self.cap_z_state[9]);
        mna.stamp_capacitor_b(N019, N017, self.cap_z_state[10]);
        mna.stamp_capacitor_b(N019, N018, self.cap_z_state[11]);
    }

    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
        let v_p_1b = x[N013];
        let v_g_1b = x[N011];
        let v_k_1b = x[N012];

        let v_p_3b = x[N019];
        let v_g_3b = x[N017];
        let v_k_3b = x[N018];

        let SimdState {
            ig,
            ip,
            g_grid,
            g_plate,
            g_m,
        } = Triode::calc_simd_2(
            self.v1b, self.v3b,
            [v_p_1b - v_k_1b, v_p_3b - v_k_3b],
            [v_g_1b - v_k_1b, v_g_3b - v_k_3b]
        );

        let i_p_1b = ip[0] - g_plate[0] * (v_p_1b - v_k_1b) - g_m[0] * (v_g_1b - v_k_1b);
        let i_g_1b = ig[0] - g_grid[0] * (v_g_1b - v_k_1b);
        let i_p_3b = ip[1] - g_plate[1] * (v_p_3b - v_k_3b) - g_m[1] * (v_g_3b - v_k_3b);
        let i_g_3b = ig[1] - g_grid[1] * (v_g_3b - v_k_3b);

        mna.stamp_current_source(N013, N012, i_p_1b);
        mna.stamp_current_source(N011, N012, i_g_1b);
        mna.stamp_current_source(N019, N018, i_p_3b);
        mna.stamp_current_source(N017, N018, i_g_3b);

        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(N013, N012, g_plate[0]);
            mna.stamp_conductance(N011, N012, g_grid[0]);
            mna.stamp_transconductance(N013, N011, N012, g_m[0]);

            mna.stamp_conductance(N019, N018, g_plate[1]);
            mna.stamp_conductance(N017, N018, g_grid[1]);
            mna.stamp_transconductance(N019, N017, N018, g_m[1]);
        }
    }

    fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) -> f64 {
        mna.solve(self, v_in);

        mna.update_capacitor_state(mna.x[N013], mna.x[N015], self.c7, &mut self.cap_z_state[0]);
        mna.update_capacitor_state(mna.x[N015], mna.x[N026], self.c10, &mut self.cap_z_state[1]);
        mna.update_capacitor_state(mna.x[N026], 0.0, self.c11, &mut self.cap_z_state[2]);
        mna.update_capacitor_state(mna.x[N013], mna.x[N015], self.c13, &mut self.cap_z_state[3]);

        mna.update_capacitor_state(mna.x[N018], mna.x[N017], self.c22, &mut self.cap_z_state[4]);
        mna.update_capacitor_state(mna.x[N018], 0.0, self.c23, &mut self.cap_z_state[5]);

        mna.update_capacitor_state(mna.x[N011], mna.x[N012], CGK, &mut self.cap_z_state[6]);
        mna.update_capacitor_state(mna.x[N013], mna.x[N011], CAG, &mut self.cap_z_state[7]);
        mna.update_capacitor_state(mna.x[N013], mna.x[N012], CAK, &mut self.cap_z_state[8]);

        mna.update_capacitor_state(mna.x[N017], mna.x[N018], CGK, &mut self.cap_z_state[9]);
        mna.update_capacitor_state(mna.x[N019], mna.x[N017], CAG, &mut self.cap_z_state[10]);
        mna.update_capacitor_state(mna.x[N019], mna.x[N018], CAK, &mut self.cap_z_state[11]);

        mna.x[N013]
    }
}
