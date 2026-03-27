use crate::triode::*;
use crate::vector::VecF;
use crate::vecf;
use super::state::*;
use super::tonestack::*;

pub mod v2a {
    use super::*;

    const V_N002: usize = 0;
    const V_N021: usize = 1;
    const V_N036: usize = 2;
    const V_P001: usize = 3;
    const V_N022: usize = 4;
    const V_N024: usize = 5;
    const V_N032: usize = 6;
    const V_N023: usize = 7;
    const V_N006: usize = 8;

    const NS: usize = 9;
    const VS: usize = 2;
    const M: usize = NS + VS;
    const LEN: usize = M * M;

    crate::create_vec!(VecF4 => [f64; 4]);
    crate::sub_circuit!(MixerStage, V2A, 9, 2);

    pub struct V2A {
        pub r16: f64,
        pub r13: f64,
        pub r105: f64,
        pub r102: f64,
        pub r101: f64,
        pub r12: f64,
        pub r103: f64,

        pub r_lead_master: f64,
        pub r_switch: f64,

        pub c9: f64,

        pub cap_z_state: VecF4,
        pub triode: TriodeModel,
    }

    const VC: f64 = 410.0;
    const R_LEAD_MASTER: f64 = 250e3;

    impl V2A {
        pub fn pull_lead_master(&mut self, active: bool) {
            if active {
                self.r_switch = 1.0
            } else {
                self.r_switch = 1e12
            }
        }

        pub fn lead_master(&mut self, val: f64) {
            let k = val * val;
            self.r_lead_master = (R_LEAD_MASTER * k).max(1e-12);
        }
    }

    impl Block<NS, VS, M, LEN> for V2A {
        const INIT: Self = Self {
            r16: 1.5e3,
            r13: 100e3,
            r105: 47e3,
            r102: 150e3,
            r101: 4.7e3,
            r12: 2.2e3,
            r103: 47e3,
            r_lead_master: R_LEAD_MASTER * (0.5 * 0.5),
            r_switch: 1.0,
            c9: 0.047e-6,
            cap_z_state: vecf!(),
            triode: TriodeModel::Rsd1,
        };

        fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
            mna.stamp_voltage_source_a(V_N002, GND, 0);
            // mna.stamp_voltage_source_a(V_N002, GND, 1);
            mna.stamp_voltage_source_a(V_N006, GND, 1);

            mna.stamp_resistor_linear(V_N036, GND, self.r16);
            mna.stamp_resistor_linear(V_N032, GND, self.r101);
            mna.stamp_resistor_linear(V_N023, GND, self.r103);

            mna.stamp_resistor_linear(V_N006, V_N021, self.r13);
            mna.stamp_resistor_linear(V_P001, V_N022, self.r105);
            mna.stamp_resistor_linear(V_N022, V_N032, self.r102);
            mna.stamp_resistor_linear(V_N032, V_N023, self.r12);

            mna.stamp_resistor_linear(V_N022, V_N024, self.r_lead_master);
            mna.stamp_resistor_linear(V_N024, GND, self.r_switch);

            mna.stamp_capacitor_a(V_N021, V_P001, self.c9);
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
            let ts = Triode::calculate(v_p, v_g, self.triode);

            let i_p_lin = ts.ip - ts.g_p * v_p - ts.g_g * v_g;
            mna.stamp_current_source(V_N021, V_N036, i_p_lin);
            let i_g_lin = ts.ig - ts.g_ig * v_g;
            mna.stamp_current_source(V_N002, V_N036, i_g_lin);

            if matches!(mode, StampMode::AB) {
                mna.stamp_conductance(V_N021, V_N036, ts.g_p);
                mna.stamp_conductance(V_N002, V_N036, ts.g_ig);
                mna.a[V_N021 * M + V_N002] += ts.g_g;
                mna.a[V_N021 * M + V_N036] -= ts.g_g;
                mna.a[V_N036 * M + V_N002] -= ts.g_g;
                mna.a[V_N036 * M + V_N036] += ts.g_g;
            }
        }

        fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) -> f64 {
            mna.solve(self, v_in);

            mna.update_capacitor_state(mna.x[V_N021], mna.x[V_P001], self.c9, &mut self.cap_z_state[0]);
            mna.update_capacitor_state(mna.x[V_N002], mna.x[V_N036], Triode::CGK, &mut self.cap_z_state[1]);
            mna.update_capacitor_state(mna.x[V_N021], mna.x[V_N002], Triode::CAG, &mut self.cap_z_state[2]);
            mna.update_capacitor_state(mna.x[V_N021], mna.x[V_N036], Triode::CAK, &mut self.cap_z_state[3]);

            mna.x[V_N023]
        }
    }
}

pub mod v2b {
    use super::*;

    const V_N023: usize = 0;
    const V_N031: usize = 1;
    const V_N012: usize = 2;
    const V_N013: usize = 3;
    const V_N014: usize = 4;
    const V_N006: usize = 5;
    const V_N015: usize = 6;

    const NS: usize = 7;
    const VS: usize = 2;
    const M: usize = NS + VS;
    const LEN: usize = M * M;

    crate::create_vec!(VecF6 => [f64; 6]);
    crate::sub_circuit!(V2BStage, V2B, 7, 2);

    pub struct V2B {
        pub r20: f64,
        pub r104: f64,
        pub r19: f64,
        pub r106: f64,

        pub r_master: f64,
        pub r_deep: f64,

        pub c15: f64,
        pub c16: f64,
        pub c12: f64,

        pub cap_z_state: VecF6,

        pub triode: TriodeModel,
    }

    const VC: f64 = 410.0;
    const R_MASTER: f64 = 100e3;

    impl V2B {
        pub fn pull_deep(&mut self, active: bool) {
            if active {
                self.r_deep = 1.0
            } else {
                self.r_deep = 1e12
            }
        }

        pub fn set_master(&mut self, val: f64) {
            let k = val * val;
            self.r_master = (R_MASTER * k).max(1e-15)
        }
    }

    impl Block<NS, VS, M, LEN> for V2B {
        const INIT: Self = Self {
            r20: 15e3,
            r104: 1e3,
            r19: 120e3,
            r106: 15e3,
            r_master: R_MASTER * (0.5 * 0.5),
            r_deep: 1.0,
            c15: 15e-6,
            c16: 0.47e-6,
            c12: 0.047e-6,
            cap_z_state: vecf!(),
            triode: TriodeModel::Rsd1,
        };

        #[inline(always)]
        fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
            mna.stamp_voltage_source_a(V_N023, GND, 0);
            mna.stamp_voltage_source_a(V_N006, GND, 1);

            mna.stamp_resistor_linear(V_N015, GND, self.r20);
            mna.stamp_resistor_linear(V_N031, GND, self.r104);
            mna.stamp_resistor_linear(V_N006, V_N012, self.r19);
            mna.stamp_resistor_linear(V_N013, V_N014, self.r106);

            mna.stamp_resistor_linear(V_N015, GND, self.r_deep);
            mna.stamp_resistor_linear(V_N014, GND, self.r_master);

            mna.stamp_capacitor_a(V_N031, V_N015, self.c15);
            mna.stamp_capacitor_a(V_N031, GND,    self.c16);
            mna.stamp_capacitor_a(V_N012, V_N013, self.c12);
        }

        #[inline(always)]
        fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) {
            mna.stamp_voltage_source_b(0, v_in);
            mna.stamp_voltage_source_b(1, VC);

            mna.stamp_capacitor_b(V_N031, V_N015, self.cap_z_state[0]);
            mna.stamp_capacitor_b(V_N031, GND,    self.cap_z_state[1]);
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
            let ts = Triode::calculate(v_p - v_k, v_g - v_k, self.triode);

            let i_p_lin = ts.ip - ts.g_p * (v_p - v_k) - ts.g_g * (v_g - v_k);
            mna.stamp_current_source(V_N012, V_N031, i_p_lin);
            let i_g_lin = ts.ig - ts.g_ig * (v_g - v_k);
            mna.stamp_current_source(V_N023, V_N031, i_g_lin);

            if matches!(mode, StampMode::AB) {
                mna.stamp_conductance(V_N012, V_N031, ts.g_p);
                mna.stamp_conductance(V_N023, V_N031, ts.g_ig);
                mna.a[V_N012 * M + V_N023] += ts.g_g;
                mna.a[V_N012 * M + V_N031] -= ts.g_g;
                mna.a[V_N031 * M + V_N023] -= ts.g_g;
                mna.a[V_N031 * M + V_N031] += ts.g_g;
            }
        }

        #[inline(always)]
        fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) -> f64 {
            mna.solve(self, v_in);

            mna.update_capacitor_state(mna.x[V_N031], mna.x[V_N015], self.c15, &mut self.cap_z_state[0]);
            mna.update_capacitor_state(mna.x[V_N031], 0.0,           self.c16, &mut self.cap_z_state[1]);
            mna.update_capacitor_state(mna.x[V_N012], mna.x[V_N013], self.c12, &mut self.cap_z_state[2]);

            mna.update_capacitor_state(mna.x[V_N023], mna.x[V_N031], Triode::CGK, &mut self.cap_z_state[3]);
            mna.update_capacitor_state(mna.x[V_N012], mna.x[V_N023], Triode::CAG, &mut self.cap_z_state[4]);
            mna.update_capacitor_state(mna.x[V_N012], mna.x[V_N031], Triode::CAK, &mut self.cap_z_state[5]);

            mna.x[V_N014]
        }
    }
}
