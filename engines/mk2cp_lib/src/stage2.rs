// use math::vector::VecF;
// use math::vecf;
use math::matrix::Matrix;
use mna::circuit::*;
use mna::state::NonLinearState;
use mna::components::triode::*;
use mna::components::linear::*;

const N014: usize = 0;
const N016: usize = 1;
const N017: usize = 2;
const N018: usize = 3;
const N022: usize = 4;
const N026: usize = 5;
const N027: usize = 6;
const N028: usize = 7;
const N029: usize = 8;
const N030: usize = 9;

const N019: usize = 10;
const N020: usize = 11;
const N021: usize = 12;
const N023: usize = 13;
const N024: usize = 14;
const N025: usize = 15;

const SWITCHES: usize = 3;
const NODES: usize = 16 + SWITCHES;
const VS: usize = 2;
const ELEM: usize = NODES + VS;
const LEN: usize = ELEM * ELEM;

pub struct Stage2 {
    capacitors: Capacitors,
    pub lead_drive: Potentiometer,
    pub lead: bool,
    pub bright_lead: bool,

    // 0: rhythm, 1: lead
    // cached_x: [VecF<ELEM>; 2],
    // cache_index: Option<usize>,

    pub v3b: TriodeModel,
    pub v4a: TriodeModel,
    triode_params: TriodeParams<2>,
}

impl Stage2 {
    pub fn set_lead_drive(&mut self, val: f64) {
        self.lead_drive.update(R_GAIN, val);
    }

    pub fn lead_bright(&mut self, active: bool) {
        self.bright_lead = active;
    }

    pub fn lead_channel(&mut self, active: bool) {
        if active != self.lead {
            // self.cache_index = Some(self.lead as usize);
            self.lead = active;
        }
    }

    pub fn set_v3b(&mut self, model: TriodeModel) {
        self.v3b = model;
        self.triode_params.update(model, 0);
    }

    pub fn set_v4a(&mut self, model: TriodeModel) {
        self.v4a = model;
        self.triode_params.update(model, 1);
    }

    // fn swap_state_if_necessary(&mut self, mna: &mut NonLinearState<NODES, ELEM, LEN>) {
    //     if let Some(idx) = self.cache_index.take() {
    //         self.cached_x[idx] = mna.x;
    //         mna.x = self.cached_x[1 - idx];
    //     }
    // }
}

const R_GAIN: f64 = 1e6;

mna::build_capacitors!(
    Capacitors, NonLinearState, NODES, ELEM, LEN, {
        c10: 0.047e-6 => (N014, N016),
        c11: 20e-12   => (N016, N030),
        c12: 47e-12   => (N030,),

        c14: 120e-12  => (N021, N019),
        c15: 2.2e-6   => (N021,),
        c17: 0.022e-6 => (N020, N022),
        c18: 1000e-12 => (N023,),
        c19: 1000e-12 => (N027, N024),
        c20: 0.22e-6  => (N025, N026), // bright lead
        c21: 0.047e-6 => (N024, N028),
        c22: 250e-12  => (N028, N029),
        c23: 500e-12  => (N029,),

        v3b_cag: CAG  => (N020, N019),
        v3b_cak: CAK  => (N020, N021),
        v3b_cgk: CGK  => (N019, N021),

        v4a_cag: CAG  => (N024, N023),
        v4a_cak: CAK  => (N024, N025),
        v4a_cgk: CGK  => (N023, N025),
    }
);

impl Mna for Stage2 {
    type State = NonLinearState<NODES, ELEM, LEN>;

    fn new(sample_rate: f64) -> Self {
        Self {
            capacitors: Capacitors::new(sample_rate),
            lead_drive: Potentiometer::new(R_GAIN, 0.7),
            lead: true,
            bright_lead: true,

            // cached_x: [vecf!(); 2],
            // cache_index: None,

            v3b: TriodeModel::Rsd1,
            v4a: TriodeModel::Rsd1,
            triode_params: TriodeParams::new_x2(TriodeModel::Rsd1, TriodeModel::Rsd1),
        }
    }

    fn stamp_resistors(&self, state: &mut Self::State) {
        const RESISTORS: Matrix<LEN, ELEM> = mna::build_resistor!(
            ELEM, NODES, {
                // --- rhythm path ---

                r10: 100e3 => (N016,),
                r11: 3.3e6 => (N016, N030),
                r12: 680e3 => (N030,),

                // --- lead path ---

                r13: 680e3 => (N017, N018),
                r14: 470e3 => (N019,),
                r15: 1.5e3 => (N021,),
                r16: 82e3  => (N027, N020),
                r17: 270e3 => (N022, N023),
                r18: 68e3  => (N023,),
                r19: 274e3 => (N027, N024),
                r20: 15e3  => (N026,),       // 15e3 / 6.8e3 / (22e3) mark iv
                r21: 3.3e3 => (N025,),
                r22: 220e3 => (N028, N029),
                r23: 100e3 => (N029,),
            }
        );
        state.set_resistors(RESISTORS);
    }

    fn update_sample_rate(&mut self, new: f64, old: f64) {
        self.capacitors.update_sample_rate(new, old);
    }

    #[inline]
    fn stamp_linear(&self, state: &mut Self::State) {
        state.stamp_voltage_source_a_gnd(N014, 0);
        state.stamp_voltage_source_a_gnd(N027, 1);

        state.stamp_switch_ideal(N016, N017, SWITCHES, 0, self.lead);
        state.stamp_switch_ideal(N029, N030, SWITCHES, 1, self.lead);
        state.stamp_switch_ideal_gnd(N026, SWITCHES, 2, self.bright_lead);

        state.stamp_potentiometer_gnd(N018, N019, &self.lead_drive);
        self.capacitors.stamp(state);
    }

    #[inline]
    fn stamp_reactive_state(&self, state: &mut Self::State) {
        self.capacitors.stamp_z_state(state);
    }

    fn set_input(&self, state: &mut Self::State, input: f64) {
        state.set_input(0, input);
        state.set_input(1, crate::VC);
    }

    #[inline]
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
            [state.next_x[N020], state.next_x[N024]],
            [state.next_x[N019], state.next_x[N023]],
            [state.next_x[N021], state.next_x[N025]],
        );

        // let i_p3b_lin = ip[0] - g_plate[0] * (v_p_3b - v_k_3b) - g_m[0] * (v_g_3b - v_k_3b);
        // let i_g3b_lin = ig[0] - g_grid[0] * (v_g_3b - v_k_3b);
        // let i_p4a_lin = ip[1] - g_plate[1] * (v_p_4a - v_k_4a) - g_m[1] * (v_g_4a - v_k_4a);
        // let i_g4a_lin = ig[1] - g_grid[1] * (v_g_4a - v_k_4a);

        state.stamp_current_source(N020, N021, ip_eq[0]);
        state.stamp_current_source(N019, N021, ig_eq[0]);
        state.stamp_current_source(N024, N025, ip_eq[1]);
        state.stamp_current_source(N023, N025, ig_eq[1]);

        state.stamp_triode_conductance(N019, N020, N021, g_grid[0], g_plate[0], g_m[0]);
        state.stamp_triode_conductance(N023, N024, N025, g_grid[1], g_plate[1], g_m[1]);
    }

    #[inline]
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear(&self, state: &mut Self::State) {
        let v_p_3b = state.next_x[N020];
        let v_g_3b = state.next_x[N019];
        let v_k_3b = state.next_x[N021];

        let v_p_4a = state.next_x[N024];
        let v_g_4a = state.next_x[N023];
        let v_k_4a = state.next_x[N025];

        let ts_3b = self.v3b.calc(v_p_3b - v_k_3b, v_g_3b - v_k_3b);
        let ts_4a = self.v4a.calc(v_p_4a - v_k_4a, v_g_4a - v_k_4a);

        let i_p3b_lin = ts_3b.ip - ts_3b.g_plate * (v_p_3b - v_k_3b) - ts_3b.g_m * (v_g_3b - v_k_3b);
        let i_g3b_lin = ts_3b.ig - ts_3b.g_grid * (v_g_3b - v_k_3b);
        let i_p4a_lin = ts_4a.ip - ts_4a.g_plate * (v_p_4a - v_k_4a) - ts_4a.g_m * (v_g_4a - v_k_4a);
        let i_g4a_lin = ts_4a.ig - ts_4a.g_grid * (v_g_4a - v_k_4a);

        state.stamp_current_source(N020, N021, i_p3b_lin);
        state.stamp_current_source(N019, N021, i_g3b_lin);
        state.stamp_current_source(N024, N025, i_p4a_lin);
        state.stamp_current_source(N023, N025, i_g4a_lin);

        state.stamp_triode_conductance(N019, N020, N021, ts_3b.g_grid, ts_3b.g_plate, ts_3b.g_m);
        state.stamp_triode_conductance(N023, N024, N025, ts_4a.g_grid, ts_4a.g_plate, ts_4a.g_m);
    }

    #[inline]
    fn process(&mut self, state: &mut Self::State) -> f64 {
        // self.swap_state_if_necessary(state);
        state.solve(self, N019);
        self.capacitors.update_z_state(state);

        state.x[N030]
    }
}

#[cfg(test)]
mod s2_standard {
    use math::vector::VecF;
    use mna::circuit::Circuit;
    use super::Stage2;
    use crate::stage1::Stage1;

    const NUM_SAMPLE: usize = 200;

    fn sine_wave() -> [f64; NUM_SAMPLE] {
        let mut b = [0f64; NUM_SAMPLE];
        (0..NUM_SAMPLE).for_each(|n| {
            let t = n as f64 / 48e3;
            b[n] = (2.0 * core::f64::consts::PI * 440.0 * t).sin();
        });
        b
    }

    #[test]
    fn abc() {
        let mut s1: Circuit<Stage1> = Circuit::new(48e3);
        let mut s2: Circuit<Stage2> = Circuit::new(48e3);
        let mut out: VecF<NUM_SAMPLE> = math::vecf!();
        let sine = sine_wave();
        for i in 0..NUM_SAMPLE {
            let out1 = s1.process(sine[i]);
            out[i] = s2.process(out1);
        }
        println!(" >> output: {out:?}");
        #[cfg(feature = "stats")]
        s2.state.stats.print_stats("stage2 - standard", NUM_SAMPLE as f64);
    }
}
