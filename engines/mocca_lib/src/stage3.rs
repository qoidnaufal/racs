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
    capacitors: Capacitors,
    pub rhythm1_master: VariResistor,
    pub rhythm2_master: VariResistor,
    pub lead_master: VariResistor,
    pub master: VariResistor,
    pub channel: Channel,

    pub v3a: TriodeModel,
    pub v3b: TriodeModel,
    triode_params: DZMultiParams<2>,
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

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    pub fn stamp_nl_neon(&self, state: &mut <Self as Mna>::State) {
        let TriodeSimdOutput {
            ig_eq,
            ip_eq,
            g_grid,
            g_gp: _,
            g_m,
            g_plate,
            det_inv: _,
        } = TriodeSimdOutput::dempwolf_zolzer_x2(
            &self.triode_params,
            [state.next_x[N041], state.next_x[N044]],
            [state.next_x[N040], state.next_x[N043]],
            [state.next_x[N042], state.next_x[N045]],
        );

        state.stamp_current_source(N041, N042, ig_eq[0]);
        state.stamp_current_source(N040, N042, ip_eq[0]);
        state.stamp_current_source(N044, N045, ig_eq[1]);
        state.stamp_current_source(N043, N045, ip_eq[1]);

        state.stamp_triode_conductance(N041, N040, N042, g_grid[0], g_plate[0], g_m[0]);
        state.stamp_triode_conductance(N044, N043, N045, g_grid[1], g_plate[1], g_m[1]);
    }

    #[inline(always)]
    pub fn stamp_nl(&self, state: &mut <Self as Mna>::State) {
        let vg_3a = state.next_x[N041];
        let vp_3a = state.next_x[N040];
        let vk_3a = state.next_x[N042];

        let vg_3b = state.next_x[N044];
        let vp_3b = state.next_x[N043];
        let vk_3b = state.next_x[N045];

        let s3a = self.v3a.dempwolf_zolzer(vg_3a - vk_3a, vp_3a - vk_3a);
        let s3b = self.v3b.dempwolf_zolzer(vg_3b - vk_3b, vp_3b - vk_3b);

        state.stamp_current_source(N041, N042, s3a.ig_eq);
        state.stamp_current_source(N040, N042, s3a.ip_eq);
        state.stamp_current_source(N044, N045, s3b.ig_eq);
        state.stamp_current_source(N043, N045, s3b.ip_eq);

        state.stamp_triode_conductance(N041, N040, N042, s3a.g_grid, s3a.g_plate, s3a.g_m);
        state.stamp_triode_conductance(N044, N043, N045, s3b.g_grid, s3b.g_plate, s3b.g_m);
    }
}

mna::build_capacitors!(
    Capacitors, NonLinearState, NODES, ELEM, LEN, {
        c26: 0.047e-6 => (N040, N031),
        c30: 120e-12  => (N045, N044),
        c31: 15e-6    => (N045,),
        c33: 0.047e-6 => (N043, N037),
        c34: 15e-6    => (N042, N039),

        v3a_cag: CAG  => (N040, N041),
        v3a_cak: CAK  => (N040, N042),
        v3a_cgk: CGK  => (N041, N042),

        v3b_cag: CAG  => (N043, N044),
        v3b_cak: CAK  => (N043, N045),
        v3b_cgk: CGK  => (N044, N045),
    }
);

impl Mna for Stage3 {
    type State = NonLinearState<NODES, ELEM, LEN>;

    fn new(sample_rate: f64) -> Self {
        Self {
            capacitors: Capacitors::new(sample_rate),
            rhythm1_master: VariResistor::new(R_RHYTHM1_MASTER, 0.5),
            rhythm2_master: VariResistor::new(R_RHYTHM2_MASTER, 0.5),
            lead_master: VariResistor::new(R_LEAD_MASTER, 0.5),
            master: VariResistor::new(R_MASTER, 0.5),
            channel: Channel::Lead,

            v3a: TriodeModel::Rsd1,
            v3b: TriodeModel::Rsd1,
            triode_params: DZMultiParams::new([TriodeModel::Rsd1, TriodeModel::Rsd1]),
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
        self.capacitors.update_sample_rate(new, old);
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

        self.capacitors.stamp(state);
    }

    fn stamp_reactive_state(&self, state: &mut Self::State) {
        self.capacitors.stamp_z_state(state);
    }

    fn set_input(&self, state: &mut Self::State, input: f64) {
        state.set_input(0, input);
        state.set_input(1, VC);
    }

    fn stamp_non_linear(&self, state: &mut Self::State) {
        #[cfg(target_feature = "neon")]
        self.stamp_nl_neon(state);

        #[cfg(not(target_feature = "neon"))]
        self.stamp_nl(state);
    }

    fn process(&mut self, state: &mut Self::State) -> f64 {
        state.solve(self, N040);
        self.capacitors.update_z_state(state);
        state.x[N038]
    }
}
