use components::triode::*;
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

    pub r10: f64,
    pub r11: f64,
    pub r12: f64,

    pub c10: f64,
    pub c11: f64,
    pub c12: f64,

    // ============================
    // Lead path
    // ============================

    pub r13: f64,
    pub r14: f64,
    pub r15: f64,
    pub r16: f64,
    pub r17: f64,
    pub r18: f64,
    pub r19: f64,
    pub r20: f64,
    pub r21: f64,
    pub r22: f64,
    pub r23: f64,

    pub rtop_lead_drive: f64,
    pub rbot_lead_drive: f64,

    pub c14: f64,
    pub c15: f64,
    pub c17: f64,
    pub c18: f64,
    pub c19: f64,
    pub c20: f64,
    pub c21: f64,
    pub c22: f64,
    pub c23: f64,

    pub cap_z_state: CapZState,

    pub channel: Channel,
    pub bright_lead: bool,
    cached_x: VecF<CACHE>,
    cache_index: Option<usize>,

    pub v2a: TriodeModel,
    pub v2b: TriodeModel,
}

impl V2AV2B {
    #[inline]
    pub fn set_lead_drive(&mut self, val: f64) -> bool {
        self.rtop_lead_drive = (R_LEAD_DRIVE * (1.0 - val)).max(1e-3);
        self.rbot_lead_drive = (R_LEAD_DRIVE * val).max(1e-3);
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
        r10: 100e3,
        r11: 3.3e6,
        r12: 680e3,

        c10: 0.047e-6,
        c11: 20e-12,
        c12: 47e-12,

        // ============================
        // Lead path
        // ============================
        r13: 680e3,
        r14: 475e3,
        r15: 1.5e3,
        r16: 82e3,
        r17: 270e3,
        r18: 68e3,
        r19: 270e3,
        r20: 22e3,
        r21: 3.3e3,
        r22: 220e3,
        r23: 100e3,

        rtop_lead_drive: R_LEAD_DRIVE * (1.0 - 0.7),
        rbot_lead_drive: R_LEAD_DRIVE * 0.7,

        c14: 120e-12,
        c15: 2.2e-6,
        c17: 0.022e-6,
        c18: 1000e-12,
        c19: 500e-12,
        c20: 0.22e-6,
        c21: 0.047e-6,
        c22: 250e-12,
        c23: 500e-12,

        cap_z_state: vecf!(),

        channel: Channel::Lead,
        bright_lead: true,
        cached_x: vecf!(),
        cache_index: None,

        v2a: TriodeModel::Rsd1,
        v2b: TriodeModel::Rsd1,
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

        mna.stamp_resistor_gnd(N015, self.r10);
        mna.stamp_resistor(N015, N041, self.r11);
        mna.stamp_resistor(N041, N022, self.r12);

        mna.stamp_capacitor(N012, N015, self.c10);
        mna.stamp_capacitor(N015, N041, self.c11);
        mna.stamp_capacitor_gnd(N041, self.c12);

        // ================================================================
        // Lead path
        // ================================================================

        mna.stamp_resistor(N016, N017, self.r13);
        mna.stamp_resistor_gnd(N025, self.r14);
        mna.stamp_resistor_gnd(N026, self.r15);
        mna.stamp_resistor(N018, N024, self.r16);
        mna.stamp_resistor(N019, N028, self.r17);
        mna.stamp_resistor_gnd(N028, self.r18);
        mna.stamp_resistor(N018, N027, self.r19);
        mna.stamp_resistor_gnd(N023, self.r20);
        mna.stamp_resistor_gnd(N029, self.r21);
        mna.stamp_resistor(N020, N021, self.r22);
        mna.stamp_resistor_gnd(N021, self.r23);

        mna.stamp_resistor(N017, N025, self.rtop_lead_drive);
        mna.stamp_resistor_gnd(N025, self.rbot_lead_drive);

        mna.stamp_capacitor(N026, N025, self.c14);
        mna.stamp_capacitor_gnd(N026, self.c15);
        mna.stamp_capacitor(N024, N019, self.c17);
        mna.stamp_capacitor_gnd(N028, self.c18);
        mna.stamp_capacitor(N018, N027, self.c19);
        mna.stamp_capacitor(N029, N023, self.c20);
        mna.stamp_capacitor(N027, N020, self.c21);
        mna.stamp_capacitor(N020, N021, self.c22);
        mna.stamp_capacitor_gnd(N021, self.c23);

        mna.stamp_capacitor(N024, N025, CAG);
        mna.stamp_capacitor(N024, N026, CAK);
        mna.stamp_capacitor(N025, N026, CGK);

        mna.stamp_capacitor(N027, N028, CAG);
        mna.stamp_capacitor(N027, N029, CAK);
        mna.stamp_capacitor(N028, N029, CGK);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_voltage_source_b(1, VC);

        // ================================================================
        // Rhythm path
        // ================================================================

        mna.stamp_capacitor_z_state(N012, N015, self.cap_z_state[0]);  // self.c10
        mna.stamp_capacitor_z_state(N015, N041, self.cap_z_state[1]);  // self.c11
        mna.stamp_capacitor_z_state_gnd(N041, self.cap_z_state[2]);    // self.c12

        // ================================================================
        // Lead path
        // ================================================================

        mna.stamp_capacitor_z_state(N026, N025, self.cap_z_state[3]);  // self.c14
        mna.stamp_capacitor_z_state_gnd(N026, self.cap_z_state[4]);    // self.c15
        mna.stamp_capacitor_z_state(N024, N019, self.cap_z_state[5]);  // self.c17
        mna.stamp_capacitor_z_state_gnd(N028, self.cap_z_state[6]);    // self.c18
        mna.stamp_capacitor_z_state(N018, N027, self.cap_z_state[7]);  // self.c19
        mna.stamp_capacitor_z_state(N029, N023, self.cap_z_state[8]);  // self.c20
        mna.stamp_capacitor_z_state(N027, N020, self.cap_z_state[9]);  // self.c21
        mna.stamp_capacitor_z_state(N020, N021, self.cap_z_state[10]); // self.c22
        mna.stamp_capacitor_z_state_gnd(N021, self.cap_z_state[11]);   // self.c23

        mna.stamp_capacitor_z_state(N024, N025, self.cap_z_state[12]); // Triode::CAG
        mna.stamp_capacitor_z_state(N024, N026, self.cap_z_state[13]); // Triode::CAK
        mna.stamp_capacitor_z_state(N025, N026, self.cap_z_state[14]); // Triode::CGK

        mna.stamp_capacitor_z_state(N027, N028, self.cap_z_state[15]); // Triode::CAG
        mna.stamp_capacitor_z_state(N027, N029, self.cap_z_state[16]); // Triode::CAK
        mna.stamp_capacitor_z_state(N028, N029, self.cap_z_state[17]); // Triode::CGK
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear_b(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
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
        } = Triode::calc_simd_2(
            self.v2a,
            self.v2b,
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
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear_ab(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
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
        } = Triode::calc_simd_2(
            self.v2a,
            self.v2b,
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
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear_with_lu(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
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
        } = Triode::calc_simd_2(
            self.v2a,
            self.v2b,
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

        mna.stamp_conductance_with_lu(N024, N026, g_plate[0]);
        mna.stamp_conductance_with_lu(N025, N026, g_grid[0]);
        mna.stamp_transconductance_with_lu(N024, N025, N026, g_m[0]);

        mna.stamp_conductance_with_lu(N027, N029, g_plate[1]);
        mna.stamp_conductance_with_lu(N028, N029, g_grid[1]);
        mna.stamp_transconductance_with_lu(N027, N028, N029, g_m[1]);
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear_b(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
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
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear_ab(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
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
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear_with_lu(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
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

        mna.stamp_conductance_with_lu(N024, N026, ts_2a.g_plate);
        mna.stamp_conductance_with_lu(N025, N026, ts_2a.g_grid);
        mna.stamp_transconductance_with_lu(N024, N025, N026, ts_2a.g_m);

        mna.stamp_conductance_with_lu(N027, N029, ts_2b.g_plate);
        mna.stamp_conductance_with_lu(N028, N029, ts_2b.g_grid);
        mna.stamp_transconductance_with_lu(N027, N028, N029, ts_2b.g_m);
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) -> f64 {
        self.swap_state_if_necessary(mna);
        mna.solve(self, v_in, N024);

        // ================================================================
        // Rhythm path
        // ================================================================

        mna.update_capacitor_z_state(mna.x[N012], mna.x[N015], self.c10, &mut self.cap_z_state[0]);
        mna.update_capacitor_z_state(mna.x[N015], mna.x[N041], self.c11, &mut self.cap_z_state[1]);
        mna.update_capacitor_z_state_gnd(mna.x[N041], self.c12, &mut self.cap_z_state[2]);

        // ================================================================
        // Lead path
        // ================================================================

        mna.update_capacitor_z_state(mna.x[N026], mna.x[N025], self.c14, &mut self.cap_z_state[3]);
        mna.update_capacitor_z_state_gnd(mna.x[N026], self.c15, &mut self.cap_z_state[4]);
        mna.update_capacitor_z_state(mna.x[N024], mna.x[N019], self.c17, &mut self.cap_z_state[5]);
        mna.update_capacitor_z_state_gnd(mna.x[N028], self.c18, &mut self.cap_z_state[6]);
        mna.update_capacitor_z_state(mna.x[N018], mna.x[N027], self.c19, &mut self.cap_z_state[7]);
        mna.update_capacitor_z_state(mna.x[N029], mna.x[N023], self.c20, &mut self.cap_z_state[8]);
        mna.update_capacitor_z_state(mna.x[N027], mna.x[N020], self.c21, &mut self.cap_z_state[9]);
        mna.update_capacitor_z_state(mna.x[N020], mna.x[N021], self.c22, &mut self.cap_z_state[10]);
        mna.update_capacitor_z_state_gnd(mna.x[N021], self.c23, &mut self.cap_z_state[11]);

        mna.update_capacitor_z_state(mna.x[N024], mna.x[N025], CAG, &mut self.cap_z_state[12]);
        mna.update_capacitor_z_state(mna.x[N024], mna.x[N026], CAK, &mut self.cap_z_state[13]);
        mna.update_capacitor_z_state(mna.x[N025], mna.x[N026], CGK, &mut self.cap_z_state[14]);

        mna.update_capacitor_z_state(mna.x[N027], mna.x[N028], CAG, &mut self.cap_z_state[15]);
        mna.update_capacitor_z_state(mna.x[N027], mna.x[N029], CAK, &mut self.cap_z_state[16]);
        mna.update_capacitor_z_state(mna.x[N028], mna.x[N029], CGK, &mut self.cap_z_state[17]);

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
