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

    capacitors: Capacitors,

    pub lead: bool,
    pub deep: bool,

    pub v2a: TriodeModel,
    pub v2b: TriodeModel,
    triode_params: TriodeParams<2>,
}

const R_MASTER: f64 = 100e3;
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
        self.v2a = model;
        self.triode_params.update(model, 0);
    }

    pub fn set_v2b(&mut self, model: TriodeModel) {
        self.v2b = model;
        self.triode_params.update(model, 1);
    }
}

mna::build_capacitors!(
    Capacitors, NonLinearState, NODES, ELEM, LEN, {
        c26: 0.047e-6 => (N031, N033),
        c31: 0.47e-6  => (N039,),
        c32: 15e-6    => (N039, N040), // 22e-6 or 15e-6
        c33: 0.047e-6 => (N038, N041),
        // c34: 500e-12  => (N043, N038), // kinda important to provide stability for the graph-eq section
        // c35: 120e-12  => (N039, N037),

        v2a_cag: CAG  => (N031, N030),
        v2a_cak: CAK  => (N031, N032),
        v2a_cgk: CGK  => (N030, N032),

        v2b_cag: CAG  => (N038, N037),
        v2b_cak: CAK  => (N038, N039),
        v2b_cgk: CGK  => (N037, N039),
    }
);

impl Mna for Stage3 {
    type State = NonLinearState<NODES, ELEM, LEN>;

    fn new(sample_rate: f64) -> Self {
        Self {
            lead_master: VariResistor::new(R_LEAD_MASTER, 0.5),
            master: VariResistor::new(R_MASTER, 0.5),

            capacitors: Capacitors::new(sample_rate),

            lead: true,
            deep: true,

            v2a: TriodeModel::Rsd1,
            v2b: TriodeModel::Rsd1,
            triode_params: TriodeParams::new_x2(TriodeModel::Rsd1, TriodeModel::Rsd1),
        }
    }

    fn stamp_resistors(&self, state: &mut Self::State) {
        const RESISTORS: Matrix<LEN, ELEM> = mna::build_resistor!(
            ELEM, NODES, {
                r24: 1.5e3 => (N032,),
                r25: 100e3 => (N043, N031),
                r26: 47e3  => (N033, N034),
                r27: 150e3 => (N034, N036),
                r28: 3.3e3 => (N036, N037), // 2.2k or 3.3k
                r29: 4.7e3 => (N036,),
                r30: 47e3  => (N037,),
                r31: 15e3  => (N040,),      // 68k or 15k
                r32: 1.5e3 => (N039,),      // 1k or 1.5k
                r33: 120e3 => (N043, N038),
                r34: 22e3  => (N041, N042), // voltage divider resistor 22e3 / 15e3
            }
        );
        state.set_resistors(RESISTORS);
    }

    fn update_sample_rate(&mut self, new: f64, old: f64) {
        self.capacitors.update_sample_rate(new, old);
    }

    #[inline]
    fn stamp_linear(&self, state: &mut Self::State) {
        state.stamp_voltage_source_a_gnd(N030, 0);
        state.stamp_voltage_source_a_gnd(N043, 1);

        state.stamp_switch_ideal_gnd(N035, SWITCHES, 0, self.lead);
        state.stamp_switch_ideal_gnd(N040, SWITCHES, 1, self.deep);

        state.stamp_vari_resistor(N034, N035, &self.lead_master);
        state.stamp_vari_resistor_gnd(N042, &self.master);

        self.capacitors.stamp(state);
    }

    #[inline]
    fn stamp_reactive_state(&self, state: &mut Self::State) {
        self.capacitors.stamp_z_state(state);
    }

    fn set_input(&self, state: &mut Self::State, input: f64) {
        state.set_input(0, input);
        state.set_input(1, VC);
    }

    #[inline]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear(&self, state: &mut Self::State) {
        let TriodeSimdOutput {
            ig_eq,
            ip_eq,
            g_grid,
            g_plate,
            g_m,
        } = TriodeSimdOutput::calc_simd_2(
            &self.triode_params,
            [state.next_x[N031], state.next_x[N038]],
            [state.next_x[N030], state.next_x[N037]],
            [state.next_x[N032], state.next_x[N039]],
        );

        // let i_g2a_lin = ig[0] - g_grid[0] * (vg_2a - vk_2a);
        // let i_p2a_lin = ip[0] - g_plate[0] * (vp_2a - vk_2a) - g_m[0] * (vg_2a - vk_2a);
        // let i_g2b_lin = ig[1] - g_grid[1] * (vg_2b - vk_2b);
        // let i_p2b_lin = ip[1] - g_plate[1] * (vp_2b - vk_2b) - g_m[1] * (vg_2b - vk_2b);

        state.stamp_current_source(N030, N032, ig_eq[0]);
        state.stamp_current_source(N031, N032, ip_eq[0]);
        state.stamp_current_source(N037, N039, ig_eq[1]);
        state.stamp_current_source(N038, N039, ip_eq[1]);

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
        self.capacitors.update_z_state(state);
        state.x[N042]
    }
}
