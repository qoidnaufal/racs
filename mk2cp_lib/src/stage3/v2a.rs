use components::triode::*;
use math::vector::VecF;
use math::vecf;
use mna::block::*;
use mna::state::*;

use crate::VC;

const V_N002: usize = 0;
const V_N021: usize = 1;
const V_N036: usize = 2;
const V_P001: usize = 3;
const V_N022: usize = 4;
// const V_N024: usize = 5;
const V_N032: usize = 5;
const V_N023: usize = 6;
const V_N006: usize = 7;

const NS: usize = 8;
const VS: usize = 2;
const M: usize = NS + VS;
const LEN: usize = M * M;

math::create_vec!(CapZState => [f64; 4]);
// math::create_vec!(CapZState => [f64; 1]);
mna::sub_circuit!(MixerStage, V2A, NS, VS);

pub struct V2A {
    pub r16: f64,
    pub r13: f64,
    pub r105: f64,
    pub r102: f64,
    pub r101: f64,
    pub r12: f64,
    pub r103: f64,

    // pub r_lead_master: f64,
    // pub r_switch: f64,

    pub c9: f64,

    pub cap_z_state: CapZState,
    pub v2a: TriodeModel,
}

// const R_LEAD_MASTER: f64 = 250e3;

// impl V2A {
//     pub fn pull_lead_master(&mut self, active: bool) {
//         if active {
//             self.r_switch = 1.0
//         } else {
//             self.r_switch = 1e12
//         }
//     }

//     pub fn lead_master(&mut self, val: f64) {
//         self.r_lead_master = (R_LEAD_MASTER * val).max(1e-12);
//     }
// }

impl Block<NS, VS, M, LEN> for V2A {
    const INIT: Self = Self {
        r16: 1.5e3,
        r13: 100e3,
        r105: 47e3,
        r102: 150e3,
        r101: 4.7e3,
        r12: 2.2e3,
        r103: 47e3,

        // r_lead_master: R_LEAD_MASTER * 0.75,
        // r_switch: 1e-3,

        c9: 0.047e-6,
        cap_z_state: vecf!(),
        v2a: TriodeModel::Rsd1,
    };

    fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
        mna.stamp_voltage_source_a(V_N002, GND, 0);
        mna.stamp_voltage_source_a(V_N006, GND, 1);

        mna.stamp_resistor_linear(V_N036, GND, self.r16);
        mna.stamp_resistor_linear(V_N032, GND, self.r101);
        mna.stamp_resistor_linear(V_N023, GND, self.r103);

        mna.stamp_resistor_linear(V_N006, V_N021, self.r13);
        mna.stamp_resistor_linear(V_P001, V_N022, self.r105);
        mna.stamp_resistor_linear(V_N022, V_N032, self.r102);
        mna.stamp_resistor_linear(V_N032, V_N023, self.r12);

        // mna.stamp_resistor_linear(V_N022, V_N024, self.r_lead_master);
        // mna.stamp_resistor_linear(V_N024, GND, self.r_switch);

        mna.stamp_capacitor_a(V_N021, V_P001, self.c9);

        mna.stamp_capacitor_a(V_N002, V_N036, CGK);
        mna.stamp_capacitor_a(V_N021, V_N002, CAG);
        mna.stamp_capacitor_a(V_N021, V_N036, CAK);
    }

    fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_voltage_source_b(1, VC);

        mna.stamp_capacitor_b(V_N021, V_P001, self.cap_z_state[0]);

        mna.stamp_capacitor_b(V_N002, V_N036, self.cap_z_state[1]); // cgk
        mna.stamp_capacitor_b(V_N021, V_N002, self.cap_z_state[2]); // cag
        mna.stamp_capacitor_b(V_N021, V_N036, self.cap_z_state[3]); // cak
    }

    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
        let v_p = x[V_N021] - x[V_N036];
        let v_g = x[V_N002] - x[V_N036];

        let ts = self.v2a.calc(v_p, v_g);

        let i_p = ts.ip - ts.g_plate * v_p - ts.g_m * v_g;
        let i_g = ts.ig - ts.g_grid * v_g;

        mna.stamp_current_source(V_N021, V_N036, i_p);
        mna.stamp_current_source(V_N002, V_N036, i_g);

        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(V_N021, V_N036, ts.g_plate);
            mna.stamp_conductance(V_N002, V_N036, ts.g_grid);
            mna.stamp_transconductance(V_N021, V_N002, V_N036, ts.g_m);
        }
    }

    fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) -> f64 {
        mna.solve(self, v_in);

        mna.update_capacitor_state(mna.x[V_N021], mna.x[V_P001], self.c9, &mut self.cap_z_state[0]);

        mna.update_capacitor_state(mna.x[V_N002], mna.x[V_N036], CGK, &mut self.cap_z_state[1]);
        mna.update_capacitor_state(mna.x[V_N021], mna.x[V_N002], CAG, &mut self.cap_z_state[2]);
        mna.update_capacitor_state(mna.x[V_N021], mna.x[V_N036], CAK, &mut self.cap_z_state[3]);

        mna.x[V_N023]
    }
}
