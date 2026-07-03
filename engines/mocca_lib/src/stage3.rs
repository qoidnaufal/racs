use math::matrix::Matrix;
use mna::circuit::*;
use mna::state::*;
use mna::components::triode::*;
use mna::components::linear::*;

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

pub struct Stage3 {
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
    triode_params: TriodeParams<2>,
}

const R_MASTER: f64 = 1e6;
const R_LEAD_MASTER: f64 = 250e3;
const R_RHYTHM2_MASTER: f64 = 250e3;
const R_RHYTHM1_MASTER: f64 = 250e3;

impl Stage3 {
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
        self.v3a = model;
        self.triode_params.update(model, 0);
    }

    pub fn set_v3b(&mut self, model: TriodeModel) {
        self.v3b = model;
        self.triode_params.update(model, 1);
    }
}

impl Mna for Stage3 {
    type State = NonLinearState<NODES, ELEM, LEN>;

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
            triode_params: TriodeParams::new_x2(TriodeModel::Rsd1, TriodeModel::Rsd1),
        }
    }

    fn stamp_resistors(&self, state: &mut Self::State) {
        const RESISTORS: Matrix<LEN, ELEM> = mna::build_resistor!(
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
        state.set_resistors(RESISTORS);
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

    fn stamp_linear(&self, state: &mut Self::State) {
        state.stamp_voltage_source_a_gnd(N041, 0);
        state.stamp_voltage_source_a_gnd(N030, 1);

        state.stamp_switch_ideal_gnd(N033, SWITCHES, 0, self.channel.is_lead_channel());
        state.stamp_switch_ideal_gnd(N034, SWITCHES, 1, self.channel.is_rhythm2_channel());
        state.stamp_switch_ideal_gnd(N036, SWITCHES, 2, self.channel.is_rhythm1_channel());
        state.stamp_switch_ideal_gnd(N039, SWITCHES, 3, self.channel.is_rhythm2_channel());

        state.stamp_vari_resistor(N032, N033, &self.lead_master);
        state.stamp_vari_resistor(N032, N034, &self.rhythm2_master);
        state.stamp_vari_resistor(N035, N036, &self.rhythm1_master);
        state.stamp_vari_resistor_gnd(N038, &self.master);

        state.stamp_capacitor(N040, N031, &self.c26);
        state.stamp_capacitor(N045, N044, &self.c30);
        state.stamp_capacitor_gnd(N045, &self.c31);
        state.stamp_capacitor(N043, N037, &self.c33);
        state.stamp_capacitor(N042, N039, &self.c34);

        state.stamp_capacitor(N040, N041, &self.v3a_cag);
        state.stamp_capacitor(N040, N042, &self.v3a_cak);
        state.stamp_capacitor(N041, N042, &self.v3a_cgk);

        state.stamp_capacitor(N043, N044, &self.v3b_cag);
        state.stamp_capacitor(N043, N045, &self.v3b_cak);
        state.stamp_capacitor(N044, N045, &self.v3b_cgk);
    }

    fn stamp_reactive_state(&self, state: &mut Self::State) {
        state.stamp_capacitor_z_state(N040, N031, &self.c26);
        state.stamp_capacitor_z_state(N045, N044, &self.c30);
        state.stamp_capacitor_z_state_gnd(N045, &self.c31);
        state.stamp_capacitor_z_state(N043, N037, &self.c33);
        state.stamp_capacitor_z_state(N042, N039, &self.c34);

        state.stamp_capacitor_z_state(N040, N041, &self.v3a_cag);
        state.stamp_capacitor_z_state(N040, N042, &self.v3a_cak);
        state.stamp_capacitor_z_state(N041, N042, &self.v3a_cgk);

        state.stamp_capacitor_z_state(N043, N044, &self.v3b_cag);
        state.stamp_capacitor_z_state(N043, N045, &self.v3b_cak);
        state.stamp_capacitor_z_state(N044, N045, &self.v3b_cgk);
    }

    fn set_input(&self, state: &mut Self::State, input: f64) {
        state.set_input(0, input);
        state.set_input(1, VC);
    }

    #[cfg(target_feature = "neon")]
    fn stamp_non_linear(&self, state: &mut Self::State) {
        let TriodeSimdOutput {
            ig_eq,
            ip_eq,
            g_grid,
            g_plate,
            g_m,
        } = TriodeSimdOutput::calc_simd_2(
            &self.triode_params,
            [state.next_x[N040], state.next_x[N043]],
            [state.next_x[N041], state.next_x[N044]],
            [state.next_x[N042], state.next_x[N045]],
        );

        // let i_p3a_lin = ip[0] - g_plate[0] * (vp_3a - vk_3a) - g_m[0] * (vg_3a - vk_3a);
        // let i_g3a_lin = ig[0] - g_grid[0] * (vg_3a - vk_3a);
        // let i_p3b_lin = ip[1] - g_plate[1] * (vp_3b - vk_3b) - g_m[1] * (vg_3b - vk_3b);
        // let i_g3b_lin = ig[1] - g_grid[1] * (vg_3b - vk_3b);

        state.stamp_current_source(N040, N042, ip_eq[0]);
        state.stamp_current_source(N041, N042, ig_eq[0]);
        state.stamp_current_source(N043, N045, ip_eq[1]);
        state.stamp_current_source(N044, N045, ig_eq[1]);

        state.stamp_triode_conductance(N041, N040, N042, g_grid[0], g_plate[0], g_m[0]);
        state.stamp_triode_conductance(N044, N043, N045, g_grid[1], g_plate[1], g_m[1]);
    }

    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear(&self, state: &mut Self::State) {
        let vp_3a = state.next_x[N040];
        let vg_3a = state.next_x[N041];
        let vk_3a = state.next_x[N042];

        let vp_3b = state.next_x[N043];
        let vg_3b = state.next_x[N044];
        let vk_3b = state.next_x[N045];

        let s3a = self.v3a.calc(vp_3a - vk_3a, vg_3a - vk_3a);
        let s3b = self.v3b.calc(vp_3b - vk_3b, vg_3b - vk_3b);

        let i_p3a_lin = s3a.ip - s3a.g_plate * (vp_3a - vk_3a) - s3a.g_m * (vg_3a - vk_3a);
        let i_g3a_lin = s3a.ig - s3a.g_grid * (vg_3a - vk_3a);
        let i_p3b_lin = s3b.ip - s3b.g_plate * (vp_3b - vk_3b) - s3b.g_m * (vg_3b - vk_3b);
        let i_g3b_lin = s3b.ig - s3b.g_grid * (vg_3b - vk_3b);

        state.stamp_current_source(N040, N042, i_p3a_lin);
        state.stamp_current_source(N041, N042, i_g3a_lin);
        state.stamp_current_source(N043, N045, i_p3b_lin);
        state.stamp_current_source(N044, N045, i_g3b_lin);

        state.stamp_triode_conductance(N041, N040, N042, s3a.g_grid, s3a.g_plate, s3a.g_m);
        state.stamp_triode_conductance(N044, N043, N045, s3b.g_grid, s3b.g_plate, s3b.g_m);
    }

    fn process(&mut self, state: &mut Self::State) -> f64 {
        state.solve2(self, N040);

        state.update_capacitor_z_state(N040, N031, &mut self.c26);
        state.update_capacitor_z_state(N045, N044, &mut self.c30);
        state.update_capacitor_z_state_gnd(N045, &mut self.c31);
        state.update_capacitor_z_state(N043, N037, &mut self.c33);
        state.update_capacitor_z_state(N042, N039, &mut self.c34);

        state.update_capacitor_z_state(N040, N041, &mut self.v3a_cag);
        state.update_capacitor_z_state(N040, N042, &mut self.v3a_cak);
        state.update_capacitor_z_state(N041, N042, &mut self.v3a_cgk);

        state.update_capacitor_z_state(N043, N044, &mut self.v3b_cag);
        state.update_capacitor_z_state(N043, N045, &mut self.v3b_cak);
        state.update_capacitor_z_state(N044, N045, &mut self.v3b_cgk);

        state.x[N038]
    }
}
