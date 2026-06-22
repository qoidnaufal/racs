use math::matrix::Matrix;
use mna::state2::MnaState2;
use mna::state2::Model;
use mna::state2::Circuit;
use mna::state2::{ReactiveBuilder, VariablesBuilder, ConstantStateBuilder};
use components::triode::{self, TriodeModel, TriodeSimdOutput};
use components::linear::*;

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

const NODES: usize = 14;
const VS: usize = 2;
const SWITCHES: usize = 2;
const NUM_X: usize = 13;

const R_MASTER: f64 = 1e6;
const R_LEAD_MASTER: f64 = 250e3;

// mna::build_reactive!(
//     NODES, ReactiveState,
//     c: 13 {
//         c26: 0.047e-6        => (N031, N033),
//         c31: 22e-6           => (N039, N040),           // 22e-6 / 15e-6
//         c32: 0.47e-6         => (N039,),
//         c33: 500e-12         => (N043, N038),
//         c34: 0.047e-6        => (N038, N041),

//         v2a_cag: triode::CAG => (N031, N030),
//         v2a_cak: triode::CAK => (N031, N032),
//         v2a_cgk: triode::CGK => (N030, N032),
//         v2b_cag: triode::CAG => (N038, N037),
//         v2b_cak: triode::CAK => (N038, N039),
//         v2b_cgk: triode::CGK => (N037, N039),
//     }
// );

mna::define_state!(Stage3, Stage3Inner, NODES, VS, SWITCHES, NUM_X);

pub struct Stage3Inner {
    pub lead_master: VariResistor,
    pub master: VariResistor,
    pub lead: bool,
    pub deep: bool,
    pub v2a: TriodeModel,
    pub v2b: TriodeModel,
}

impl Stage3Inner {
    pub fn set_lead_master(&mut self, scale: f64) {
        self.lead_master.update(R_LEAD_MASTER, scale);
    }

    pub fn set_master(&mut self, scale: f64) {
        self.master.update(R_MASTER, scale);
    }

    pub fn toggle_lead(&mut self, active: bool) {
        self.lead = active;
    }

    pub fn toggle_deep(&mut self, active: bool) {
        self.deep = active;
    }
}

impl Model<NODES, EXTRA, SWITCHES, NUM_X> for Stage3Inner {
    fn new() -> Self {
        Self {
            lead_master: VariResistor::new(R_LEAD_MASTER, 0.5),
            master: VariResistor::new(R_MASTER, 0.5),
            lead: true,
            deep: false,
            v2a: TriodeModel::Rsd1,
            v2b: TriodeModel::Rsd1,
        }
    }

    fn build_constant_state(&self, mut builder: ConstantStateBuilder<NODES, EXTRA, SWITCHES>) {
        const LEN: usize = NODES * NODES;
        const RESISTORS: Matrix<LEN, NODES> = mna::build_resistor!(
            NODES, {
                r24: 1.5e3  => (N032,),
                r25: 100e3  => (N043, N031),
                r26: 47e3   => (N033, N034),
                r27: 150e3  => (N034, N036),
                r28: 2.2e3  => (N036, N037),
                r29: 4.7e3  => (N036,),
                r30: 47e3   => (N037,),
                r31: 68e3   => (N040,),      // 68e3 / 15e3
                r32: 1e3    => (N039,),
                r33: 120e3  => (N043, N038),
                r34: 15e3   => (N041, N042), // 22e3 / 15e3
            }
        );

        builder.set_resistor_state(RESISTORS.as_slice());
        builder.stamp_voltage_source_incident(N030, 0);
        builder.stamp_voltage_source_incident(N043, 1);
        builder.set_power_supply(1, crate::VC);
        builder.finish();
    }

    fn build_reactive_state(&self, mut builder: ReactiveBuilder<'_, NODES, NUM_X>) {
        builder.stamp_capacitor(N031, N033, 0.047e-6);
        builder.stamp_capacitor(N039, N040, 22e-6);   // 22e-6 / 15e-6
        builder.stamp_capacitor_grounded(N039, 0.47e-6);
        builder.stamp_capacitor(N043, N038, 500e-12);
        builder.stamp_capacitor(N038, N041, 0.047e-6);
        builder.stamp_capacitor(N031, N030, triode::CAG);
        builder.stamp_capacitor(N031, N032, triode::CAK);
        builder.stamp_capacitor(N030, N032, triode::CGK);
        builder.stamp_capacitor(N038, N037, triode::CAG);
        builder.stamp_capacitor(N038, N039, triode::CAK);
        builder.stamp_capacitor(N037, N039, triode::CGK);
        builder.finish();
    }

    fn build_variables(&self, mut builder: VariablesBuilder<'_, NODES, EXTRA, SWITCHES>) {
        builder.stamp_switch_ideal_grounded(N035, self.lead);
        builder.stamp_switch_ideal_grounded(N040, self.deep);
        builder.stamp_var_resistor(N034, N035, self.lead_master.g);
        builder.stamp_var_resistor_grounded(N042, self.master.g);
        builder.finish();
    }

    fn stamp_non_linear(&self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_X>) {
        let vg_2a = mna.get_voltage(N030);
        let vp_2a = mna.get_voltage(N031);
        let vk_2a = mna.get_voltage(N032);

        let vg_2b = mna.get_voltage(N037);
        let vp_2b = mna.get_voltage(N038);
        let vk_2b = mna.get_voltage(N039);

        let TriodeSimdOutput {
            ig,
            ip,
            g_grid,
            g_plate,
            g_m,
        } = triode::calc_simd_2(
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

        mna.stamp_nl_conductance(N030, N031, N032, g_grid[0], g_plate[0], g_m[0]);
        mna.stamp_nl_conductance(N037, N038, N039, g_grid[1], g_plate[1], g_m[1]);
    }

    fn process(&self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_X>, v_in: f64) -> f64 {
        mna.set_input(0, v_in);
        mna.solve(self, N030);
        mna.get_voltage(N042)
    }
}
