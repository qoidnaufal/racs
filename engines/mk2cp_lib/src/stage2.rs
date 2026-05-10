use components::triode::{self, Triode, TriodeModel, SimdState};
use math::vector::VecF;
use math::vecf;
use mna::circuit::*;
use mna::state::*;
use components::linear::*;

use crate::VC3;

const N014: usize = 0;
const N016: usize = 1;
const N017: usize = 2;
const N018: usize = 3;
const N022: usize = 4;
const N026: usize = 5;
const N027: usize = 6;
const N028: usize = 7;
const N029: usize = 8;
const N030: usize = 9;

const N019: usize = 10;
const N020: usize = 11;
const N021: usize = 12;
const N023: usize = 13;
const N024: usize = 14;
const N025: usize = 15;

const SWITCHES: usize = 3;
const NODES: usize = 16 + SWITCHES;
const VS: usize = 2;
const ELEM: usize = NODES + VS;
const LEN: usize = ELEM * ELEM;

// math::create_vec!(CapZState => [f64; 12]);
// math::create_vec!(TriodeZState => [f64; 6]);
mna::tonestack!(Stage2, V3bV4a, NODES, VS);

pub struct V3bV4a {
    // ============================
    // Rhythm path
    // ============================

    pub r10: Resistor,
    pub r11: Resistor,
    pub r12: Resistor,

    pub c10: Capacitor,
    pub c11: Capacitor,
    pub c12: Capacitor,

    // ============================
    // Lead path
    // ============================

    pub r13: Resistor,
    pub r14: Resistor,
    pub r15: Resistor,
    pub r18: Resistor,
    pub r17: Resistor,
    pub r16: Resistor,
    pub r19: Resistor,
    pub r20: Resistor,
    pub r21: Resistor,
    pub r22: Resistor,
    pub r23: Resistor,

    pub lead_drive: Potentiometer2,

    // pub rtop_lead_drive: f64,
    // pub rbot_lead_drive: f64,

    pub c14: Capacitor,
    pub c15: Capacitor,
    pub c18: Capacitor,
    pub c17: Capacitor,
    pub c19: Capacitor,
    pub c20: Capacitor,
    pub c22: Capacitor,
    pub c21: Capacitor,
    pub c23: Capacitor,

    pub lead: bool,
    pub bright_lead: bool,

    // pub cap_z_state: CapZState,
    // pub triode_z_state: TriodeZState,

    // 0: rhythm, 1: lead
    cached_x: [VecF<ELEM>; 2],
    cache_index: Option<usize>,

    pub v3b: Triode,
    pub v4a: Triode,
}

impl V3bV4a {
    #[inline]
    pub fn set_lead_drive(&mut self, val: f64) {
        self.lead_drive.update(R_GAIN, val);
        // self.rtop_lead_drive = (R_GAIN * (1.0 - val)).max(1e-3);
        // self.rbot_lead_drive = (R_GAIN * val).max(1e-3);
    }

    #[inline]
    pub fn lead_bright(&mut self, active: bool) {
        self.bright_lead = active;
    }

    #[inline]
    pub fn lead_channel(&mut self, active: bool) {
        if active != self.lead {
            self.cache_index = Some(self.lead as usize);
            self.lead = active;
        }
    }

    #[inline(always)]
    fn swap_state_if_necessary(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        if let Some(idx) = self.cache_index.take() {
            let stored = &mut self.cached_x[idx];
            *stored = mna.x;
            mna.x = self.cached_x[1 - idx];
        }
    }
}

const R_GAIN: f64 = 1e6;

impl Circuit<NODES, ELEM, LEN> for V3bV4a {
    const INIT: Self = Self {
        // ============================
        // Rhythm path
        // ============================
        r10: Resistor::new(100e3),
        r11: Resistor::new(3.3e6),
        r12: Resistor::new(680e3),

        c10: Capacitor::new(0.047e-6),
        c11: Capacitor::new(20e-12),
        c12: Capacitor::new(47e-12),

        // ============================
        // Lead path
        // ============================
        r13: Resistor::new(680e3),
        r14: Resistor::new(470e3),
        r15: Resistor::new(1.5e3),
        r16: Resistor::new(82e3),
        r17: Resistor::new(270e3),
        r18: Resistor::new(68e3),
        r19: Resistor::new(270e3),
        r20: Resistor::new(22e3),
        r21: Resistor::new(3.3e3),
        r22: Resistor::new(220e3),
        r23: Resistor::new(100e3),

        lead_drive: Potentiometer2::new(R_GAIN, 0.7),

        // rtop_lead_drive: R_GAIN * (1.0 - 0.7),
        // rbot_lead_drive: R_GAIN * 0.7,

        c14: Capacitor::new(120e-12),
        c15: Capacitor::new(2.2e-6),
        c17: Capacitor::new(0.022e-6),
        c18: Capacitor::new(1000e-12),
        c19: Capacitor::new(500e-12),
        c20: Capacitor::new(0.22e-6),
        c21: Capacitor::new(0.047e-6),
        c22: Capacitor::new(250e-12),
        c23: Capacitor::new(500e-12),

        lead: true,
        bright_lead: true,

        // cap_z_state: vecf!(),
        // triode_z_state: vecf!(),

        cached_x: [vecf!(); 2],
        cache_index: None,

        v3b: Triode::new(TriodeModel::Rsd1),
        v4a: Triode::new(TriodeModel::Rsd1),
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        mna.stamp_voltage_source_a_gnd(N014, 0);
        mna.stamp_voltage_source_a_gnd(N027, 1);

        mna.stamp_switch_ideal(N016, N017, SWITCHES, 0, self.lead);
        mna.stamp_switch_ideal(N029, N030, SWITCHES, 1, self.lead);
        mna.stamp_switch_ideal_gnd(N026, SWITCHES, 2, self.bright_lead);

        // ================================================================
        // Rhythm path
        // ================================================================

        mna.stamp_resistor_gnd(N016, &self.r10);
        mna.stamp_resistor(N016, N030, &self.r11);
        mna.stamp_resistor_gnd(N030, &self.r12);

        mna.stamp_capacitor(N014, N016, &self.c10);
        mna.stamp_capacitor(N016, N030, &self.c11);
        mna.stamp_capacitor_gnd(N030, &self.c12);

        // ================================================================
        // Lead path
        // ================================================================

        mna.stamp_resistor(N017, N018, &self.r13);
        mna.stamp_resistor_gnd(N019, &self.r14);
        mna.stamp_resistor_gnd(N021, &self.r15);
        mna.stamp_resistor(N027, N020, &self.r16);
        mna.stamp_resistor(N022, N023, &self.r17);
        mna.stamp_resistor_gnd(N023, &self.r18);
        mna.stamp_resistor(N027, N024, &self.r19);
        mna.stamp_resistor_gnd(N026, &self.r20);   // r_bright
        mna.stamp_resistor_gnd(N025, &self.r21);
        mna.stamp_resistor(N028, N029, &self.r22);
        mna.stamp_resistor_gnd(N029, &self.r23);

        mna.stamp_potentiometer2_gnd(N018, N019, &self.lead_drive);

        // mna.stamp_resistor(N018, N019, self.rtop_lead_drive);
        // mna.stamp_resistor_gnd(N019, self.rbot_lead_drive);

        mna.stamp_capacitor(N021, N019, &self.c14);
        mna.stamp_capacitor_gnd(N021, &self.c15);
        mna.stamp_capacitor(N020, N022, &self.c17);
        mna.stamp_capacitor_gnd(N023, &self.c18);
        mna.stamp_capacitor(N027, N024, &self.c19);
        mna.stamp_capacitor(N025, N026, &self.c20);  // c_bright
        mna.stamp_capacitor(N024, N028, &self.c21);
        mna.stamp_capacitor(N028, N029, &self.c22);
        mna.stamp_capacitor_gnd(N029, &self.c23);

        mna.stamp_capacitor(N019, N021, &self.v3b.cgk);
        mna.stamp_capacitor(N020, N019, &self.v3b.cag);
        mna.stamp_capacitor(N020, N021, &self.v3b.cak);

        mna.stamp_capacitor(N023, N025, &self.v4a.cgk);
        mna.stamp_capacitor(N024, N023, &self.v4a.cag);
        mna.stamp_capacitor(N024, N025, &self.v4a.cak);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_voltage_source_b(1, VC3);

        // ================================================================
        // Rhythm path
        // ================================================================

        mna.stamp_capacitor_z_state(N014, N016, &self.c10);  // self.c10
        mna.stamp_capacitor_z_state(N016, N030, &self.c11);  // self.c11
        mna.stamp_capacitor_z_state_gnd(N030, &self.c12);    // self.c12

        // ================================================================
        // Lead path
        // ================================================================

        mna.stamp_capacitor_z_state(N021, N019, &self.c14);  // self.c14
        mna.stamp_capacitor_z_state_gnd(N021, &self.c15);    // self.c15
        mna.stamp_capacitor_z_state(N020, N022, &self.c17);  // self.c17
        mna.stamp_capacitor_z_state_gnd(N023, &self.c18);    // self.c18
        mna.stamp_capacitor_z_state(N027, N024, &self.c19);  // self.c19
        mna.stamp_capacitor_z_state(N025, N026, &self.c20);  // self.c20
        mna.stamp_capacitor_z_state(N024, N028, &self.c21);  // self.c21
        mna.stamp_capacitor_z_state(N028, N029, &self.c22); // self.c22
        mna.stamp_capacitor_z_state_gnd(N029, &self.c23);   // self.c23

        mna.stamp_capacitor_z_state(N019, N021, &self.v3b.cgk); // Triode::CGK
        mna.stamp_capacitor_z_state(N020, N019, &self.v3b.cag); // Triode::CAG
        mna.stamp_capacitor_z_state(N020, N021, &self.v3b.cak); // Triode::CAK

        mna.stamp_capacitor_z_state(N023, N025, &self.v4a.cgk); // Triode::CGK
        mna.stamp_capacitor_z_state(N024, N023, &self.v4a.cag); // Triode::CAG
        mna.stamp_capacitor_z_state(N024, N025, &self.v4a.cak); // Triode::CAK
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let v_p = x[N020];
        let v_g = x[N019];
        let v_k = x[N021];

        let v_p_4a = x[N024];
        let v_g_4a = x[N023];
        let v_k_4a = x[N025];

        let SimdState {
            ig,
            ip,
            g_grid,
            g_plate,
            g_m,
        } = triode::calc_simd_2(
            self.v3b.model,
            self.v4a.model,
            [v_p - v_k, v_p_4a - v_k_4a],
            [v_g - v_k, v_g_4a - v_k_4a],
        );

        let i_p3b_lin = ip[0] - g_plate[0] * (v_p - v_k) - g_m[0] * (v_g - v_k);
        let i_g3b_lin = ig[0] - g_grid[0] * (v_g - v_k);
        let i_p4a_lin = ip[1] - g_plate[1] * (v_p_4a - v_k_4a) - g_m[1] * (v_g_4a - v_k_4a);
        let i_g4a_lin = ig[1] - g_grid[1] * (v_g_4a - v_k_4a);

        mna.stamp_current_source(N020, N021, i_p3b_lin);
        mna.stamp_current_source(N019, N021, i_g3b_lin);
        mna.stamp_current_source(N024, N025, i_p4a_lin);
        mna.stamp_current_source(N023, N025, i_g4a_lin);

        mna.stamp_conductance(N020, N021, g_plate[0]);
        mna.stamp_conductance(N019, N021, g_grid[0]);
        mna.stamp_transconductance(N020, N019, N021, g_m[0]);

        mna.stamp_conductance(N024, N025, g_plate[1]);
        mna.stamp_conductance(N023, N025, g_grid[1]);
        mna.stamp_transconductance(N024, N023, N025, g_m[1]);
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let v_p_3b = x[N020];
        let v_g_3b = x[N019];
        let v_k_3b = x[N021];

        let v_p_4a = x[N024];
        let v_g_4a = x[N023];
        let v_k_4a = x[N025];

        let ts_3b = self.v3b.calc(v_p_3b - v_k_3b, v_g_3b - v_k_3b);
        let ts_4a = self.v4a.calc(v_p_4a - v_k_4a, v_g_4a - v_k_4a);

        let i_p3b_lin = ts_3b.ip - ts_3b.g_plate * (v_p_3b - v_k_3b) - ts_3b.g_m * (v_g_3b - v_k_3b);
        let i_g3b_lin = ts_3b.ig - ts_3b.g_grid * (v_g_3b - v_k_3b);
        let i_p4a_lin = ts_4a.ip - ts_4a.g_plate * (v_p_4a - v_k_4a) - ts_4a.g_m * (v_g_4a - v_k_4a);
        let i_g4a_lin = ts_4a.ig - ts_4a.g_grid * (v_g_4a - v_k_4a);

        mna.stamp_current_source(N020, N021, i_p3b_lin);
        mna.stamp_current_source(N019, N021, i_g3b_lin);
        mna.stamp_current_source(N024, N025, i_p4a_lin);
        mna.stamp_current_source(N023, N025, i_g4a_lin);

        mna.stamp_conductance(N020, N021, ts_3b.g_plate);
        mna.stamp_conductance(N019, N021, ts_3b.g_grid);
        mna.stamp_transconductance(N020, N019, N021, ts_3b.g_m);

        mna.stamp_conductance(N024, N025, ts_4a.g_plate);
        mna.stamp_conductance(N023, N025, ts_4a.g_grid);
        mna.stamp_transconductance(N024, N023, N025, ts_4a.g_m);
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) -> f64 {
        self.swap_state_if_necessary(mna);
        mna.solve(self, v_in, N019);

        // ================================================================
        // Rhythm path
        // ================================================================

        mna.update_capacitor_z_state(N014, N016, &mut self.c10);
        mna.update_capacitor_z_state(N016, N030, &mut self.c11);
        mna.update_capacitor_z_state_gnd(N030, &mut self.c12);

        // ================================================================
        // Lead path
        // ================================================================

        mna.update_capacitor_z_state(N021, N019, &mut self.c14);
        mna.update_capacitor_z_state_gnd(N021, &mut self.c15);
        mna.update_capacitor_z_state(N020, N022, &mut self.c17);
        mna.update_capacitor_z_state_gnd(N023, &mut self.c18);
        mna.update_capacitor_z_state(N027, N024, &mut self.c19);
        mna.update_capacitor_z_state(N025, N026, &mut self.c20);
        mna.update_capacitor_z_state(N024, N028, &mut self.c21);
        mna.update_capacitor_z_state(N028, N029, &mut self.c22);
        mna.update_capacitor_z_state_gnd(N029, &mut self.c23);

        mna.update_capacitor_z_state(N019, N021, &mut self.v3b.cgk);
        mna.update_capacitor_z_state(N020, N019, &mut self.v3b.cag);
        mna.update_capacitor_z_state(N020, N021, &mut self.v3b.cak);

        mna.update_capacitor_z_state(N023, N025, &mut self.v4a.cgk);
        mna.update_capacitor_z_state(N024, N023, &mut self.v4a.cag);
        mna.update_capacitor_z_state(N024, N025, &mut self.v4a.cak);

        mna.x[N030]
    }
}
