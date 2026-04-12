use math::vector::VecF;
use math::{vecf, create_vec};
use mna::{block::*, state::*, sub_circuit};
use components::triode::*;

use crate::VC;

const V_N002: usize = 0;
const V_N036: usize = 1;
const V_N021: usize = 2;
const V_N006: usize = 3;
const V_P001: usize = 4;
const V_N022: usize = 5;
const V_N032: usize = 6;
const V_N023: usize = 7;

const NS: usize = 8;
const VS: usize = 2;
const M: usize = NS + VS;
const LEN: usize = M * M;

create_vec!(CapZState => [f64; 4]);
sub_circuit!(V2AStage, V2A, 8, 2);

pub struct V2A {
    pub r12 : f64, pub r13 : f64,
    pub r16 : f64, pub r46 : f64,
    pub r101: f64, pub r102: f64,
    pub r103: f64, pub r105: f64,

    pub c9: f64,
    // pub cap_z_state: f64,
    pub cap_z_state: CapZState,
    pub v2a: TriodeModel,
}

impl V2A {
    pub fn set_triode_model(&mut self, model: TriodeModel) {
        self.v2a = model
    }
}

impl Block<NS, VS, M, LEN> for V2A {
    const INIT: Self = Self {
        r12: 2.2e3,
        r13: 100e3,
        r16: 1.5e3,
        r46: 47e3,
        r101: 4.7e3,
        r102: 150e3,
        r103: 47e3,
        r105: 47e3,
        c9: 0.047e-6,

        // cap_z_state: 0f64,
        cap_z_state: vecf!(),

        v2a: TriodeModel::Ehx,
        // v2a: TriodeModel::Koren,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
        mna.stamp_voltage_source_a(V_N002, GND, 0);
        mna.stamp_voltage_source_a(V_N006, GND, 1);

        mna.b_linear[NS + 1] = VC;

        mna.stamp_resistor_linear(V_N021, V_N006, self.r13);
        mna.stamp_resistor_linear(V_N036, GND,    self.r16);
        mna.stamp_resistor_linear(V_N022, V_P001, self.r105);
        mna.stamp_resistor_linear(V_N022, GND,    self.r46);
        mna.stamp_resistor_linear(V_N022, V_N032, self.r102);
        mna.stamp_resistor_linear(V_N032, GND,    self.r101);
        mna.stamp_resistor_linear(V_N023, V_N032, self.r12);
        mna.stamp_resistor_linear(V_N023, GND,    self.r103);

        mna.stamp_capacitor_a(V_P001, V_N021, self.c9);

        mna.stamp_capacitor_a(V_N021, V_N002, CAG);
        mna.stamp_capacitor_a(V_N021, V_N036, CAK);
        mna.stamp_capacitor_a(V_N002, V_N036, CGK);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_capacitor_b(V_P001, V_N021, self.cap_z_state[0]);

        mna.stamp_capacitor_b(V_N021, V_N002, self.cap_z_state[0]); // CAG);
        mna.stamp_capacitor_b(V_N021, V_N036, self.cap_z_state[1]); // CAK);
        mna.stamp_capacitor_b(V_N002, V_N036, self.cap_z_state[2]); // CGK);
    }

    #[inline(always)]
    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
        let v_p = x[V_N021] - x[V_N036];
        let v_g = x[V_N002] - x[V_N036];

        let ts = self.v2a.calc(v_p, v_g);

        let i_p_lin = ts.ip - ts.g_plate * v_p - ts.g_m * v_g;
        mna.stamp_current_source(V_N021, V_N036, i_p_lin);
        let i_g_lin = ts.ig - ts.g_grid * v_g;
        mna.stamp_current_source(V_N002, V_N036, i_g_lin);

        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(V_N021, V_N036, ts.g_plate);
            mna.stamp_conductance(V_N002, V_N036, ts.g_grid);
            mna.stamp_transconductance(V_N021, V_N002, V_N036, ts.g_m);
        }
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) -> f64 {
        mna.solve(self, v_in);
        mna.update_capacitor_state(mna.x[V_P001], mna.x[V_N021], self.c9, &mut self.cap_z_state[0]);

        mna.update_capacitor_state(mna.x[V_N021], mna.x[V_N002], CAG, &mut self.cap_z_state[0]); // CAG);
        mna.update_capacitor_state(mna.x[V_N021], mna.x[V_N036], CAK, &mut self.cap_z_state[1]); // CAK);
        mna.update_capacitor_state(mna.x[V_N002], mna.x[V_N036], CGK, &mut self.cap_z_state[2]); // CGK);

        mna.x[V_N023]
    }
}
