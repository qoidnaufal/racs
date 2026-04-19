use components::triode::*;
use math::vector::VecF;
use math::vecf;
use mna::block::*;
use mna::state::*;

use crate::Sample;
use crate::VC;

const N026: usize = 0;
const N029: usize = 1;
const N030: usize = 2;
const N031: usize = 3;
const N032: usize = 4;
const N033: usize = 5;
const N034: usize = 6;
const N035: usize = 7;
const N036: usize = 8;
const N037: usize = 9;
const N038: usize = 10;
const N039: usize = 11;
const N040: usize = 12;

const NS: usize = 13;
const VS: usize = 2;
const M: usize = NS + VS;
const LEN: usize = M * M;

math::create_vec!(CapZState => [Sample; 10]);
mna::tonestack!(Stage3, V2AV2B, NS, VS);

pub struct V2AV2B {
    pub r12: Sample,
    pub r13: Sample,
    pub r16: Sample,
    pub r19: Sample,
    pub r20: Sample,

    pub r101: Sample,
    pub r102: Sample,
    pub r103: Sample,
    pub r104: Sample,
    pub r105: Sample,
    pub r106: Sample,

    pub r_master: Sample,
    pub r_lead_master: Sample,

    pub c9: Sample,
    pub c12: Sample,
    pub c15: Sample,
    pub c16: Sample,

    pub cap_z_state: CapZState,
    pub v2a: TriodeModel,
    pub v2b: TriodeModel,
}

const R_MASTER: Sample = 1e6;
const R_LEAD_MASTER: Sample = 250e3;

impl V2AV2B {
    pub fn set_master(&mut self, val: Sample) {
        // let val = val * val;
        self.r_master = (R_MASTER * val).max(1e-3)
    }

    pub fn set_lead_master(&mut self, val: Sample) {
        // let val = val * val;
        self.r_lead_master = (R_LEAD_MASTER * val).max(1e-3)
    }

    pub fn deep(&mut self, active: bool) {
        if active {
            self.r20 = 1.0
        } else {
            self.r20 = 15e3
        }
    }
}

impl Circuit<NS, VS, M, LEN> for V2AV2B {
    const INIT: Self = Self {
        r12: 2.2e3,
        r13: 100e3,
        r16: 1.5e3,
        r19: 120e3,
        r20: 1.0, // deep active
        r101: 4.7e3,
        r102: 150e3,
        r103: 47e3,
        r104: 1e3,
        r105: 47e3,
        r106: 15e3,

        // r_master: R_MASTER * (0.5 * 0.5),
        // r_lead_master: R_LEAD_MASTER * (0.5 * 0.5),

        r_master: R_MASTER * 0.5,
        r_lead_master: R_LEAD_MASTER * 0.5,

        c9: 0.047e-6,
        c12: 0.047e-6,
        c15: 15e-6,
        c16: 0.47e-6,
        cap_z_state: vecf!(),
        v2a: TriodeModel::Rsd1,
        v2b: TriodeModel::Rsd1,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
        mna.stamp_voltage_source_a(N026, GND, 0);
        mna.stamp_voltage_source_a(N040, GND, 1);

        mna.stamp_resistor_linear(N033, N034, self.r12);
        mna.stamp_resistor_linear(N040, N029, self.r13);
        mna.stamp_resistor_linear(N030, GND, self.r16);
        mna.stamp_resistor_linear(N040, N035, self.r19);
        mna.stamp_resistor_linear(N037, GND, self.r20);
        mna.stamp_resistor_linear(N033, GND, self.r101);
        mna.stamp_resistor_linear(N032, N033, self.r102);
        mna.stamp_resistor_linear(N034, GND, self.r103);
        mna.stamp_resistor_linear(N036, GND, self.r104);
        mna.stamp_resistor_linear(N031, N032, self.r105);
        mna.stamp_resistor_linear(N038, N039, self.r106);

        mna.stamp_resistor_linear(N039, GND, self.r_master);
        mna.stamp_resistor_linear(N032, GND, self.r_lead_master);

        mna.stamp_capacitor_a(N029, N031, self.c9);
        mna.stamp_capacitor_a(N035, N038, self.c12);
        mna.stamp_capacitor_a(N036, N037, self.c15);
        mna.stamp_capacitor_a(N036, GND, self.c16);

        mna.stamp_capacitor_a(N026, N030, CGK);
        mna.stamp_capacitor_a(N029, N026, CAG);
        mna.stamp_capacitor_a(N029, N030, CAK);

        mna.stamp_capacitor_a(N034, N036, CGK);
        mna.stamp_capacitor_a(N035, N034, CAG);
        mna.stamp_capacitor_a(N035, N036, CAK);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: Sample) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_voltage_source_b(1, VC);

        mna.stamp_capacitor_b(N029, N031, self.cap_z_state[0]); // self.c9;
        mna.stamp_capacitor_b(N035, N038, self.cap_z_state[1]); // self.c12;
        mna.stamp_capacitor_b(N036, N037, self.cap_z_state[2]); // self.c15;
        mna.stamp_capacitor_b(N036, GND, self.cap_z_state[3]); // self.c16;

        mna.stamp_capacitor_b(N026, N030, self.cap_z_state[4]); // CGK;
        mna.stamp_capacitor_b(N029, N026, self.cap_z_state[5]); // CAG;
        mna.stamp_capacitor_b(N029, N030, self.cap_z_state[6]); // CAK;

        mna.stamp_capacitor_b(N034, N036, self.cap_z_state[7]); // CGK;
        mna.stamp_capacitor_b(N035, N034, self.cap_z_state[8]); // CAG;
        mna.stamp_capacitor_b(N035, N036, self.cap_z_state[9]); // CAK;
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
        let vp_2a = x[N029];
        let vg_2a = x[N026];
        let vk_2a = x[N030];

        let vp_2b = x[N035];
        let vg_2b = x[N034];
        let vk_2b = x[N036];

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

        mna.stamp_current_source(N029, N030, i_p2a_lin);
        mna.stamp_current_source(N026, N030, i_g2a_lin);
        mna.stamp_current_source(N035, N036, i_p2b_lin);
        mna.stamp_current_source(N034, N036, i_g2b_lin);

        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(N029, N030, g_plate[0]);
            mna.stamp_conductance(N026, N030, g_grid[0]);
            mna.stamp_transconductance(N029, N026, N030, g_m[0]);

            mna.stamp_conductance(N035, N036, g_plate[1]);
            mna.stamp_conductance(N034, N036, g_grid[1]);
            mna.stamp_transconductance(N035, N034, N036, g_m[1]);
        }
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
        let vp_2a = x[N029];
        let vg_2a = x[N026];
        let vk_2a = x[N030];

        let vp_2b = x[N035];
        let vg_2b = x[N034];
        let vk_2b = x[N036];

        let s2a = self.v2a.calc(vp_2a - vk_2a, vg_2a - vk_2a);
        let s2b = self.v2b.calc(vp_2b - vk_2b, vg_2b - vk_2b);

        let i_p2a_lin = s2a.ip - s2a.g_plate * (vp_2a - vk_2a) - s2a.g_m * (vg_2a - vk_2a);
        let i_g2a_lin = s2a.ig - s2a.g_grid * (vg_2a - vk_2a);
        let i_p2b_lin = s2b.ip - s2b.g_plate * (vp_2b - vk_2b) - s2b.g_m * (vg_2b - vk_2b);
        let i_g2b_lin = s2b.ig - s2b.g_grid * (vg_2b - vk_2b);

        mna.stamp_current_source(N029, N030, i_p2a_lin);
        mna.stamp_current_source(N026, N030, i_g2a_lin);
        mna.stamp_current_source(N035, N036, i_p2b_lin);
        mna.stamp_current_source(N034, N036, i_g2b_lin);

        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(N029, N030, s2a.g_plate);
            mna.stamp_conductance(N026, N030, s2a.g_grid);
            mna.stamp_transconductance(N029, N026, N030, s2a.g_m);

            mna.stamp_conductance(N035, N036, s2b.g_plate);
            mna.stamp_conductance(N034, N036, s2b.g_grid);
            mna.stamp_transconductance(N035, N034, N036, s2b.g_m);
        }
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: Sample) -> Sample {
        mna.solve(self, v_in);

        mna.update_capacitor_state(mna.x[N029], mna.x[N031], self.c9, &mut self.cap_z_state[0]);
        mna.update_capacitor_state(mna.x[N035], mna.x[N038], self.c12, &mut self.cap_z_state[1]);
        mna.update_capacitor_state(mna.x[N036], mna.x[N037], self.c15, &mut self.cap_z_state[2]);
        mna.update_capacitor_state(mna.x[N036], 0.0, self.c16, &mut self.cap_z_state[3]);

        mna.update_capacitor_state(mna.x[N026], mna.x[N030], CGK, &mut self.cap_z_state[4]);
        mna.update_capacitor_state(mna.x[N029], mna.x[N026], CAG, &mut self.cap_z_state[5]);
        mna.update_capacitor_state(mna.x[N029], mna.x[N030], CAK, &mut self.cap_z_state[6]);

        mna.update_capacitor_state(mna.x[N034], mna.x[N036], CGK, &mut self.cap_z_state[7]);
        mna.update_capacitor_state(mna.x[N035], mna.x[N034], CAG, &mut self.cap_z_state[8]);
        mna.update_capacitor_state(mna.x[N035], mna.x[N036], CAK, &mut self.cap_z_state[9]);

        mna.x[N035]
    }
}
