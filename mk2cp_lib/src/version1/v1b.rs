use math::{vecf, create_vec, vector::VecF};
use mna::{block::*, state::*, sub_circuit};
use components::triode::*;

use crate::{VC, VE};

const V_N020: usize = 0;
const V_N009: usize = 1;
const V_N027: usize = 2;
const V_N003: usize = 3;
const V_N001: usize = 4;
const V_N011: usize = 5;
const V_N024: usize = 6;
const V_N029: usize = 7;
const V_N017: usize = 8;
const V_N035: usize = 9;
const V_N010: usize = 10;
const V_N018: usize = 11;
const V_N030: usize = 12;
const V_N025: usize = 13;
const V_N034: usize = 14;
const V_N026: usize = 15;
const V_N002: usize = 16;

const NS: usize = 17;
const VS: usize = 3;
const M: usize = NS + VS;
const LEN: usize = M * M;

// create_vec!(CapZState => [f64; 13]);
create_vec!(CapZState => [f64; 22]);
sub_circuit!(LeadStage, V1B, 17, 3);

pub struct V1B {
    // --- Resistors ---
    pub r7 : f64, pub r8 : f64, pub r9 : f64,
    pub r10: f64, pub r11: f64, pub r21: f64,
    pub r22: f64, pub r23: f64, pub r24: f64,
    pub r25: f64, pub r26: f64, pub r27: f64,
    pub r30: f64, pub r31: f64, pub r32: f64,

    // --- Capacitors ---
    pub c7 : f64, pub c10: f64, pub c11: f64,
    pub c13: f64, pub c21: f64, pub c22: f64,
    pub c23: f64, pub c24: f64, pub c25: f64,
    pub c29: f64, pub c30: f64, pub c31: f64,
    pub c32: f64,

    pub ra_lead_drive: f64,
    pub rc_lead_drive: f64,
    pub cap_z_state: CapZState,
    pub v1b: TriodeModel,
    pub v3b: TriodeModel,
    pub v4a: TriodeModel,
}

const R_VOLUME: f64 = 1e6;

impl V1B {
    pub fn set_gain(&mut self, val: f64) {
        let val = val * val;

        self.ra_lead_drive = R_VOLUME * (1.0 - val);
        self.rc_lead_drive = R_VOLUME * val;

        if self.ra_lead_drive < 1.0 { self.ra_lead_drive = 1.0 }
        if self.rc_lead_drive < 1.0 { self.rc_lead_drive = 1.0 }
    }
}

impl Block<NS, VS, M, LEN> for V1B {
    const INIT: Self = Self {
        r7 : 1.5e3, r8 : 100e3, r9 : 100e3,
        r10: 3.3e6, r11: 680e3, r21: 680e3,
        r22: 475e3, r23: 1.5e3, r24: 68e3,
        r25: 270e3, r26: 82e3,  r27: 274e3,
        r30: 3.3e3, r31: 220e3, r32: 100e3,

        c7 : 0.1e-6,  c10: 20e-12,   c11: 47e-12,
        c13: 22e-6,   c21: 0.02e-6,  c22: 120e-12,
        c23: 2.2e-6,  c24: 1000e-12, c25: 0.022e-6,
        c29: 0.22e-6, c30: 0.047e-6, c31: 250e-12,
        c32: 500e-12,

        // ra_lead_drive: R_VOLUME * (1.0 - 0.5),
        // rc_lead_drive: R_VOLUME * 0.5,

        ra_lead_drive: R_VOLUME * (1.0 - (0.5 * 0.5)),
        rc_lead_drive: R_VOLUME * (0.5 * 0.5),

        cap_z_state: vecf!(),
        v1b: TriodeModel::Ehx,
        v3b: TriodeModel::Ehx,
        v4a: TriodeModel::Ehx,
        // v1b: TriodeModel::Koren,
        // v3b: TriodeModel::Koren,
        // v4a: TriodeModel::Koren,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
        mna.stamp_voltage_source_a(V_N020, GND, 0);
        mna.stamp_voltage_source_a(V_N003, GND, 1);
        mna.stamp_voltage_source_a(V_N010, GND, 2);
        mna.b_linear[NS + 1] = VE;
        mna.b_linear[NS + 2] = VC;

        mna.stamp_resistor_linear(V_N027, GND, self.r7);
        mna.stamp_resistor_linear(V_N009, V_N003, self.r8);
        mna.stamp_capacitor_a(V_N027, GND, self.c13);

        mna.stamp_capacitor_a(V_N001, V_N009, self.c7);
        mna.stamp_resistor_linear(V_N001, GND, self.r9);

        mna.stamp_resistor_linear(V_N002, V_N001, self.r10);
        mna.stamp_capacitor_a(V_N002, V_N001, self.c10);

        mna.stamp_capacitor_a(V_N011, V_N001, self.c21);
        mna.stamp_resistor_linear(V_N011, V_N024, self.r21);
        mna.stamp_resistor_linear(V_N024, V_N029, self.ra_lead_drive);
        mna.stamp_resistor_linear(V_N029, GND, self.rc_lead_drive);
        mna.stamp_resistor_linear(V_N029, GND, self.r22);

        mna.stamp_resistor_linear(V_N017, V_N010, self.r26);
        mna.stamp_resistor_linear(V_N035, GND, self.r23);
        mna.stamp_capacitor_a(V_N035, GND, self.c23);
        mna.stamp_capacitor_a(V_N035, V_N029, self.c22);

        mna.stamp_capacitor_a(V_N018, V_N017, self.c25);
        mna.stamp_resistor_linear(V_N030, V_N018, self.r25);
        mna.stamp_resistor_linear(V_N030, GND, self.r24);
        mna.stamp_capacitor_a(V_N030, GND, self.c24);

        mna.stamp_resistor_linear(V_N025, V_N010, self.r27);
        mna.stamp_resistor_linear(V_N034, GND, self.r30);
        mna.stamp_capacitor_a(V_N034, GND, self.c29);

        mna.stamp_capacitor_a(V_N026, V_N025, self.c30);
        mna.stamp_resistor_linear(V_N002, V_N026, self.r31);
        mna.stamp_capacitor_a(V_N002, V_N026, self.c31);

        mna.stamp_resistor_linear(V_N002, GND, self.r11);
        mna.stamp_resistor_linear(V_N002, GND, self.r32);
        mna.stamp_capacitor_a(V_N002, GND, self.c11);
        mna.stamp_capacitor_a(V_N002, GND, self.c32);

        mna.stamp_capacitor_a(V_N009, V_N020, CAG);
        mna.stamp_capacitor_a(V_N009, V_N027, CAK);
        mna.stamp_capacitor_a(V_N020, V_N027, CGK);

        mna.stamp_capacitor_a(V_N017, V_N029, CAG);
        mna.stamp_capacitor_a(V_N017, V_N035, CAK);
        mna.stamp_capacitor_a(V_N029, V_N035, CGK);

        mna.stamp_capacitor_a(V_N025, V_N030, CAG);
        mna.stamp_capacitor_a(V_N025, V_N034, CAK);
        mna.stamp_capacitor_a(V_N030, V_N034, CGK);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_capacitor_b(V_N027, GND, self.cap_z_state[0]);
        mna.stamp_capacitor_b(V_N001, V_N009, self.cap_z_state[1]);
        mna.stamp_capacitor_b(V_N002, V_N001, self.cap_z_state[2]);
        mna.stamp_capacitor_b(V_N011, V_N001, self.cap_z_state[3]);
        mna.stamp_capacitor_b(V_N035, GND, self.cap_z_state[4]);
        mna.stamp_capacitor_b(V_N035, V_N029, self.cap_z_state[5]);
        mna.stamp_capacitor_b(V_N018, V_N017, self.cap_z_state[6]);
        mna.stamp_capacitor_b(V_N030, GND, self.cap_z_state[7]);
        mna.stamp_capacitor_b(V_N034, GND, self.cap_z_state[8]);
        mna.stamp_capacitor_b(V_N026, V_N025, self.cap_z_state[9]);
        mna.stamp_capacitor_b(V_N002, V_N026, self.cap_z_state[10]);
        mna.stamp_capacitor_b(V_N002, GND, self.cap_z_state[11]);
        mna.stamp_capacitor_b(V_N002, GND, self.cap_z_state[12]);

        mna.stamp_capacitor_b(V_N009, V_N020, self.cap_z_state[13]); // CAG);
        mna.stamp_capacitor_b(V_N009, V_N027, self.cap_z_state[14]); // CAK);
        mna.stamp_capacitor_b(V_N020, V_N027, self.cap_z_state[15]); // CGK);

        mna.stamp_capacitor_b(V_N017, V_N029, self.cap_z_state[16]); // CAG);
        mna.stamp_capacitor_b(V_N017, V_N035, self.cap_z_state[17]); // CAK);
        mna.stamp_capacitor_b(V_N029, V_N035, self.cap_z_state[18]); // CGK);

        mna.stamp_capacitor_b(V_N025, V_N030, self.cap_z_state[19]); // CAG);
        mna.stamp_capacitor_b(V_N025, V_N034, self.cap_z_state[20]); // CAK);
        mna.stamp_capacitor_b(V_N030, V_N034, self.cap_z_state[21]); // CGK);
    }

    #[inline(always)]
    // #[cfg(not(target_feature = "neon"))]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
        let v_p = [x[V_N009] - x[V_N027], x[V_N017] - x[V_N035], x[V_N025] - x[V_N034], 0.0];
        let v_g = [x[V_N020] - x[V_N027], x[V_N029] - x[V_N035], x[V_N030] - x[V_N034], 0.0];

        let SimdState {
            ig,
            ip,
            g_grid,
            g_plate,
            g_m,
        } = Triode::calc_simd_4(self.v1b, self.v3b, self.v4a, self.v4a, v_p, v_g);

        // let SimdState {
        //     ig,
        //     ip,
        //     g_grid,
        //     g_plate,
        //     g_m,
        // } = Triode::koren_simd_4(v_p, v_g);

        // --- v1a ---
        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(V_N009, V_N027, g_plate[0]);
            mna.stamp_conductance(V_N020, V_N027, g_grid[0]);
            mna.stamp_transconductance(V_N009, V_N020, V_N027, g_m[0]);
        }

        let i_p1b_lin = ip[0]
            - g_plate[0] * (x[V_N009] - x[V_N027])
            - g_m[0] * (x[V_N020] - x[V_N027]);
        mna.stamp_current_source(V_N009, V_N027, i_p1b_lin);
        let i_g1b_lin = ig[0] - g_grid[0] * (x[V_N020] - x[V_N027]);
        mna.stamp_current_source(V_N020, V_N027, i_g1b_lin);

        // --- v3b ---
        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(V_N017, V_N035, g_plate[1]);
            mna.stamp_conductance(V_N029, V_N035, g_grid[1]);
            mna.stamp_transconductance(V_N017, V_N029, V_N035, g_m[1]);
        }

        let i_p3b_lin = ip[1]
            - g_plate[1] * (x[V_N017] - x[V_N035])
            - g_m[1] * (x[V_N029] - x[V_N035]);
        mna.stamp_current_source(V_N017, V_N035, i_p3b_lin);
        let i_g3b_lin = ig[1] - g_grid[1] * (x[V_N029] - x[V_N035]);
        mna.stamp_current_source(V_N029, V_N035, i_g3b_lin);

        // --- v4a ---
        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(V_N025, V_N034, g_plate[2]);
            mna.stamp_conductance(V_N030, V_N034, g_grid[2]);
            mna.stamp_transconductance(V_N025, V_N030, V_N034, g_m[2]);
        }

        let i_p4a_lin = ip[2]
            - g_plate[2] * (x[V_N025] - x[V_N034])
            - g_m[2] * (x[V_N030] - x[V_N034]);
        mna.stamp_current_source(V_N025, V_N034, i_p4a_lin);
        let i_g4a_lin = ig[2] - g_grid[2] * (x[V_N030] - x[V_N034]);
        mna.stamp_current_source(V_N030, V_N034, i_g4a_lin);
    }

    #[inline(always)]
    // #[cfg(target_feature = "neon")]
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
        let ts1b = self.v1b.calc(x[V_N009] - x[V_N027], x[V_N020] - x[V_N027]);
        let ts3b = self.v3b.calc(x[V_N017] - x[V_N035], x[V_N029] - x[V_N035]);
        let ts4a = self.v4a.calc(x[V_N025] - x[V_N034], x[V_N030] - x[V_N034]);

        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(V_N009, V_N027, ts1b.g_plate);
            mna.stamp_conductance(V_N020, V_N027, ts1b.g_grid);
            mna.stamp_transconductance(V_N009, V_N020, V_N027, ts1b.g_m);
        }

        let i_p1b_lin = ts1b.ip
            - ts1b.g_plate * (x[V_N009] - x[V_N027])
            - ts1b.g_m * (x[V_N020] - x[V_N027]);
        mna.stamp_current_source(V_N009, V_N027, i_p1b_lin);
        let i_g1b_lin = ts1b.ig - ts1b.g_grid * (x[V_N020] - x[V_N027]);
        mna.stamp_current_source(V_N020, V_N027, i_g1b_lin);

        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(V_N017, V_N035, ts3b.g_plate);
            mna.stamp_conductance(V_N029, V_N035, ts3b.g_grid);
            mna.stamp_transconductance(V_N017, V_N029, V_N035, ts3b.g_m);
        }

        let i_p3b_lin = ts3b.ip
            - ts3b.g_plate * (x[V_N017] - x[V_N035])
            - ts3b.g_m * (x[V_N029] - x[V_N035]);
        mna.stamp_current_source(V_N017, V_N035, i_p3b_lin);
        let i_g3b_lin = ts3b.ig - ts3b.g_grid * (x[V_N029] - x[V_N035]);
        mna.stamp_current_source(V_N029, V_N035, i_g3b_lin);

        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(V_N025, V_N034, ts4a.g_plate);
            mna.stamp_conductance(V_N030, V_N034, ts4a.g_grid);
            mna.stamp_transconductance(V_N025, V_N030, V_N034, ts4a.g_m);
        }

        let i_p4a_lin = ts4a.ip
            - ts4a.g_plate * (x[V_N025] - x[V_N034])
            - ts4a.g_m * (x[V_N030] - x[V_N034]);
        mna.stamp_current_source(V_N025, V_N034, i_p4a_lin);
        let i_g4a_lin = ts4a.ig - ts4a.g_grid * (x[V_N030] - x[V_N034]);
        mna.stamp_current_source(V_N030, V_N034, i_g4a_lin);
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) -> f64 {
        mna.solve(self, v_in);

        mna.update_capacitor_state(mna.x[V_N027], 0.0,           self.c13, &mut self.cap_z_state[0]);
        mna.update_capacitor_state(mna.x[V_N001], mna.x[V_N009], self.c7,  &mut self.cap_z_state[1]);
        mna.update_capacitor_state(mna.x[V_N002], mna.x[V_N001], self.c10, &mut self.cap_z_state[2]);
        mna.update_capacitor_state(mna.x[V_N011], mna.x[V_N001], self.c21, &mut self.cap_z_state[3]);
        mna.update_capacitor_state(mna.x[V_N035], 0.0,           self.c23, &mut self.cap_z_state[4]);
        mna.update_capacitor_state(mna.x[V_N035], mna.x[V_N029], self.c22, &mut self.cap_z_state[5]);
        mna.update_capacitor_state(mna.x[V_N018], mna.x[V_N017], self.c25, &mut self.cap_z_state[6]);
        mna.update_capacitor_state(mna.x[V_N030], 0.0,           self.c24, &mut self.cap_z_state[7]);
        mna.update_capacitor_state(mna.x[V_N034], 0.0,           self.c29, &mut self.cap_z_state[8]);
        mna.update_capacitor_state(mna.x[V_N026], mna.x[V_N025], self.c30, &mut self.cap_z_state[9]);
        mna.update_capacitor_state(mna.x[V_N002], mna.x[V_N026], self.c31, &mut self.cap_z_state[10]);
        mna.update_capacitor_state(mna.x[V_N002], 0.0,           self.c11, &mut self.cap_z_state[11]);
        mna.update_capacitor_state(mna.x[V_N002], 0.0,           self.c32, &mut self.cap_z_state[12]);

        mna.update_capacitor_state(mna.x[V_N009], mna.x[V_N020], CAG, &mut self.cap_z_state[13]);
        mna.update_capacitor_state(mna.x[V_N009], mna.x[V_N027], CAK, &mut self.cap_z_state[14]);
        mna.update_capacitor_state(mna.x[V_N020], mna.x[V_N027], CGK, &mut self.cap_z_state[15]);

        mna.update_capacitor_state(mna.x[V_N017], mna.x[V_N029], CAG, &mut self.cap_z_state[16]);
        mna.update_capacitor_state(mna.x[V_N017], mna.x[V_N035], CAK, &mut self.cap_z_state[17]);
        mna.update_capacitor_state(mna.x[V_N029], mna.x[V_N035], CGK, &mut self.cap_z_state[18]);

        mna.update_capacitor_state(mna.x[V_N025], mna.x[V_N030], CAG, &mut self.cap_z_state[19]);
        mna.update_capacitor_state(mna.x[V_N025], mna.x[V_N034], CAK, &mut self.cap_z_state[20]);
        mna.update_capacitor_state(mna.x[V_N030], mna.x[V_N034], CGK, &mut self.cap_z_state[21]);

        mna.x[V_N002]
    }
}
