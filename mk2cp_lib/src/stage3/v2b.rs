use components::triode::*;
use math::vector::VecF;
use math::vecf;
use mna::block::*;
use mna::state::*;

use crate::VC;

const V_N023: usize = 0;
const V_N031: usize = 1;
const V_N012: usize = 2;
const V_N013: usize = 3;
const V_N014: usize = 4;
const V_N006: usize = 5;
// const V_N015: usize = 6;

const NS: usize = 6;
const VS: usize = 2;
const M: usize = NS + VS;
const LEN: usize = M * M;

math::create_vec!(CapZState => [f64; 6]);
// math::create_vec!(CapZState => [f64; 3]);
mna::sub_circuit!(V2BStage, V2B, NS, VS);

pub struct V2B {
    // pub r20: f64,
    pub r104: f64,
    pub r19: f64,
    pub r106: f64,

    pub r_master: f64,

    pub c15: f64,
    pub c16: f64,
    pub c12: f64,

    pub cap_z_state: CapZState,

    pub v2b: TriodeModel,
}

const R_MASTER: f64 = 100e3;

impl V2B {
    // pub fn pull_deep(&mut self, active: bool) {
    //     if active {
    //         self.r20 = 1e-3
    //     } else {
    //         self.r20 = 15e3
    //     }
    // }

    pub fn set_master(&mut self, val: f64) {
        // let val = val * val;
        self.r_master = (R_MASTER * val).max(1e-3)
    }
}

impl Block<NS, VS, M, LEN> for V2B {
    const INIT: Self = Self {
        // r20: 1e-3,
        r104: 1e3,
        r19: 120e3,
        r106: 15e3,

        r_master: R_MASTER * (0.5 * 0.5),
        // r_master: R_MASTER * 0.5,

        // c15: 22e-6,
        c15: 15e-6,
        c16: 0.47e-6,
        c12: 0.047e-6,
        cap_z_state: vecf!(),
        v2b: TriodeModel::Rsd1,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
        mna.stamp_voltage_source_a(V_N023, GND, 0);
        mna.stamp_voltage_source_a(V_N006, GND, 1);

        // mna.stamp_resistor_linear(V_N015, GND, self.r20);
        mna.stamp_resistor_linear(V_N031, GND, self.r104);
        mna.stamp_resistor_linear(V_N006, V_N012, self.r19);
        mna.stamp_resistor_linear(V_N013, V_N014, self.r106);

        mna.stamp_resistor_linear(V_N014, GND, self.r_master);

        // mna.stamp_capacitor_a(V_N031, V_N015, self.c15);
        mna.stamp_capacitor_a(V_N031, GND, self.c15);
        mna.stamp_capacitor_a(V_N031, GND, self.c16);
        mna.stamp_capacitor_a(V_N012, V_N013, self.c12);

        mna.stamp_capacitor_a(V_N023, V_N031, CGK); // cgk
        mna.stamp_capacitor_a(V_N012, V_N023, CAG); // cag
        mna.stamp_capacitor_a(V_N012, V_N031, CAK); // cak
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_voltage_source_b(1, VC);

        // mna.stamp_capacitor_b(V_N031, V_N015, self.cap_z_state[0]);
        mna.stamp_capacitor_b(V_N031, GND, self.cap_z_state[0]);
        mna.stamp_capacitor_b(V_N031, GND, self.cap_z_state[1]);
        mna.stamp_capacitor_b(V_N012, V_N013, self.cap_z_state[2]);

        mna.stamp_capacitor_b(V_N023, V_N031, self.cap_z_state[3]); // cgk
        mna.stamp_capacitor_b(V_N012, V_N023, self.cap_z_state[4]); // cag
        mna.stamp_capacitor_b(V_N012, V_N031, self.cap_z_state[5]); // cak
    }

    #[inline(always)]
    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
        let v_p = x[V_N012];
        let v_g = x[V_N023];
        let v_k = x[V_N031];

        let ts = self.v2b.calc(v_p - v_k, v_g - v_k);

        let i_p = ts.ip - ts.g_plate * (v_p - v_k) - ts.g_m * (v_g - v_k);
        let i_g = ts.ig - ts.g_grid * (v_g - v_k);

        mna.stamp_current_source(V_N012, V_N031, i_p);
        mna.stamp_current_source(V_N023, V_N031, i_g);

        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(V_N012, V_N031, ts.g_plate);
            mna.stamp_conductance(V_N023, V_N031, ts.g_grid);
            mna.stamp_transconductance(V_N012, V_N023, V_N031, ts.g_m);
        }
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) -> f64 {
        mna.solve(self, v_in);

        // mna.update_capacitor_state(mna.x[V_N031], mna.x[V_N015], self.c15, &mut self.cap_z_state[0]);
        mna.update_capacitor_state(mna.x[V_N031], 0.0, self.c15, &mut self.cap_z_state[0]);
        mna.update_capacitor_state(mna.x[V_N031], 0.0, self.c16, &mut self.cap_z_state[1]);
        mna.update_capacitor_state(mna.x[V_N012], mna.x[V_N013], self.c12, &mut self.cap_z_state[2]);

        mna.update_capacitor_state(mna.x[V_N023], mna.x[V_N031], CGK, &mut self.cap_z_state[3]);
        mna.update_capacitor_state(mna.x[V_N012], mna.x[V_N023], CAG, &mut self.cap_z_state[4]);
        mna.update_capacitor_state(mna.x[V_N012], mna.x[V_N031], CAK, &mut self.cap_z_state[5]);

        mna.x[V_N014]
    }
}
