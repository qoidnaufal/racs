use components::triode::{self, TriodeModel, SimdState};
use components::linear::*;
use math::vector::VecF;
use math::matrix::Matrix;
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

mna::tonestack!(Stage3, V3AV3B, NODES, VS);

pub struct V3AV3B {
    pub rhythm1_master: VariResistor,
    pub rhythm2_master: VariResistor,
    pub lead_master: VariResistor,
    pub master: VariResistor,

    pub c26: Capacitor,
    pub c30: Capacitor,
    pub c31: Capacitor,
    pub c33: Capacitor,
    pub c34: Capacitor,

    pub v3a_cag: Capacitor,
    pub v3a_cak: Capacitor,
    pub v3a_cgk: Capacitor,

    pub v3b_cag: Capacitor,
    pub v3b_cak: Capacitor,
    pub v3b_cgk: Capacitor,

    pub channel: Channel,

    pub v3a: TriodeModel,
    pub v3b: TriodeModel,
}

const R_MASTER: f64 = 1e6;
const R_LEAD_MASTER: f64 = 250e3;
const R_RHYTHM2_MASTER: f64 = 250e3;
const R_RHYTHM1_MASTER: f64 = 250e3;

impl V3AV3B {
    pub fn set_master(&mut self, scale: f64) {
        self.master.update(R_MASTER, scale);
    }

    pub fn set_lead_master(&mut self, scale: f64) -> bool {
        self.lead_master.update(R_LEAD_MASTER, scale);
        self.channel.is_lead_channel()
    }

    pub fn set_rhythm2_master(&mut self, scale: f64) -> bool {
        self.rhythm2_master.update(R_RHYTHM2_MASTER, scale);
        self.channel.is_rhythm2_channel()
    }

    pub fn set_rhythm1_master(&mut self, scale: f64) -> bool {
        self.rhythm1_master.update(R_RHYTHM1_MASTER, scale);
        self.channel.is_rhythm1_channel()
    }

    pub fn set_channel(&mut self, channel: Channel) {
        self.channel = channel
    }

    pub fn set_v3a(&mut self, model: TriodeModel) {
        self.v3a = model
    }

    pub fn set_v3b(&mut self, model: TriodeModel) {
        self.v3b = model
    }
}

impl Model<NODES, ELEM, LEN> for V3AV3B {
    const LINEAR: Matrix<LEN, ELEM> = mna::build_resistor!(
        ELEM, NODES, {
            r24: 100e3 => (N030, N040),
            r25: 1.5e3 => (N042,),
            r26: 47e3  => (N031, N032),
            r27: 150e3 => (N032, N035),
            r28: 3.3e3 => (N035, N044),
            r29: 4.7e3 => (N035,),
            r30: 47e3  => (N044,),
            r31: 1e3   => (N045,),
            r32: 120e3 => (N030, N043),
            r33: 22e3  => (N037, N038),
            r34: 22e3  => (N039,),
        }
    );


    fn new(sample_rate: f64) -> Self {
        Self {
            rhythm1_master: VariResistor::new(R_RHYTHM1_MASTER, 0.5),
            rhythm2_master: VariResistor::new(R_RHYTHM2_MASTER, 0.5),
            lead_master: VariResistor::new(R_LEAD_MASTER, 0.5),
            master: VariResistor::new(R_MASTER, 0.5),

            c26: Capacitor::new(0.047e-6, sample_rate),
            c30: Capacitor::new(120e-12, sample_rate),
            c31: Capacitor::new(15e-6, sample_rate),
            c33: Capacitor::new(0.047e-6, sample_rate),
            c34: Capacitor::new(15e-6, sample_rate),

            v3a_cag: Capacitor::cag_triode(sample_rate),
            v3a_cak: Capacitor::cak_triode(sample_rate),
            v3a_cgk: Capacitor::cgk_triode(sample_rate),

            v3b_cag: Capacitor::cag_triode(sample_rate),
            v3b_cak: Capacitor::cak_triode(sample_rate),
            v3b_cgk: Capacitor::cgk_triode(sample_rate),

            channel: Channel::Lead,

            v3a: TriodeModel::Rsd1,
            v3b: TriodeModel::Rsd1,
        }
    }

    fn update_sample_rate(&mut self, new: f64, old: f64) {
        self.c26.update_sample_rate(new, old);
        self.c30.update_sample_rate(new, old);
        self.c31.update_sample_rate(new, old);
        self.c33.update_sample_rate(new, old);
        self.c34.update_sample_rate(new, old);

        self.v3a_cag.update_sample_rate(new, old);
        self.v3a_cak.update_sample_rate(new, old);
        self.v3a_cgk.update_sample_rate(new, old);

        self.v3b_cag.update_sample_rate(new, old);
        self.v3b_cak.update_sample_rate(new, old);
        self.v3b_cgk.update_sample_rate(new, old);
    }

    fn stamp_linear(&self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        mna.stamp_voltage_source_a_gnd(N041, 0);
        mna.stamp_voltage_source_a_gnd(N030, 1);

        mna.stamp_switch_ideal_gnd(N033, SWITCHES, 0, self.channel.is_lead_channel());
        mna.stamp_switch_ideal_gnd(N034, SWITCHES, 1, self.channel.is_rhythm2_channel());
        mna.stamp_switch_ideal_gnd(N036, SWITCHES, 2, self.channel.is_rhythm1_channel());
        mna.stamp_switch_ideal_gnd(N039, SWITCHES, 3, self.channel.is_rhythm2_channel());

        mna.stamp_vari_resistor(N032, N033, &self.lead_master);
        mna.stamp_vari_resistor(N032, N034, &self.rhythm2_master);
        mna.stamp_vari_resistor(N035, N036, &self.rhythm1_master);
        mna.stamp_vari_resistor_gnd(N038, &self.master);

        mna.stamp_capacitor(N040, N031, &self.c26);
        mna.stamp_capacitor(N045, N044, &self.c30);
        mna.stamp_capacitor_gnd(N045, &self.c31);
        mna.stamp_capacitor(N043, N037, &self.c33);
        mna.stamp_capacitor(N042, N039, &self.c34);

        mna.stamp_capacitor(N040, N041, &self.v3a_cag);
        mna.stamp_capacitor(N040, N042, &self.v3a_cak);
        mna.stamp_capacitor(N041, N042, &self.v3a_cgk);

        mna.stamp_capacitor(N043, N044, &self.v3b_cag);
        mna.stamp_capacitor(N043, N045, &self.v3b_cak);
        mna.stamp_capacitor(N044, N045, &self.v3b_cgk);
    }

    fn stamp_dynamic(&self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) {
        mna.set_input(0, v_in);
        mna.set_input(1, VC);

        mna.stamp_capacitor_z_state(N040, N031, &self.c26);
        mna.stamp_capacitor_z_state(N045, N044, &self.c30);
        mna.stamp_capacitor_z_state_gnd(N045, &self.c31);
        mna.stamp_capacitor_z_state(N043, N037, &self.c33);
        mna.stamp_capacitor_z_state(N042, N039, &self.c34);

        mna.stamp_capacitor_z_state(N040, N041, &self.v3a_cag);
        mna.stamp_capacitor_z_state(N040, N042, &self.v3a_cak);
        mna.stamp_capacitor_z_state(N041, N042, &self.v3a_cgk);

        mna.stamp_capacitor_z_state(N043, N044, &self.v3b_cag);
        mna.stamp_capacitor_z_state(N043, N045, &self.v3b_cak);
        mna.stamp_capacitor_z_state(N044, N045, &self.v3b_cgk);
    }

    #[cfg(target_feature = "neon")]
    fn stamp_non_linear(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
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
        } = triode::calc_simd_2(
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

    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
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

    fn process(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) -> f64 {
        mna.solve(self, v_in, N040);

        mna.update_capacitor_z_state(N040, N031, &mut self.c26);
        mna.update_capacitor_z_state(N045, N044, &mut self.c30);
        mna.update_capacitor_z_state_gnd(N045, &mut self.c31);
        mna.update_capacitor_z_state(N043, N037, &mut self.c33);
        mna.update_capacitor_z_state(N042, N039, &mut self.c34);

        mna.update_capacitor_z_state(N040, N041, &mut self.v3a_cag);
        mna.update_capacitor_z_state(N040, N042, &mut self.v3a_cak);
        mna.update_capacitor_z_state(N041, N042, &mut self.v3a_cgk);

        mna.update_capacitor_z_state(N043, N044, &mut self.v3b_cag);
        mna.update_capacitor_z_state(N043, N045, &mut self.v3b_cak);
        mna.update_capacitor_z_state(N044, N045, &mut self.v3b_cgk);

        mna.x[N038]
    }
}

#[cfg(test)]
mod stage3 {
    use super::*;

    #[test]
    fn s3() {
        let mut c = Stage3::new(48e3, 1.0);
        c.model.set_channel(Channel::Lead);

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
