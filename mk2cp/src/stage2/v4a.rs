use components::triode::*;
use math::vector::VecF;
use math::vecf;
use mna::block::*;
use mna::state::*;

use crate::VC;

const V_N030: usize = 0;
const V_N025: usize = 1;
const V_N034: usize = 2;
const V_N011: usize = 3;
const V_N010: usize = 4;
const V_N026: usize = 5;
const V_N002: usize = 6;

const NS: usize = 7;
const VS: usize = 2;
const M: usize = NS + VS;
const LEN: usize = M * M;

math::create_vec!(VecF7 => [f64; 7]);
mna::sub_circuit!(V4AStage, V4A, 7, 2);

pub struct V4A {
    pub r27: f64,
    pub r29: f64,
    pub r30: f64,
    pub r31: f64,
    pub r32: f64,

    pub r_bright: f64,

    pub c29: f64,
    pub c30: f64,
    pub c31: f64,
    pub c32: f64,

    pub cap_z_state: VecF7,

    pub triode: TriodeModel,
}

impl V4A {
    #[inline(always)]
    pub fn bright_lead(&mut self, active: bool) {
        if active {
            self.r_bright = 1.0;
        } else {
            self.r_bright = 1e12;
        }
    }
}

impl Block<NS, VS, M, LEN> for V4A {
    const INIT: Self = Self {
        r27: 270e3,
        r29: 15e3,
        r30: 3.3e3,
        r31: 220e3,
        r32: 100e3,
        r_bright: 1.0,
        c29: 0.22e-6,
        c30: 0.047e-6,
        c31: 250e-12,
        c32: 500e-12,
        cap_z_state: vecf!(),
        triode: TriodeModel::Rsd1,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
        mna.stamp_voltage_source_a(V_N030, GND, 0);
        mna.stamp_voltage_source_a(V_N010, GND, 1);

        mna.stamp_resistor_linear(V_N011, GND, self.r_bright);
        mna.stamp_resistor_linear(V_N011, GND, self.r29);
        mna.stamp_resistor_linear(V_N034, GND, self.r30);
        mna.stamp_resistor_linear(V_N002, GND, self.r32);
        
        mna.stamp_resistor_linear(V_N010, V_N025, self.r27);
        mna.stamp_resistor_linear(V_N026, V_N002, self.r31);

        mna.stamp_capacitor_a(V_N002, GND, self.c32);

        mna.stamp_capacitor_a(V_N034, V_N011, self.c29);
        mna.stamp_capacitor_a(V_N025, V_N026, self.c30);
        mna.stamp_capacitor_a(V_N026, V_N002, self.c31);

        mna.stamp_capacitor_a(V_N030, V_N034, Triode::CGK);
        mna.stamp_capacitor_a(V_N025, V_N030, Triode::CAG);
        mna.stamp_capacitor_a(V_N025, V_N034, Triode::CAK);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_voltage_source_b(1, VC);

        mna.stamp_capacitor_b(V_N002, GND, self.cap_z_state[0]);    // c32

        mna.stamp_capacitor_b(V_N034, V_N011, self.cap_z_state[1]); // c29
        mna.stamp_capacitor_b(V_N025, V_N026, self.cap_z_state[2]); // c30
        mna.stamp_capacitor_b(V_N026, V_N002, self.cap_z_state[3]); // c31

        mna.stamp_capacitor_b(V_N030, V_N034, self.cap_z_state[4]); // cgk
        mna.stamp_capacitor_b(V_N025, V_N030, self.cap_z_state[5]); // cag
        mna.stamp_capacitor_b(V_N025, V_N034, self.cap_z_state[6]); // cak
    }

    #[inline(always)]
    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
        let v_p = x[V_N025];
        let v_g = x[V_N030];
        let vk_v4a = x[V_N034];
        let ts = Triode::calculate(v_p - vk_v4a, v_g - vk_v4a, self.triode);

        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(V_N025, V_N034, ts.g_plate);
            mna.a.add(V_N025, V_N030, ts.g_trans); mna.a.sub(V_N025, V_N034, ts.g_trans);
            mna.a.sub(V_N034, V_N030, ts.g_trans); mna.a.add(V_N034, V_N034, ts.g_trans);
            mna.stamp_conductance(V_N030, V_N034, ts.g_grid);
        }

        let i_p4a_lin = ts.ip
            - ts.g_plate * (v_p - vk_v4a)
            - ts.g_trans * (v_g - vk_v4a);
        mna.stamp_current_source(V_N025, V_N034, i_p4a_lin);

        let i_g4a_lin = ts.ig - ts.g_grid * (v_g - vk_v4a);
        mna.stamp_current_source(V_N030, V_N034, i_g4a_lin);
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) -> f64 {
        mna.solve(self,  v_in );

        mna.update_capacitor_state(mna.x[V_N002], 0.0,           self.c32, &mut self.cap_z_state[0]); // c32
        mna.update_capacitor_state(mna.x[V_N034], mna.x[V_N011], self.c29, &mut self.cap_z_state[1]); // c29
        mna.update_capacitor_state(mna.x[V_N025], mna.x[V_N026], self.c30, &mut self.cap_z_state[2]); // c30
        mna.update_capacitor_state(mna.x[V_N026], mna.x[V_N002], self.c31, &mut self.cap_z_state[3]); // c31

        mna.update_capacitor_state(mna.x[V_N030], mna.x[V_N034], Triode::CGK, &mut self.cap_z_state[4]); // cgk
        mna.update_capacitor_state(mna.x[V_N025], mna.x[V_N030], Triode::CAG, &mut self.cap_z_state[5]); // cag
        mna.update_capacitor_state(mna.x[V_N025], mna.x[V_N034], Triode::CAK, &mut self.cap_z_state[6]); // cak

        mna.x[V_N002]
    }
}
