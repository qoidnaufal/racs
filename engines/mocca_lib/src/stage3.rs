use components::triode::*;
use math::vector::VecF;
use math::vecf;
use mna::circuit::*;
use mna::state::*;

use crate::VC;
use crate::Channel;

const N030: usize = 0;
const N031: usize = 1;
const N032: usize = 2;
const N033: usize = 3;
const N034: usize = 4;
const N035: usize = 5;
const N036: usize = 6;
const N037: usize = 7;
const N038: usize = 8;
const N039: usize = 9;

const N040: usize = 10;
const N041: usize = 11;
const N042: usize = 12;
const N043: usize = 13;
const N044: usize = 14;
const N045: usize = 15;

const SWITCHES: usize = 4;
const NODES: usize = 16 + SWITCHES;
const VS: usize = 2;
const ELEM: usize = NODES + VS;
const LEN: usize = ELEM * ELEM;

math::create_vec!(CapZState => [f64; 11]);
mna::tonestack!(Stage3, V3AV3B, NODES, VS);

pub struct V3AV3B {
    pub r24: f64,
    pub r25: f64,
    pub r26: f64,
    pub r27: f64,
    pub r28: f64,
    pub r29: f64,
    pub r30: f64,
    pub r31: f64,
    pub r32: f64,
    pub r33: f64,
    pub r34: f64,

    pub r_lead_master: f64,
    pub r_rhythm2_master: f64,
    pub r_rhythm1_master: f64,
    pub r_master: f64,

    pub c26: f64,
    pub c30: f64,
    pub c31: f64,
    pub c33: f64,
    pub c34: f64,

    pub channel: Channel,

    pub cap_z_state: CapZState,
    pub v3a: TriodeModel,
    pub v3b: TriodeModel,
}

const R_MASTER: f64 = 1e6;
const R_LEAD_MASTER: f64 = 250e3;
const R_RHYTHM2_MASTER: f64 = 250e3;
const R_RHYTHM1_MASTER: f64 = 250e3;

impl V3AV3B {
    #[inline]
    pub fn set_master(&mut self, val: f64) {
        self.r_master = (R_MASTER * val).max(1e-3)
    }

    #[inline]
    pub fn set_lead_master(&mut self, val: f64) -> bool {
        self.r_lead_master = (R_LEAD_MASTER * val).max(1e-3);
        self.channel.is_lead_channel()
    }

    #[inline]
    pub fn set_rhythm2_master(&mut self, val: f64) -> bool {
        self.r_rhythm2_master = (R_RHYTHM2_MASTER * val).max(1e-3);
        self.channel.is_rhythm2_channel()
    }

    #[inline]
    pub fn set_rhythm1_master(&mut self, val: f64) -> bool {
        self.r_rhythm1_master = (R_RHYTHM1_MASTER * val).max(1e-3);
        self.channel.is_rhythm1_channel()
    }

    #[inline]
    pub fn set_channel(&mut self, channel: Channel) {
        self.channel = channel
    }
}

impl Circuit<NODES, ELEM, LEN> for V3AV3B {
    const INIT: Self = Self {
        r24: 100e3,
        r25: 1.5e3,
        r26: 47e3,
        r27: 150e3,
        r28: 3.3e3,
        r29: 4.7e3,
        r30: 47e3,
        r31: 1e3,
        r32: 120e3,
        r33: 22e3,
        r34: 22e3,

        r_lead_master: R_LEAD_MASTER * 0.5,
        r_rhythm2_master: R_RHYTHM2_MASTER * 0.5,
        r_rhythm1_master: R_RHYTHM1_MASTER * 0.5,
        r_master: R_MASTER * 0.5,

        c26: 0.047e-6,
        c30: 120e-12,
        c31: 15e-6,
        c33: 0.047e-6,
        c34: 15e-6,

        channel: Channel::Lead,

        cap_z_state: vecf!(),
        v3a: TriodeModel::Rsd1,
        v3b: TriodeModel::Rsd1,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        mna.stamp_voltage_source_a_gnd(N041, 0);
        mna.stamp_voltage_source_a_gnd(N030, 1);

        mna.stamp_switch_ideal_gnd(N033, SWITCHES, 0, self.channel.is_lead_channel());
        mna.stamp_switch_ideal_gnd(N034, SWITCHES, 1, self.channel.is_rhythm2_channel());
        mna.stamp_switch_ideal_gnd(N036, SWITCHES, 2, self.channel.is_rhythm1_channel());
        mna.stamp_switch_ideal_gnd(N039, SWITCHES, 3, self.channel.is_rhythm2_channel());

        mna.stamp_resistor(N030, N040, self.r24);
        mna.stamp_resistor_gnd(N042, self.r25);
        mna.stamp_resistor(N031, N032, self.r26);
        mna.stamp_resistor(N032, N035, self.r27);
        mna.stamp_resistor(N035, N044, self.r28);
        mna.stamp_resistor_gnd(N035, self.r29);
        mna.stamp_resistor_gnd(N044, self.r30);
        mna.stamp_resistor_gnd(N045, self.r31);
        mna.stamp_resistor(N030, N043, self.r32);
        mna.stamp_resistor(N037, N038, self.r33);
        mna.stamp_resistor_gnd(N039, self.r34);

        mna.stamp_resistor(N032, N033, self.r_lead_master);
        mna.stamp_resistor(N032, N034, self.r_rhythm2_master);
        mna.stamp_resistor(N035, N036, self.r_rhythm1_master);
        mna.stamp_resistor_gnd(N038, self.r_master);

        mna.stamp_capacitor(N040, N031, self.c26);
        mna.stamp_capacitor(N045, N044, self.c30);
        mna.stamp_capacitor_gnd(N045, self.c31);
        mna.stamp_capacitor(N043, N037, self.c33);
        mna.stamp_capacitor(N042, N039, self.c34);

        mna.stamp_capacitor(N040, N041, CAG);
        mna.stamp_capacitor(N040, N042, CAK);
        mna.stamp_capacitor(N041, N042, CGK);

        mna.stamp_capacitor(N043, N044, CAG);
        mna.stamp_capacitor(N043, N045, CAK);
        mna.stamp_capacitor(N044, N045, CGK);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_voltage_source_b(1, VC);

        mna.stamp_capacitor_z_state(N040, N031, self.cap_z_state[0]); // C26
        mna.stamp_capacitor_z_state(N045, N044, self.cap_z_state[1]); // C30
        mna.stamp_capacitor_z_state_gnd(N045, self.cap_z_state[2]);   // C31
        mna.stamp_capacitor_z_state(N043, N037, self.cap_z_state[3]); // C33
        mna.stamp_capacitor_z_state(N042, N039, self.cap_z_state[4]); // C34

        mna.stamp_capacitor_z_state(N040, N041, self.cap_z_state[5]); // CAG;
        mna.stamp_capacitor_z_state(N040, N042, self.cap_z_state[6]); // CAK;
        mna.stamp_capacitor_z_state(N041, N042, self.cap_z_state[7]); // CGK;

        mna.stamp_capacitor_z_state(N043, N044, self.cap_z_state[8]); // CAG;
        mna.stamp_capacitor_z_state(N043, N045, self.cap_z_state[9]); // CAK;
        mna.stamp_capacitor_z_state(N044, N045, self.cap_z_state[10]); // CGK;
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear_b(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let vp_3a = x[N040];
        let vg_3a = x[N041];
        let vk_3a = x[N042];

        let vp_3b = x[N043];
        let vg_3b = x[N044];
        let vk_3b = x[N045];

        let SimdState {
            ig,
            ip,
            g_grid,
            g_plate,
            g_m,
        } = Triode::calc_simd_2(
            self.v3a, self.v3b,
            [vp_3a - vk_3a, vp_3b - vk_3b],
            [vg_3a - vk_3a, vg_3b - vk_3b],
        );

        let i_p3a_lin = ip[0] - g_plate[0] * (vp_3a - vk_3a) - g_m[0] * (vg_3a - vk_3a);
        let i_g3a_lin = ig[0] - g_grid[0] * (vg_3a - vk_3a);
        let i_p3b_lin = ip[1] - g_plate[1] * (vp_3b - vk_3b) - g_m[1] * (vg_3b - vk_3b);
        let i_g3b_lin = ig[1] - g_grid[1] * (vg_3b - vk_3b);

        mna.stamp_current_source(N040, N042, i_p3a_lin);
        mna.stamp_current_source(N041, N042, i_g3a_lin);
        mna.stamp_current_source(N043, N045, i_p3b_lin);
        mna.stamp_current_source(N044, N045, i_g3b_lin);
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear_ab(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let vp_3a = x[N040];
        let vg_3a = x[N041];
        let vk_3a = x[N042];

        let vp_3b = x[N043];
        let vg_3b = x[N044];
        let vk_3b = x[N045];

        let SimdState {
            ig,
            ip,
            g_grid,
            g_plate,
            g_m,
        } = Triode::calc_simd_2(
            self.v3a, self.v3b,
            [vp_3a - vk_3a, vp_3b - vk_3b],
            [vg_3a - vk_3a, vg_3b - vk_3b],
        );

        let i_p3a_lin = ip[0] - g_plate[0] * (vp_3a - vk_3a) - g_m[0] * (vg_3a - vk_3a);
        let i_g3a_lin = ig[0] - g_grid[0] * (vg_3a - vk_3a);
        let i_p3b_lin = ip[1] - g_plate[1] * (vp_3b - vk_3b) - g_m[1] * (vg_3b - vk_3b);
        let i_g3b_lin = ig[1] - g_grid[1] * (vg_3b - vk_3b);

        mna.stamp_current_source(N040, N042, i_p3a_lin);
        mna.stamp_current_source(N041, N042, i_g3a_lin);
        mna.stamp_current_source(N043, N045, i_p3b_lin);
        mna.stamp_current_source(N044, N045, i_g3b_lin);

        mna.stamp_conductance(N040, N042, g_plate[0]);
        mna.stamp_conductance(N041, N042, g_grid[0]);
        mna.stamp_transconductance(N040, N041, N042, g_m[0]);

        mna.stamp_conductance(N043, N045, g_plate[1]);
        mna.stamp_conductance(N044, N045, g_grid[1]);
        mna.stamp_transconductance(N043, N044, N045, g_m[1]);
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear_with_lu(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let vp_3a = x[N040];
        let vg_3a = x[N041];
        let vk_3a = x[N042];

        let vp_3b = x[N043];
        let vg_3b = x[N044];
        let vk_3b = x[N045];

        let SimdState {
            ig,
            ip,
            g_grid,
            g_plate,
            g_m,
        } = Triode::calc_simd_2(
            self.v3a, self.v3b,
            [vp_3a - vk_3a, vp_3b - vk_3b],
            [vg_3a - vk_3a, vg_3b - vk_3b],
        );

        let i_p3a_lin = ip[0] - g_plate[0] * (vp_3a - vk_3a) - g_m[0] * (vg_3a - vk_3a);
        let i_g3a_lin = ig[0] - g_grid[0] * (vg_3a - vk_3a);
        let i_p3b_lin = ip[1] - g_plate[1] * (vp_3b - vk_3b) - g_m[1] * (vg_3b - vk_3b);
        let i_g3b_lin = ig[1] - g_grid[1] * (vg_3b - vk_3b);

        mna.stamp_current_source(N040, N042, i_p3a_lin);
        mna.stamp_current_source(N041, N042, i_g3a_lin);
        mna.stamp_current_source(N043, N045, i_p3b_lin);
        mna.stamp_current_source(N044, N045, i_g3b_lin);

        mna.stamp_conductance_with_lu(N040, N042, g_plate[0]);
        mna.stamp_conductance_with_lu(N041, N042, g_grid[0]);
        mna.stamp_transconductance_with_lu(N040, N041, N042, g_m[0]);

        mna.stamp_conductance_with_lu(N043, N045, g_plate[1]);
        mna.stamp_conductance_with_lu(N044, N045, g_grid[1]);
        mna.stamp_transconductance_with_lu(N043, N044, N045, g_m[1]);
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear_b(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let vp_3a = x[N040];
        let vg_3a = x[N041];
        let vk_3a = x[N042];

        let vp_3b = x[N043];
        let vg_3b = x[N044];
        let vk_3b = x[N045];

        let s3a = self.v3a.calc(vp_3a - vk_3a, vg_3a - vk_3a);
        let s3b = self.v3b.calc(vp_3b - vk_3b, vg_3b - vk_3b);

        let i_p3a_lin = s3a.ip - s3a.g_plate * (vp_3a - vk_3a) - s3a.g_m * (vg_3a - vk_3a);
        let i_g3a_lin = s3a.ig - s3a.g_grid * (vg_3a - vk_3a);
        let i_p3b_lin = s3b.ip - s3b.g_plate * (vp_3b - vk_3b) - s3b.g_m * (vg_3b - vk_3b);
        let i_g3b_lin = s3b.ig - s3b.g_grid * (vg_3b - vk_3b);

        mna.stamp_current_source(N040, N042, i_p3a_lin);
        mna.stamp_current_source(N041, N042, i_g3a_lin);
        mna.stamp_current_source(N043, N045, i_p3b_lin);
        mna.stamp_current_source(N044, N045, i_g3b_lin);

        mna.stamp_conductance(N040, N042, s3a.g_plate);
        mna.stamp_conductance(N041, N042, s3a.g_grid);
        mna.stamp_transconductance(N040, N041, N042, s3a.g_m);

        mna.stamp_conductance(N043, N045, s3b.g_plate);
        mna.stamp_conductance(N044, N045, s3b.g_grid);
        mna.stamp_transconductance(N043, N044, N045, s3b.g_m);
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear_ab(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let vp_3a = x[N040];
        let vg_3a = x[N041];
        let vk_3a = x[N042];

        let vp_3b = x[N043];
        let vg_3b = x[N044];
        let vk_3b = x[N045];

        let s3a = self.v3a.calc(vp_3a - vk_3a, vg_3a - vk_3a);
        let s3b = self.v3b.calc(vp_3b - vk_3b, vg_3b - vk_3b);

        let i_p3a_lin = s3a.ip - s3a.g_plate * (vp_3a - vk_3a) - s3a.g_m * (vg_3a - vk_3a);
        let i_g3a_lin = s3a.ig - s3a.g_grid * (vg_3a - vk_3a);
        let i_p3b_lin = s3b.ip - s3b.g_plate * (vp_3b - vk_3b) - s3b.g_m * (vg_3b - vk_3b);
        let i_g3b_lin = s3b.ig - s3b.g_grid * (vg_3b - vk_3b);

        mna.stamp_current_source(N040, N042, i_p3a_lin);
        mna.stamp_current_source(N041, N042, i_g3a_lin);
        mna.stamp_current_source(N043, N045, i_p3b_lin);
        mna.stamp_current_source(N044, N045, i_g3b_lin);

        mna.stamp_conductance(N040, N042, s3a.g_plate);
        mna.stamp_conductance(N041, N042, s3a.g_grid);
        mna.stamp_transconductance(N040, N041, N042, s3a.g_m);

        mna.stamp_conductance(N043, N045, s3b.g_plate);
        mna.stamp_conductance(N044, N045, s3b.g_grid);
        mna.stamp_transconductance(N043, N044, N045, s3b.g_m);
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear_with_lu(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let vp_3a = x[N040];
        let vg_3a = x[N041];
        let vk_3a = x[N042];

        let vp_3b = x[N043];
        let vg_3b = x[N044];
        let vk_3b = x[N045];

        let s3a = self.v3a.calc(vp_3a - vk_3a, vg_3a - vk_3a);
        let s3b = self.v3b.calc(vp_3b - vk_3b, vg_3b - vk_3b);

        let i_p3a_lin = s3a.ip - s3a.g_plate * (vp_3a - vk_3a) - s3a.g_m * (vg_3a - vk_3a);
        let i_g3a_lin = s3a.ig - s3a.g_grid * (vg_3a - vk_3a);
        let i_p3b_lin = s3b.ip - s3b.g_plate * (vp_3b - vk_3b) - s3b.g_m * (vg_3b - vk_3b);
        let i_g3b_lin = s3b.ig - s3b.g_grid * (vg_3b - vk_3b);

        mna.stamp_current_source(N040, N042, i_p3a_lin);
        mna.stamp_current_source(N041, N042, i_g3a_lin);
        mna.stamp_current_source(N043, N045, i_p3b_lin);
        mna.stamp_current_source(N044, N045, i_g3b_lin);

        mna.stamp_conductance_with_lu(N040, N042, s3a.g_plate);
        mna.stamp_conductance_with_lu(N041, N042, s3a.g_grid);
        mna.stamp_transconductance_with_lu(N040, N041, N042, s3a.g_m);

        mna.stamp_conductance_with_lu(N043, N045, s3b.g_plate);
        mna.stamp_conductance_with_lu(N044, N045, s3b.g_grid);
        mna.stamp_transconductance_with_lu(N043, N044, N045, s3b.g_m);
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) -> f64 {
        mna.solve(self, v_in, N040);

        mna.update_capacitor_z_state(mna.x[N040], mna.x[N031], self.c26, &mut self.cap_z_state[0]);
        mna.update_capacitor_z_state(mna.x[N045], mna.x[N044], self.c30, &mut self.cap_z_state[1]);
        mna.update_capacitor_z_state_gnd(mna.x[N045], self.c31, &mut self.cap_z_state[2]);
        mna.update_capacitor_z_state(mna.x[N043], mna.x[N037], self.c33, &mut self.cap_z_state[3]);
        mna.update_capacitor_z_state(mna.x[N042], mna.x[N039], self.c34, &mut self.cap_z_state[4]);

        mna.update_capacitor_z_state(mna.x[N040], mna.x[N041], CAG, &mut self.cap_z_state[5]);
        mna.update_capacitor_z_state(mna.x[N040], mna.x[N042], CAK, &mut self.cap_z_state[6]);
        mna.update_capacitor_z_state(mna.x[N041], mna.x[N042], CGK, &mut self.cap_z_state[7]);

        mna.update_capacitor_z_state(mna.x[N043], mna.x[N044], CAG, &mut self.cap_z_state[8]);
        mna.update_capacitor_z_state(mna.x[N043], mna.x[N045], CAK, &mut self.cap_z_state[9]);
        mna.update_capacitor_z_state(mna.x[N044], mna.x[N045], CGK, &mut self.cap_z_state[10]);

        mna.x[N038]
    }
}

#[cfg(test)]
mod stage3 {
    use super::*;

    #[test]
    fn s3() {
        let mut c = Stage3::new();
        c.circuit.set_channel(Channel::Lead);

        let inputs = [-30.0, 0.0, 30.0];
        let mut outputs = [0.0, 0.0, 0.0];
        for i in 0..3 {
            outputs[i] = c.process(inputs[i]);
        }
        #[cfg(feature = "stats")] c.mna.print_stats("stage 3", 3.0);
        println!("{inputs:?} => {outputs:?}");
        println!("N032: {:.2}", c.mna.x[N032]);
        println!("N039: {:.2}", c.mna.x[N040]);
    }
}
