use math::matrix::Matrix;
use mna::circuit::*;
use mna::state::NonLinearState;
use mna::components::triode::*;
use mna::components::linear::*;

use crate::VC;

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

pub struct Stage3 {
    pub lead_master: VariResistor,
    pub master: VariResistor,

    pub c26: Capacitor,
    pub c31: Capacitor,
    pub c32: Capacitor,
    pub c33: Capacitor,
    pub c34: Capacitor,

    pub v2a_cag: Capacitor,
    pub v2a_cak: Capacitor,
    pub v2a_cgk: Capacitor,

    pub v2b_cag: Capacitor,
    pub v2b_cak: Capacitor,
    pub v2b_cgk: Capacitor,

    pub lead: bool,
    pub deep: bool,

    pub v2a: TriodeModel,
    pub v2b: TriodeModel,
}

const R_MASTER: f64 = 1e6;
const R_LEAD_MASTER: f64 = 250e3;

impl Stage3 {
    pub fn set_master(&mut self, val: f64) {
        self.master.update(R_MASTER, val);
    }

    pub fn set_lead_master(&mut self, val: f64) {
        self.lead_master.update(R_LEAD_MASTER, val);
    }

    pub fn deep(&mut self, active: bool) {
        self.deep = active
    }

    pub fn lead_channel(&mut self, active: bool) {
        self.lead = active
    }

    pub fn set_v2a(&mut self, model: TriodeModel) {
        self.v2a = model
    }

    pub fn set_v2b(&mut self, model: TriodeModel) {
        self.v2b = model
    }
}

impl Mna for Stage3 {
    type State = NonLinearState<NODES, ELEM, LEN>;

    fn new(sample_rate: f64) -> Self {
        Self {
            lead_master: VariResistor::new(R_LEAD_MASTER, 0.5),
            master: VariResistor::new(R_MASTER, 0.5),

            c26: Capacitor::new(0.047e-6, sample_rate),
            c31: Capacitor::new(22e-6, sample_rate),   // 22e-6 / 15e-6
            c32: Capacitor::new(0.47e-6, sample_rate),
            c33: Capacitor::new(500e-12, sample_rate),
            c34: Capacitor::new(0.047e-6, sample_rate),

            v2a_cag: Capacitor::cag_triode(sample_rate),
            v2a_cak: Capacitor::cak_triode(sample_rate),
            v2a_cgk: Capacitor::cgk_triode(sample_rate),

            v2b_cag: Capacitor::cag_triode(sample_rate),
            v2b_cak: Capacitor::cak_triode(sample_rate),
            v2b_cgk: Capacitor::cgk_triode(sample_rate),

            lead: true,
            deep: true,

            v2a: TriodeModel::Rsd1,
            v2b: TriodeModel::Rsd1,
        }
    }

    fn stamp_resistors(&self, state: &mut Self::State) {
        const RESISTORS: Matrix<LEN, ELEM> = mna::build_resistor!(
            ELEM, NODES, {
                r24: 1.5e3 => (N032,),
                r25: 100e3 => (N043, N031),
                r26: 47e3  => (N033, N034),
                r27: 150e3 => (N034, N036),
                r28: 2.2e3 => (N036, N037),
                r29: 4.7e3 => (N036,),
                r30: 47e3  => (N037,),
                r31: 68e3  => (N040,),
                r32: 1e3   => (N039,),
                r33: 120e3 => (N043, N038),
                r34: 15e3  => (N041, N042), // 22e3 / 15e3
            }
        );
        state.set_resistors(RESISTORS);
    }

    fn update_sample_rate(&mut self, new: f64, old: f64) {
        self.c26.update_sample_rate(new, old);
        self.c31.update_sample_rate(new, old);
        self.c32.update_sample_rate(new, old);
        self.c33.update_sample_rate(new, old);
        self.c34.update_sample_rate(new, old);

        self.v2a_cag.update_sample_rate(new, old);
        self.v2a_cak.update_sample_rate(new, old);
        self.v2a_cgk.update_sample_rate(new, old);

        self.v2b_cag.update_sample_rate(new, old);
        self.v2b_cak.update_sample_rate(new, old);
        self.v2b_cgk.update_sample_rate(new, old);
    }

    #[inline]
    fn stamp_linear(&self, state: &mut Self::State) {
        state.stamp_voltage_source_a_gnd(N030, 0);
        state.stamp_voltage_source_a_gnd(N043, 1);

        state.stamp_switch_ideal_gnd(N035, SWITCHES, 0, self.lead);
        state.stamp_switch_ideal_gnd(N040, SWITCHES, 1, self.deep);

        state.stamp_vari_resistor(N034, N035, &self.lead_master);
        state.stamp_vari_resistor_gnd(N042, &self.master);

        state.stamp_capacitor(N031, N033, &self.c26);
        state.stamp_capacitor(N039, N040, &self.c31);
        state.stamp_capacitor_gnd(N039, &self.c32);
        state.stamp_capacitor(N043, N038, &self.c33);
        state.stamp_capacitor(N038, N041, &self.c34);

        state.stamp_capacitor(N031, N030, &self.v2a_cag);
        state.stamp_capacitor(N031, N032, &self.v2a_cak);
        state.stamp_capacitor(N030, N032, &self.v2a_cgk);

        state.stamp_capacitor(N038, N037, &self.v2b_cag);
        state.stamp_capacitor(N038, N039, &self.v2b_cak);
        state.stamp_capacitor(N037, N039, &self.v2b_cgk);
    }

    #[inline]
    fn stamp_reactive_state(&self, state: &mut Self::State) {
        state.stamp_capacitor_z_state(N031, N033, &self.c26);
        state.stamp_capacitor_z_state(N039, N040, &self.c31);
        state.stamp_capacitor_z_state_gnd(N039, &self.c32);
        state.stamp_capacitor_z_state(N038, N041, &self.c34);
        state.stamp_capacitor_z_state(N043, N038, &self.c33);

        state.stamp_capacitor_z_state(N031, N030, &self.v2a_cag);
        state.stamp_capacitor_z_state(N031, N032, &self.v2a_cak);
        state.stamp_capacitor_z_state(N030, N032, &self.v2a_cgk);

        state.stamp_capacitor_z_state(N038, N037, &self.v2b_cag);
        state.stamp_capacitor_z_state(N038, N039, &self.v2b_cak);
        state.stamp_capacitor_z_state(N037, N039, &self.v2b_cgk);
    }

    fn set_input(&self, state: &mut Self::State, input: f64) {
        state.set_input(0, input);
        state.set_input(1, VC);
    }

    #[inline]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear(&self, state: &mut Self::State) {
        let vg_2a = state.next_x[N030];
        let vp_2a = state.next_x[N031];
        let vk_2a = state.next_x[N032];

        let vg_2b = state.next_x[N037];
        let vp_2b = state.next_x[N038];
        let vk_2b = state.next_x[N039];

        let TriodeSimdOutput {
            ig,
            ip,
            g_grid,
            g_plate,
            g_m,
        } = TriodeSimdOutput::calc_simd_2(
            self.v2a, self.v2b,
            [vp_2a - vk_2a, vp_2b - vk_2b],
            [vg_2a - vk_2a, vg_2b - vk_2b],
        );

        let i_g2a_lin = ig[0] - g_grid[0] * (vg_2a - vk_2a);
        let i_p2a_lin = ip[0] - g_plate[0] * (vp_2a - vk_2a) - g_m[0] * (vg_2a - vk_2a);
        let i_g2b_lin = ig[1] - g_grid[1] * (vg_2b - vk_2b);
        let i_p2b_lin = ip[1] - g_plate[1] * (vp_2b - vk_2b) - g_m[1] * (vg_2b - vk_2b);

        state.stamp_current_source(N030, N032, i_g2a_lin);
        state.stamp_current_source(N031, N032, i_p2a_lin);
        state.stamp_current_source(N037, N039, i_g2b_lin);
        state.stamp_current_source(N038, N039, i_p2b_lin);

        state.stamp_triode_conductance(N030, N031, N032, g_grid[0], g_plate[0], g_m[0]);
        state.stamp_triode_conductance(N037, N038, N039, g_grid[1], g_plate[1], g_m[1]);
    }

    #[inline]
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear(&self, state: &mut Self::State) {
        let vp_2a = state.next_x[N031];
        let vg_2a = state.next_x[N030];
        let vk_2a = state.next_x[N032];

        let vp_2b = state.next_x[N038];
        let vg_2b = state.next_x[N037];
        let vk_2b = state.next_x[N039];

        let s2a = self.v2a.calc(vp_2a - vk_2a, vg_2a - vk_2a);
        let s2b = self.v2b.calc(vp_2b - vk_2b, vg_2b - vk_2b);

        let i_p2a_lin = s2a.ip - s2a.g_plate * (vp_2a - vk_2a) - s2a.g_m * (vg_2a - vk_2a);
        let i_g2a_lin = s2a.ig - s2a.g_grid * (vg_2a - vk_2a);
        let i_p2b_lin = s2b.ip - s2b.g_plate * (vp_2b - vk_2b) - s2b.g_m * (vg_2b - vk_2b);
        let i_g2b_lin = s2b.ig - s2b.g_grid * (vg_2b - vk_2b);

        state.stamp_current_source(N031, N032, i_p2a_lin);
        state.stamp_current_source(N030, N032, i_g2a_lin);
        state.stamp_current_source(N038, N039, i_p2b_lin);
        state.stamp_current_source(N037, N039, i_g2b_lin);

        state.stamp_triode_conductance(N030, N031, N032, s2a.g_grid, s2a.g_plate, s2a.g_m);
        state.stamp_triode_conductance(N037, N038, N039, s2b.g_grid, s2b.g_plate, s2b.g_m);
    }

    #[inline]
    fn process(&mut self, state: &mut Self::State) -> f64 {
        state.solve(self, N030);

        state.update_capacitor_z_state(N031, N033, &mut self.c26);
        state.update_capacitor_z_state(N039, N040, &mut self.c31);
        state.update_capacitor_z_state_gnd(N039, &mut self.c32);
        state.update_capacitor_z_state(N038, N041, &mut self.c34);
        state.update_capacitor_z_state(N043, N038, &mut self.c33);

        state.update_capacitor_z_state(N030, N032, &mut self.v2a_cgk);
        state.update_capacitor_z_state(N031, N030, &mut self.v2a_cag);
        state.update_capacitor_z_state(N031, N032, &mut self.v2a_cak);

        state.update_capacitor_z_state(N037, N039, &mut self.v2b_cgk);
        state.update_capacitor_z_state(N038, N037, &mut self.v2b_cag);
        state.update_capacitor_z_state(N038, N039, &mut self.v2b_cak);

        state.x[N042]
    }
}
