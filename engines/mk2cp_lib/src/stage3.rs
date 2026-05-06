use components::triode::*;
use math::vector::VecF;
use math::vecf;
use mna::circuit::*;
use mna::state::*;

use crate::VC3;

const N033: usize = 0;
const N034: usize = 1;
const N035: usize = 2;
const N036: usize = 3;
const N040: usize = 4;
const N041: usize = 5;
const N042: usize = 6;
const N043: usize = 7;

const N030: usize = 8;
const N031: usize = 9;
const N032: usize = 10;
const N037: usize = 11;
const N038: usize = 12;
const N039: usize = 13;

const SWITCHES: usize = 2;
const NODES: usize = 14 + SWITCHES;
const VS: usize = 2;
const ELEM: usize = NODES + VS;
const LEN: usize = ELEM * ELEM;

math::create_vec!(CapZState => [f64; 11]);
mna::tonestack!(Stage3, V2aV2b, NODES, VS);

pub struct V2aV2b {
    pub r24: f64,
    pub r25: f64,
    pub r26: f64,
    pub r27: f64,
    pub r28: f64,
    pub r29: f64,
    pub r30: f64,
    pub r31: f64,
    pub r32: f64,
    pub r33: f64,
    pub r34: f64,

    pub r_lead_master: f64,
    pub r_master: f64,

    pub c26: f64,
    pub c31: f64,
    pub c32: f64,
    pub c33: f64,
    pub c34: f64,

    pub lead: bool,
    pub deep: bool,

    pub cap_z_state: CapZState,
    pub v2a: TriodeModel,
    pub v2b: TriodeModel,
}

const R_MASTER: f64 = 1e5;
const R_LEAD_MASTER: f64 = 250e3;

impl V2aV2b {
    pub fn set_master(&mut self, val: f64) {
        self.r_master = (R_MASTER * val).max(1e-3)
    }

    pub fn set_lead_master(&mut self, val: f64) {
        self.r_lead_master = (R_LEAD_MASTER * val).max(1e-3)
    }

    pub fn deep(&mut self, active: bool) {
        self.deep = active
    }

    pub fn lead_channel(&mut self, active: bool) {
        self.lead = active
    }
}

impl Circuit<NODES, ELEM, LEN> for V2aV2b {
    const INIT: Self = Self {
        r24: 1.5e3,
        r25: 100e3,
        r26: 47e3,
        r27: 150e3,
        r28: 2.2e3,
        r29: 4.7e3,
        r30: 47e3,
        r31: 15e3,
        r32: 1e3,
        r33: 120e3,
        r34: 15e3,

        r_lead_master: R_LEAD_MASTER * 0.5,
        r_master: R_MASTER * 0.5,

        c26: 0.047e-6,
        c31: 15e-6,
        c32: 0.47e-6,
        c33: 500e-12,
        c34: 0.047e-6,

        lead: true,
        deep: true,

        cap_z_state: vecf!(),
        v2a: TriodeModel::Rsd1,
        v2b: TriodeModel::Rsd1,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        mna.stamp_voltage_source_a_gnd(N030, 0);
        mna.stamp_voltage_source_a_gnd(N043, 1);

        mna.stamp_switch_ideal_gnd(N035, SWITCHES, 0, self.lead);
        mna.stamp_switch_ideal_gnd(N040, SWITCHES, 1, self.deep);

        mna.stamp_resistor_gnd(N032, self.r24);
        mna.stamp_resistor(N043, N031, self.r25);
        mna.stamp_resistor(N033, N034, self.r26);
        mna.stamp_resistor(N034, N036, self.r27);
        mna.stamp_resistor(N036, N037, self.r28);
        mna.stamp_resistor_gnd(N036, self.r29);
        mna.stamp_resistor_gnd(N037, self.r30);
        mna.stamp_resistor_gnd(N040, self.r31);
        mna.stamp_resistor_gnd(N039, self.r32);
        mna.stamp_resistor(N043, N038, self.r33);
        mna.stamp_resistor(N041, N042, self.r34);

        mna.stamp_resistor(N034, N035, self.r_lead_master);
        mna.stamp_resistor_gnd(N042, self.r_master);

        mna.stamp_capacitor(N031, N033, self.c26);
        mna.stamp_capacitor(N039, N040, self.c31);
        mna.stamp_capacitor_gnd(N039, self.c32);
        mna.stamp_capacitor(N043, N038, self.c33);
        mna.stamp_capacitor(N038, N041, self.c34);

        mna.stamp_capacitor(N030, N032, CGK);
        mna.stamp_capacitor(N031, N030, CAG);
        mna.stamp_capacitor(N031, N032, CAK);

        mna.stamp_capacitor(N037, N039, CGK);
        mna.stamp_capacitor(N038, N037, CAG);
        mna.stamp_capacitor(N038, N039, CAK);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_voltage_source_b(1, VC3);

        mna.stamp_capacitor_z_state(N031, N033, self.cap_z_state[0]); // self.c26;
        mna.stamp_capacitor_z_state(N039, N040, self.cap_z_state[1]); // self.c31;
        mna.stamp_capacitor_z_state_gnd(N039, self.cap_z_state[2]);  // self.c32;
        mna.stamp_capacitor_z_state(N038, N041, self.cap_z_state[3]); // self.c34;

        mna.stamp_capacitor_z_state(N030, N032, self.cap_z_state[4]); // CGK;
        mna.stamp_capacitor_z_state(N031, N030, self.cap_z_state[5]); // CAG;
        mna.stamp_capacitor_z_state(N031, N032, self.cap_z_state[6]); // CAK;

        mna.stamp_capacitor_z_state(N037, N039, self.cap_z_state[7]); // CGK;
        mna.stamp_capacitor_z_state(N038, N037, self.cap_z_state[8]); // CAG;
        mna.stamp_capacitor_z_state(N038, N039, self.cap_z_state[9]); // CAK;

        mna.stamp_capacitor_z_state(N043, N038, self.cap_z_state[10]);
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear_b(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let vp_2a = x[N031];
        let vg_2a = x[N030];
        let vk_2a = x[N032];

        let vp_2b = x[N038];
        let vg_2b = x[N037];
        let vk_2b = x[N039];

        let SimdState {
            ig,
            ip,
            g_grid,
            g_plate,
            g_m,
        } = Triode::calc_simd_2(
            self.v2a, self.v2b,
            [vp_2a - vk_2a, vp_2b - vk_2b],
            [vg_2a - vk_2a, vg_2b - vk_2b],
        );

        let i_p2a_lin = ip[0] - g_plate[0] * (vp_2a - vk_2a) - g_m[0] * (vg_2a - vk_2a);
        let i_g2a_lin = ig[0] - g_grid[0] * (vg_2a - vk_2a);
        let i_p2b_lin = ip[1] - g_plate[1] * (vp_2b - vk_2b) - g_m[1] * (vg_2b - vk_2b);
        let i_g2b_lin = ig[1] - g_grid[1] * (vg_2b - vk_2b);

        mna.stamp_current_source(N031, N032, i_p2a_lin);
        mna.stamp_current_source(N030, N032, i_g2a_lin);
        mna.stamp_current_source(N038, N039, i_p2b_lin);
        mna.stamp_current_source(N037, N039, i_g2b_lin);
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear_ab(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let vp_2a = x[N031];
        let vg_2a = x[N030];
        let vk_2a = x[N032];

        let vp_2b = x[N038];
        let vg_2b = x[N037];
        let vk_2b = x[N039];

        let SimdState {
            ig,
            ip,
            g_grid,
            g_plate,
            g_m,
        } = Triode::calc_simd_2(
            self.v2a, self.v2b,
            [vp_2a - vk_2a, vp_2b - vk_2b],
            [vg_2a - vk_2a, vg_2b - vk_2b],
        );

        let i_p2a_lin = ip[0] - g_plate[0] * (vp_2a - vk_2a) - g_m[0] * (vg_2a - vk_2a);
        let i_g2a_lin = ig[0] - g_grid[0] * (vg_2a - vk_2a);
        let i_p2b_lin = ip[1] - g_plate[1] * (vp_2b - vk_2b) - g_m[1] * (vg_2b - vk_2b);
        let i_g2b_lin = ig[1] - g_grid[1] * (vg_2b - vk_2b);

        mna.stamp_current_source(N031, N032, i_p2a_lin);
        mna.stamp_current_source(N030, N032, i_g2a_lin);
        mna.stamp_current_source(N038, N039, i_p2b_lin);
        mna.stamp_current_source(N037, N039, i_g2b_lin);

        mna.stamp_conductance(N031, N032, g_plate[0]);
        mna.stamp_conductance(N030, N032, g_grid[0]);
        mna.stamp_transconductance(N031, N030, N032, g_m[0]);

        mna.stamp_conductance(N038, N039, g_plate[1]);
        mna.stamp_conductance(N037, N039, g_grid[1]);
        mna.stamp_transconductance(N038, N037, N039, g_m[1]);
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear_with_lu(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let vp_2a = x[N031];
        let vg_2a = x[N030];
        let vk_2a = x[N032];

        let vp_2b = x[N038];
        let vg_2b = x[N037];
        let vk_2b = x[N039];

        let SimdState {
            ig,
            ip,
            g_grid,
            g_plate,
            g_m,
        } = Triode::calc_simd_2(
            self.v2a, self.v2b,
            [vp_2a - vk_2a, vp_2b - vk_2b],
            [vg_2a - vk_2a, vg_2b - vk_2b],
        );

        let i_p2a_lin = ip[0] - g_plate[0] * (vp_2a - vk_2a) - g_m[0] * (vg_2a - vk_2a);
        let i_g2a_lin = ig[0] - g_grid[0] * (vg_2a - vk_2a);
        let i_p2b_lin = ip[1] - g_plate[1] * (vp_2b - vk_2b) - g_m[1] * (vg_2b - vk_2b);
        let i_g2b_lin = ig[1] - g_grid[1] * (vg_2b - vk_2b);

        mna.stamp_current_source(N031, N032, i_p2a_lin);
        mna.stamp_current_source(N030, N032, i_g2a_lin);
        mna.stamp_current_source(N038, N039, i_p2b_lin);
        mna.stamp_current_source(N037, N039, i_g2b_lin);

        mna.stamp_conductance_with_lu(N031, N032, g_plate[0]);
        mna.stamp_conductance_with_lu(N030, N032, g_grid[0]);
        mna.stamp_transconductance_with_lu(N031, N030, N032, g_m[0]);

        mna.stamp_conductance_with_lu(N038, N039, g_plate[1]);
        mna.stamp_conductance_with_lu(N037, N039, g_grid[1]);
        mna.stamp_transconductance_with_lu(N038, N037, N039, g_m[1]);
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear_b(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let vp_2a = x[N031];
        let vg_2a = x[N030];
        let vk_2a = x[N032];

        let vp_2b = x[N038];
        let vg_2b = x[N037];
        let vk_2b = x[N039];

        let s2a = self.v2a.calc(vp_2a - vk_2a, vg_2a - vk_2a);
        let s2b = self.v2b.calc(vp_2b - vk_2b, vg_2b - vk_2b);

        let i_p2a_lin = s2a.ip - s2a.g_plate * (vp_2a - vk_2a) - s2a.g_m * (vg_2a - vk_2a);
        let i_g2a_lin = s2a.ig - s2a.g_grid * (vg_2a - vk_2a);
        let i_p2b_lin = s2b.ip - s2b.g_plate * (vp_2b - vk_2b) - s2b.g_m * (vg_2b - vk_2b);
        let i_g2b_lin = s2b.ig - s2b.g_grid * (vg_2b - vk_2b);

        mna.stamp_current_source(N031, N032, i_p2a_lin);
        mna.stamp_current_source(N030, N032, i_g2a_lin);
        mna.stamp_current_source(N038, N039, i_p2b_lin);
        mna.stamp_current_source(N037, N039, i_g2b_lin);
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear_ab(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let vp_2a = x[N031];
        let vg_2a = x[N030];
        let vk_2a = x[N032];

        let vp_2b = x[N038];
        let vg_2b = x[N037];
        let vk_2b = x[N039];

        let s2a = self.v2a.calc(vp_2a - vk_2a, vg_2a - vk_2a);
        let s2b = self.v2b.calc(vp_2b - vk_2b, vg_2b - vk_2b);

        let i_p2a_lin = s2a.ip - s2a.g_plate * (vp_2a - vk_2a) - s2a.g_m * (vg_2a - vk_2a);
        let i_g2a_lin = s2a.ig - s2a.g_grid * (vg_2a - vk_2a);
        let i_p2b_lin = s2b.ip - s2b.g_plate * (vp_2b - vk_2b) - s2b.g_m * (vg_2b - vk_2b);
        let i_g2b_lin = s2b.ig - s2b.g_grid * (vg_2b - vk_2b);

        mna.stamp_current_source(N031, N032, i_p2a_lin);
        mna.stamp_current_source(N030, N032, i_g2a_lin);
        mna.stamp_current_source(N038, N039, i_p2b_lin);
        mna.stamp_current_source(N037, N039, i_g2b_lin);

        mna.stamp_conductance(N031, N032, s2a.g_plate);
        mna.stamp_conductance(N030, N032, s2a.g_grid);
        mna.stamp_transconductance(N031, N030, N032, s2a.g_m);

        mna.stamp_conductance(N038, N039, s2b.g_plate);
        mna.stamp_conductance(N037, N039, s2b.g_grid);
        mna.stamp_transconductance(N038, N037, N039, s2b.g_m);
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear_with_lu(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let vp_2a = x[N031];
        let vg_2a = x[N030];
        let vk_2a = x[N032];

        let vp_2b = x[N038];
        let vg_2b = x[N037];
        let vk_2b = x[N039];

        let s2a = self.v2a.calc(vp_2a - vk_2a, vg_2a - vk_2a);
        let s2b = self.v2b.calc(vp_2b - vk_2b, vg_2b - vk_2b);

        let i_p2a_lin = s2a.ip - s2a.g_plate * (vp_2a - vk_2a) - s2a.g_m * (vg_2a - vk_2a);
        let i_g2a_lin = s2a.ig - s2a.g_grid * (vg_2a - vk_2a);
        let i_p2b_lin = s2b.ip - s2b.g_plate * (vp_2b - vk_2b) - s2b.g_m * (vg_2b - vk_2b);
        let i_g2b_lin = s2b.ig - s2b.g_grid * (vg_2b - vk_2b);

        mna.stamp_current_source(N031, N032, i_p2a_lin);
        mna.stamp_current_source(N030, N032, i_g2a_lin);
        mna.stamp_current_source(N038, N039, i_p2b_lin);
        mna.stamp_current_source(N037, N039, i_g2b_lin);

        mna.stamp_conductance_with_lu(N031, N032, s2a.g_plate);
        mna.stamp_conductance_with_lu(N030, N032, s2a.g_grid);
        mna.stamp_transconductance_with_lu(N031, N030, N032, s2a.g_m);

        mna.stamp_conductance_with_lu(N038, N039, s2b.g_plate);
        mna.stamp_conductance_with_lu(N037, N039, s2b.g_grid);
        mna.stamp_transconductance_with_lu(N038, N037, N039, s2b.g_m);
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) -> f64 {
        mna.solve(self, v_in, N030);

        mna.update_capacitor_z_state(mna.x[N031], mna.x[N033], self.c26, &mut self.cap_z_state[0]);
        mna.update_capacitor_z_state(mna.x[N039], mna.x[N040], self.c31, &mut self.cap_z_state[1]);
        mna.update_capacitor_z_state_gnd(mna.x[N039], self.c32, &mut self.cap_z_state[2]);
        mna.update_capacitor_z_state(mna.x[N038], mna.x[N041], self.c34, &mut self.cap_z_state[3]);

        mna.update_capacitor_z_state(mna.x[N030], mna.x[N032], CGK, &mut self.cap_z_state[4]);
        mna.update_capacitor_z_state(mna.x[N031], mna.x[N030], CAG, &mut self.cap_z_state[5]);
        mna.update_capacitor_z_state(mna.x[N031], mna.x[N032], CAK, &mut self.cap_z_state[6]);

        mna.update_capacitor_z_state(mna.x[N037], mna.x[N039], CGK, &mut self.cap_z_state[7]);
        mna.update_capacitor_z_state(mna.x[N038], mna.x[N037], CAG, &mut self.cap_z_state[8]);
        mna.update_capacitor_z_state(mna.x[N038], mna.x[N039], CAK, &mut self.cap_z_state[9]);

        mna.update_capacitor_z_state(mna.x[N043], mna.x[N038], self.c33, &mut self.cap_z_state[10]);

        mna.x[N042]
    }
}
