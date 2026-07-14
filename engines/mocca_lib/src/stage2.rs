use math::vector::VecF;
use math::vecf;
use math::matrix::Matrix;
use mna::circuit::*;
use mna::state::NonLinearState;
use mna::components::triode::*;
use mna::components::linear::*;

use crate::VC;
use crate::Channel;

const N012: usize = 0;
const N015: usize = 1;
const N016: usize = 2;
const N017: usize = 3;
const N018: usize = 4;
const N019: usize = 5;
const N020: usize = 6;
const N021: usize = 7;
const N022: usize = 8;
const N023: usize = 9;
const N041: usize = 10;

const N024: usize = 11;
const N025: usize = 12;
const N026: usize = 13;
const N027: usize = 14;
const N028: usize = 15;
const N029: usize = 16;

const SWITCHES: usize = 5;
const NODES: usize = 17 + SWITCHES;
const VS: usize = 2;
const ELEM: usize = NODES + VS;
const LEN: usize = ELEM * ELEM;

pub struct Stage2 {
    capacitors: Capacitors,
    pub lead_drive: Potentiometer,
    pub channel: Channel,
    pub bright_lead: bool,
    cached_x: [VecF<ELEM>; 3],
    cache_index: Option<usize>,

    pub v2a: TriodeModel,
    pub v2b: TriodeModel,
    triode_params: DZMultiParams<2>,
}

impl Stage2 {
    pub fn set_lead_drive(&mut self, val: f64) -> bool {
        self.lead_drive.update(R_LEAD_DRIVE, val);
        self.channel.is_lead_channel()
    }

    pub fn toggle_lead_bright(&mut self, active: bool) -> bool {
        self.bright_lead = active;
        self.channel.is_lead_channel()
    }

    pub fn set_channel(&mut self, channel: Channel) {
        if channel != self.channel {
            self.cache_index = Some(self.channel as usize);
            self.channel = channel;
        }
    }

    fn swap_state_if_necessary(&mut self, state: &mut <Self as Mna>::State) {
        if let Some(idx) = self.cache_index.take() {
            self.cached_x[idx] = state.x;
            state.x = self.cached_x[self.channel as usize];
        }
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
            [state.next_x[N025], state.next_x[N028]],
            [state.next_x[N024], state.next_x[N027]],
            [state.next_x[N026], state.next_x[N029]],
        );

        state.stamp_current_source(N025, N026, ig_eq[0]);
        state.stamp_current_source(N024, N026, ip_eq[0]);
        state.stamp_current_source(N028, N029, ig_eq[1]);
        state.stamp_current_source(N027, N029, ip_eq[1]);

        state.stamp_triode_conductance(N025, N024, N026, g_grid[0], g_plate[0], g_m[0]);
        state.stamp_triode_conductance(N028, N027, N029, g_grid[1], g_plate[1], g_m[1]);
    }

    #[inline(always)]
    pub fn stamp_nl(&self, state: &mut <Self as Mna>::State) {
        let v_g_2a = state.next_x[N025];
        let v_p_2a = state.next_x[N024];
        let v_k_2a = state.next_x[N026];

        let v_g_2b = state.next_x[N028];
        let v_p_2b = state.next_x[N027];
        let v_k_2b = state.next_x[N029];

        let ts_2a = self.v2a.dempwolf_zolzer(v_g_2a - v_k_2a, v_p_2a - v_k_2a);
        let ts_2b = self.v2b.dempwolf_zolzer(v_g_2b - v_k_2b, v_p_2b - v_k_2b);

        state.stamp_current_source(N025, N026, ts_2a.ig_eq);
        state.stamp_current_source(N024, N026, ts_2a.ip_eq);
        state.stamp_current_source(N028, N029, ts_2b.ig_eq);
        state.stamp_current_source(N027, N029, ts_2b.ip_eq);

        state.stamp_triode_conductance(N025, N024, N026, ts_2a.g_grid, ts_2a.g_plate, ts_2a.g_m);
        state.stamp_triode_conductance(N028, N027, N029, ts_2b.g_grid, ts_2b.g_plate, ts_2b.g_m);
    }
}

mna::build_capacitors!(
    Capacitors, NonLinearState, NODES, ELEM, LEN, {
        c10: 0.047e-6 => (N012, N015),
        c11: 20e-12   => (N015, N041),
        c12: 47e-12   => (N041,),

        c14: 120e-12  => (N025, N026),
        c15: 2.2e-6   => (N026,),
        c17: 0.022e-6 => (N019, N024),
        c18: 1000e-12 => (N028,),
        c19: 1000e-12 => (N018, N027),
        c20: 0.22e-12 => (N023, N029),
        c21: 0.047e-6 => (N020, N027),
        c22: 250e-12  => (N020, N021),
        c23: 500e-12  => (N021,),

        v2a_cag: CAG  => (N024, N025),
        v2a_cak: CAK  => (N024, N026),
        v2a_cgk: CGK  => (N025, N026),

        v2b_cag: CAG  => (N027, N028),
        v2b_cak: CAK  => (N027, N029),
        v2b_cgk: CGK  => (N028, N029),
    }
);

const R_LEAD_DRIVE: f64 = 1e6;

impl Mna for Stage2 {
    type State = NonLinearState<NODES, ELEM, LEN>;

    fn new(sample_rate: f64) -> Self {
        Self {
            capacitors: Capacitors::new(sample_rate),
            lead_drive: Potentiometer::new(R_LEAD_DRIVE, 0.7),
            channel: Channel::Lead,
            bright_lead: true,
            cached_x: [vecf!(); 3],
            cache_index: None,

            v2a: TriodeModel::Rsd1,
            v2b: TriodeModel::Rsd1,
            triode_params: DZMultiParams::new([TriodeModel::Rsd1, TriodeModel::Rsd1]),
        }
    }

    fn stamp_resistors(&self, state: &mut Self::State) {
        const RESISTORS: Matrix<LEN, ELEM> = mna::build_resistor!(
            ELEM, NODES, {
                // --- rhythm path ---
                r10: 100e3 => (N015,),
                r11: 3.3e6 => (N015, N041),
                r12: 680e3 => (N041, N022),
                // --- lead path ---
                r13: 680e3 => (N016, N017),
                r14: 475e3 => (N025,),
                r15: 1.5e3 => (N026,),
                r16: 82e3  => (N018, N024),
                r17: 270e3 => (N019, N028),
                r18: 68e3  => (N028,),
                r19: 270e3 => (N018, N027),
                r20: 22e3  => (N023,),
                r21: 3.3e3 => (N029,),
                r22: 220e3 => (N020, N021),
                r23: 100e3 => (N021,),
            }
        );
        state.set_resistors(RESISTORS);
    }

    fn update_sample_rate(&mut self, new: f64, old: f64) {
        self.capacitors.update_sample_rate(new, old);
    }

    fn stamp_linear(&self, state: &mut Self::State) {
        state.stamp_voltage_source_a_gnd(N012, 0);
        state.stamp_voltage_source_a_gnd(N018, 1);

        state.stamp_switch_ideal(N015, N016, SWITCHES, 0, self.channel.is_lead_channel());
        state.stamp_switch_ideal(N021, N041, SWITCHES, 1, self.channel.is_lead_channel());
        state.stamp_switch_ideal(N015, N041, SWITCHES, 2, self.channel.is_rhythm2_channel());
        state.stamp_switch_ideal_gnd(N022, SWITCHES, 3, !self.channel.is_rhythm2_channel());
        state.stamp_switch_ideal_gnd(N023, SWITCHES, 4, self.bright_lead);

        self.capacitors.stamp(state);
        state.stamp_potentiometer_gnd(N017, N025, &self.lead_drive);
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
        self.swap_state_if_necessary(state);
        state.solve(self, N024);
        self.capacitors.update_z_state(state);

        state.x[N041]
    }
}
