use components::triode::{self, TriodeModel, Triode, SimdState};
use components::linear::*;
use math::vector::VecF;
use math::vecf;
use mna::circuit::*;
use mna::state::*;

use crate::VC;
use crate::Channel;

const N012: usize = 0;
const N015: usize = 1;
const N016: usize = 2;
const N017: usize = 3;
const N018: usize = 4;
const N019: usize = 5;
const N020: usize = 6;
const N021: usize = 7;
const N022: usize = 8;
const N023: usize = 9;
const N041: usize = 10;

const N024: usize = 11;
const N025: usize = 12;
const N026: usize = 13;
const N027: usize = 14;
const N028: usize = 15;
const N029: usize = 16;

const SWITCHES: usize = 5;
const NODES: usize = 17 + SWITCHES;
const VS: usize = 2;
const ELEM: usize = NODES + VS;
const LEN: usize = ELEM * ELEM;
const CACHE: usize = ELEM + ELEM + ELEM;

math::create_vec!(CapZState => [f64; 18]);
mna::tonestack!(Stage2, V2AV2B, NODES, VS);

pub struct V2AV2B {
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
    pub r16: Resistor,
    pub r17: Resistor,
    pub r18: Resistor,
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
    pub c17: Capacitor,
    pub c18: Capacitor,
    pub c19: Capacitor,
    pub c20: Capacitor,
    pub c21: Capacitor,
    pub c22: Capacitor,
    pub c23: Capacitor,

    // pub cap_z_state: CapZState,

    pub channel: Channel,
    pub bright_lead: bool,
    cached_x: VecF<CACHE>,
    cache_index: Option<usize>,

    pub v2a: Triode,
    pub v2b: Triode,
}

impl V2AV2B {
    #[inline]
    pub fn set_lead_drive(&mut self, val: f64) -> bool {
        self.lead_drive.update(R_LEAD_DRIVE, val);
        // self.rtop_lead_drive = (R_LEAD_DRIVE * (1.0 - val)).max(1e-3);
        // self.rbot_lead_drive = (R_LEAD_DRIVE * val).max(1e-3);
        self.channel.is_lead_channel()
    }

    #[inline]
    pub fn toggle_lead_bright(&mut self, active: bool) -> bool {
        self.bright_lead = active;
        self.channel.is_lead_channel()
    }

    #[inline]
    pub fn set_channel(&mut self, channel: Channel) {
        if channel != self.channel {
            self.cache_index = Some(self.channel as usize);
            self.channel = channel;
        }
    }

    #[inline(always)]
    fn swap_state_if_necessary(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        if let Some(idx) = self.cache_index.take() {
            unsafe {
                core::ptr::copy_nonoverlapping(
                    mna.x.data.as_ptr(),
                    self.cached_x.data.as_mut_ptr().add(idx * ELEM),
                    ELEM
                );
                core::ptr::copy_nonoverlapping(
                    self.cached_x.data.as_ptr().add(self.channel as usize * ELEM),
                    mna.x.data.as_mut_ptr(),
                    ELEM
                );
            }
        }
    }
}

const R_LEAD_DRIVE: f64 = 1e6;

impl Circuit<NODES, ELEM, LEN> for V2AV2B {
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
        r14: Resistor::new(475e3),
        r15: Resistor::new(1.5e3),
        r16: Resistor::new(82e3),
        r17: Resistor::new(270e3),
        r18: Resistor::new(68e3),
        r19: Resistor::new(270e3),
        r20: Resistor::new(22e3),
        r21: Resistor::new(3.3e3),
        r22: Resistor::new(220e3),
        r23: Resistor::new(100e3),

        lead_drive: Potentiometer2::new(R_LEAD_DRIVE, 0.7),

        // rtop_lead_drive: R_LEAD_DRIVE * (1.0 - 0.7),
        // rbot_lead_drive: R_LEAD_DRIVE * 0.7,

        c14: Capacitor::new(120e-12),
        c15: Capacitor::new(2.2e-6),
        c17: Capacitor::new(0.022e-6),
        c18: Capacitor::new(1000e-12),
        c19: Capacitor::new(500e-12),
        c20: Capacitor::new(0.22e-6),
        c21: Capacitor::new(0.047e-6),
        c22: Capacitor::new(250e-12),
        c23: Capacitor::new(500e-12),

        // cap_z_state: vecf!(),

        channel: Channel::Lead,
        bright_lead: true,
        cached_x: vecf!(),
        cache_index: None,

        v2a: Triode::new(TriodeModel::Rsd1),
        v2b: Triode::new(TriodeModel::Rsd1),
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        mna.stamp_voltage_source_a_gnd(N012, 0);
        mna.stamp_voltage_source_a_gnd(N018, 1);

        mna.stamp_switch_ideal(N015, N016, SWITCHES, 0, self.channel.is_lead_channel());
        mna.stamp_switch_ideal(N021, N041, SWITCHES, 1, self.channel.is_lead_channel());
        mna.stamp_switch_ideal(N015, N041, SWITCHES, 2, self.channel.is_rhythm2_channel());
        mna.stamp_switch_ideal_gnd(N022, SWITCHES, 3, !self.channel.is_rhythm2_channel());
        mna.stamp_switch_ideal_gnd(N023, SWITCHES, 4, self.bright_lead);

        // ================================================================
        // Rhythm path
        // ================================================================

        mna.stamp_resistor_gnd(N015, &self.r10);
        mna.stamp_resistor(N015, N041, &self.r11);
        mna.stamp_resistor(N041, N022, &self.r12);

        mna.stamp_capacitor(N012, N015, &self.c10);
        mna.stamp_capacitor(N015, N041, &self.c11);
        mna.stamp_capacitor_gnd(N041, &self.c12);

        // ================================================================
        // Lead path
        // ================================================================

        mna.stamp_resistor(N016, N017, &self.r13);
        mna.stamp_resistor_gnd(N025, &self.r14);
        mna.stamp_resistor_gnd(N026, &self.r15);
        mna.stamp_resistor(N018, N024, &self.r16);
        mna.stamp_resistor(N019, N028, &self.r17);
        mna.stamp_resistor_gnd(N028, &self.r18);
        mna.stamp_resistor(N018, N027, &self.r19);
        mna.stamp_resistor_gnd(N023, &self.r20);
        mna.stamp_resistor_gnd(N029, &self.r21);
        mna.stamp_resistor(N020, N021, &self.r22);
        mna.stamp_resistor_gnd(N021, &self.r23);

        mna.stamp_potentiometer2_gnd(N017, N025, &self.lead_drive);

        // mna.stamp_resistor(N017, N025, self.rtop_lead_drive);
        // mna.stamp_resistor_gnd(N025, self.rbot_lead_drive);

        mna.stamp_capacitor(N026, N025, &self.c14);
        mna.stamp_capacitor_gnd(N026, &self.c15);
        mna.stamp_capacitor(N024, N019, &self.c17);
        mna.stamp_capacitor_gnd(N028, &self.c18);
        mna.stamp_capacitor(N018, N027, &self.c19);
        mna.stamp_capacitor(N029, N023, &self.c20);
        mna.stamp_capacitor(N027, N020, &self.c21);
        mna.stamp_capacitor(N020, N021, &self.c22);
        mna.stamp_capacitor_gnd(N021, &self.c23);

        mna.stamp_capacitor(N024, N025, &self.v2a.cag);
        mna.stamp_capacitor(N024, N026, &self.v2a.cak);
        mna.stamp_capacitor(N025, N026, &self.v2a.cgk);

        mna.stamp_capacitor(N027, N028, &self.v2b.cag);
        mna.stamp_capacitor(N027, N029, &self.v2b.cak);
        mna.stamp_capacitor(N028, N029, &self.v2b.cgk);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_voltage_source_b(1, VC);

        // ================================================================
        // Rhythm path
        // ================================================================

        mna.stamp_capacitor_z_state(N012, N015, &self.c10);  // self.c10
        mna.stamp_capacitor_z_state(N015, N041, &self.c11);  // self.c11
        mna.stamp_capacitor_z_state_gnd(N041, &self.c12);    // self.c12

        // ================================================================
        // Lead path
        // ================================================================

        mna.stamp_capacitor_z_state(N026, N025, &self.c14);  // self.c14
        mna.stamp_capacitor_z_state_gnd(N026, &self.c15);    // self.c15
        mna.stamp_capacitor_z_state(N024, N019, &self.c17);  // self.c17
        mna.stamp_capacitor_z_state_gnd(N028, &self.c18);    // self.c18
        mna.stamp_capacitor_z_state(N018, N027, &self.c19);  // self.c19
        mna.stamp_capacitor_z_state(N029, N023, &self.c20);  // self.c20
        mna.stamp_capacitor_z_state(N027, N020, &self.c21);  // self.c21
        mna.stamp_capacitor_z_state(N020, N021, &self.c22); // self.c22
        mna.stamp_capacitor_z_state_gnd(N021, &self.c23);   // self.c23

        mna.stamp_capacitor_z_state(N024, N025, &self.v2a.cag); // Triode::CAG
        mna.stamp_capacitor_z_state(N024, N026, &self.v2a.cak); // Triode::CAK
        mna.stamp_capacitor_z_state(N025, N026, &self.v2a.cgk); // Triode::CGK

        mna.stamp_capacitor_z_state(N027, N028, &self.v2b.cag); // Triode::CAG
        mna.stamp_capacitor_z_state(N027, N029, &self.v2b.cak); // Triode::CAK
        mna.stamp_capacitor_z_state(N028, N029, &self.v2b.cgk); // Triode::CGK
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let v_p_2a = x[N024];
        let v_g_2a = x[N025];
        let v_k_2a = x[N026];

        let v_p_2b = x[N027];
        let v_g_2b = x[N028];
        let v_k_2b = x[N029];

        let SimdState {
            ig,
            ip,
            g_grid,
            g_plate,
            g_m,
        } = triode::calc_simd_2(
            self.v2a.model,
            self.v2b.model,
            [v_p_2a - v_k_2a, v_p_2b - v_k_2b],
            [v_g_2a - v_k_2a, v_g_2b - v_k_2b],
        );

        let i_p2a_lin = ip[0] - g_plate[0] * (v_p_2a - v_k_2a) - g_m[0] * (v_g_2a - v_k_2a);
        let i_g2a_lin = ig[0] - g_grid[0] * (v_g_2a - v_k_2a);
        let i_p2b_lin = ip[1] - g_plate[1] * (v_p_2b - v_k_2b) - g_m[1] * (v_g_2b - v_k_2b);
        let i_g2b_lin = ig[1] - g_grid[1] * (v_g_2b - v_k_2b);

        mna.stamp_current_source(N024, N026, i_p2a_lin);
        mna.stamp_current_source(N025, N026, i_g2a_lin);
        mna.stamp_current_source(N027, N029, i_p2b_lin);
        mna.stamp_current_source(N028, N029, i_g2b_lin);

        mna.stamp_conductance(N024, N026, g_plate[0]);
        mna.stamp_conductance(N025, N026, g_grid[0]);
        mna.stamp_transconductance(N024, N025, N026, g_m[0]);

        mna.stamp_conductance(N027, N029, g_plate[1]);
        mna.stamp_conductance(N028, N029, g_grid[1]);
        mna.stamp_transconductance(N027, N028, N029, g_m[1]);
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let v_p_2a = x[N024];
        let v_g_2a = x[N025];
        let v_k_2a = x[N026];

        let v_p_2b = x[N027];
        let v_g_2b = x[N028];
        let v_k_2b = x[N029];

        let ts_2a = self.v2a.calc(v_p_2a - v_k_2a, v_g_2a - v_k_2a);
        let ts_2b = self.v2b.calc(v_p_4a - v_k_4a, v_g_4a - v_k_4a);

        let i_p2a_lin = ts_2a.ip - ts_2a.g_plate * (v_p_2a - v_k_2a) - ts_2a.g_m * (v_g_2a - v_k_2a);
        let i_g2a_lin = ts_2a.ig - ts_2a.g_grid * (v_g_2a - v_k_2a);
        let i_p2b_lin = ts_2b.ip - ts_2b.g_plate * (v_p_4a - v_k_4a) - ts_2b.g_m * (v_g_4a - v_k_4a);
        let i_g2b_lin = ts_2b.ig - ts_2b.g_grid * (v_g_4a - v_k_4a);

        mna.stamp_current_source(N024, N026, i_p2a_lin);
        mna.stamp_current_source(N025, N026, i_g2a_lin);
        mna.stamp_current_source(N027, N029, i_p2b_lin);
        mna.stamp_current_source(N028, N029, i_g2b_lin);

        mna.stamp_conductance(N024, N026, ts_2a.g_plate);
        mna.stamp_conductance(N025, N026, ts_2a.g_grid);
        mna.stamp_transconductance(N024, N025, N026, ts_2a.g_m);

        mna.stamp_conductance(N027, N029, ts_2b.g_plate);
        mna.stamp_conductance(N028, N029, ts_2b.g_grid);
        mna.stamp_transconductance(N027, N028, N029, ts_2b.g_m);
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) -> f64 {
        self.swap_state_if_necessary(mna);
        mna.solve(self, v_in, N024);

        // ================================================================
        // Rhythm path
        // ================================================================

        mna.update_capacitor_z_state(N012, N015, &mut self.c10);
        mna.update_capacitor_z_state(N015, N041, &mut self.c11);
        mna.update_capacitor_z_state_gnd(N041, &mut self.c12);

        // ================================================================
        // Lead path
        // ================================================================

        mna.update_capacitor_z_state(N026, N025, &mut self.c14);
        mna.update_capacitor_z_state_gnd(N026, &mut self.c15);
        mna.update_capacitor_z_state(N024, N019, &mut self.c17);
        mna.update_capacitor_z_state_gnd(N028, &mut self.c18);
        mna.update_capacitor_z_state(N018, N027, &mut self.c19);
        mna.update_capacitor_z_state(N029, N023, &mut self.c20);
        mna.update_capacitor_z_state(N027, N020, &mut self.c21);
        mna.update_capacitor_z_state(N020, N021, &mut self.c22);
        mna.update_capacitor_z_state_gnd(N021, &mut self.c23);

        mna.update_capacitor_z_state(N024, N025, &mut self.v2a.cag);
        mna.update_capacitor_z_state(N024, N026, &mut self.v2a.cak);
        mna.update_capacitor_z_state(N025, N026, &mut self.v2a.cgk);

        mna.update_capacitor_z_state(N027, N028, &mut self.v2b.cag);
        mna.update_capacitor_z_state(N027, N029, &mut self.v2b.cak);
        mna.update_capacitor_z_state(N028, N029, &mut self.v2b.cgk);

        mna.x[N041]
    }
}

#[cfg(test)]
mod stage2 {
    use super::*;

    #[test]
    fn s2() {
        let mut c = Stage2::new();
        c.circuit.set_channel(Channel::Lead);

        let inputs = [0.0, 50.0, 400.0];
        let mut outputs = [0.0, 0.0, 0.0];
        for i in 0..3 {
            outputs[i] = c.process(inputs[i]);
        }
        #[cfg(feature = "stats")] c.mna.print_stats("stage 2", 3.0);
        println!("{inputs:?} => {outputs:?}");
        println!("N016: {:.2}", c.mna.x[N016]);
    }
}
