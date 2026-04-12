use math::{vecf, create_vec, vector::VecF};
use mna::{block::*, state::*, sub_circuit};
use components::triode::*;

use crate::VC;

const V_N012: usize = 0;
const V_N023: usize = 1;
const V_N031: usize = 2;
const V_N006: usize = 3;
const V_N013: usize = 4;
const V_N014: usize = 5;

const NS: usize = 6;
const VS: usize = 2;
const M: usize = NS + VS;
const LEN: usize = M * M;

sub_circuit!(V2BStage, V2B, 6, 2);
create_vec!(CapZState => [f64; 6]);
// create_vec!(CapZState => [f64; 3]);

pub struct V2B {
    pub r19: f64,
    pub r104: f64,
    pub r106: f64,

    pub c12: f64,
    pub c15: f64,
    pub c16: f64,

    pub ra_master: f64,

    pub cap_z_state: CapZState,
    pub v2b: TriodeModel,
}

impl V2B {
    pub fn set_triode_model(&mut self, model: TriodeModel) {
        self.v2b = model
    }
}

const R_MASTER: f64 = 1e6;

impl V2B {
    pub fn set_master(&mut self, val: f64) {
        // let val = val * val;
        let master = R_MASTER * val;
        self.ra_master = master.max(1e-3);
    }
}

impl Block<NS, VS, M, LEN> for V2B {
    const INIT: Self = Self {
        r19: 120e3,
        r104: 1e3,
        r106: 15e3,
        c12: 0.047e-6,
        c15: 15e-6,
        c16: 0.47e-6,

        // ra_master: R_MASTER * 0.5,
        ra_master: R_MASTER * (0.5 * 0.5),

        cap_z_state: vecf!(),
        v2b: TriodeModel::Ehx,
        // v2b: TriodeModel::Koren,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
        mna.stamp_voltage_source_a(V_N023, GND, 0);
        mna.stamp_voltage_source_a(V_N006, GND, 1);

        mna.stamp_resistor_linear(V_N012, V_N006, self.r19);
        mna.stamp_resistor_linear(V_N031, GND, self.r104);
        mna.stamp_resistor_linear(V_N013, V_N014, self.r106);
        mna.stamp_resistor_linear(V_N014, GND, self.ra_master);

        mna.stamp_capacitor_a(V_N031, GND, self.c15);
        mna.stamp_capacitor_a(V_N031, GND, self.c16);
        mna.stamp_capacitor_a(V_N013, V_N012, self.c12);

        mna.stamp_capacitor_a(V_N012, V_N023, CAG);
        mna.stamp_capacitor_a(V_N012, V_N031, CAK);
        mna.stamp_capacitor_a(V_N023, V_N031, CGK);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_voltage_source_b(1, VC);

        mna.stamp_capacitor_b(V_N031, GND, self.cap_z_state[0]);
        mna.stamp_capacitor_b(V_N031, GND, self.cap_z_state[1]);
        mna.stamp_capacitor_b(V_N013, V_N012, self.cap_z_state[2]);

        mna.stamp_capacitor_b(V_N012, V_N023, self.cap_z_state[3]); // CAG);
        mna.stamp_capacitor_b(V_N012, V_N031, self.cap_z_state[4]); // CAK);
        mna.stamp_capacitor_b(V_N023, V_N031, self.cap_z_state[5]); // CGK);
    }

    #[inline(always)]
    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
        let v_p = x[V_N012];
        let v_g = x[V_N023];
        let v_k = x[V_N031];

        let ts = self.v2b.calc(v_p - v_k, v_g - v_k);

        let i_p_lin = ts.ip - ts.g_plate * (v_p - v_k) - ts.g_m * (v_g - v_k);
        mna.stamp_current_source(V_N012, V_N031, i_p_lin);
        let i_g_lin = ts.ig - ts.g_grid * (v_g - v_k);
        mna.stamp_current_source(V_N023, V_N031, i_g_lin);

        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(V_N012, V_N031, ts.g_plate);
            mna.stamp_conductance(V_N023, V_N031, ts.g_grid);
            mna.stamp_transconductance(V_N012, V_N023, V_N031, ts.g_m);
        }
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) -> f64 {
        mna.solve(self, v_in);

        mna.update_capacitor_state(mna.x[V_N031], 0.0, self.c15, &mut self.cap_z_state[0]);
        mna.update_capacitor_state(mna.x[V_N031], 0.0, self.c16, &mut self.cap_z_state[1]);
        mna.update_capacitor_state(mna.x[V_N013], mna.x[V_N012], self.c12, &mut self.cap_z_state[2]);

        mna.update_capacitor_state(mna.x[V_N012], mna.x[V_N023], CAG, &mut self.cap_z_state[3]); // CAG);
        mna.update_capacitor_state(mna.x[V_N012], mna.x[V_N031], CAK, &mut self.cap_z_state[4]); // CAK);
        mna.update_capacitor_state(mna.x[V_N023], mna.x[V_N031], CGK, &mut self.cap_z_state[5]); // CGK);

        mna.x[V_N014]
    }
}
