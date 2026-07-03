use math::matrix::Matrix;
use mna::circuit::*;
use mna::state::NonLinearState;
use mna::components::triode::*;
use mna::components::linear::*;

use crate::VE;

const N003: usize = 0;
const N004: usize = 1;
const N005: usize = 2;
const N006: usize = 3; // pot
const N007: usize = 4; // pot
const N008: usize = 5; // pot
const N009: usize = 6; // pot
const N010: usize = 7;
const N011: usize = 8;

const N000: usize = 9;
const N001: usize = 10;
const N002: usize = 11;
const N013: usize = 12;
const N014: usize = 13;
const N015: usize = 14;

const SWITCHES: usize = 3;
const NODES: usize = 15 + SWITCHES;
const VS: usize = 2;
const ELEM: usize = NODES + VS;
const LEN: usize = ELEM * ELEM;

pub struct Stage1 {
    capacitors: Capacitors,

    pub vol: Potentiometer,
    pub treble: Potentiometer,
    pub bass: VariResistor,
    pub mid: VariResistor,

    pub bass_shift: bool,
    pub treble_shift: bool,
    pub bright: bool,

    pub v1a: TriodeModel,
    pub v1b: TriodeModel,
    triode_params: TriodeParams<2>,
}

const R_VOL1: f64 = 1e6;
const R_BASS: f64 = 250e3;
const R_MIDDLE: f64 = 10e3;
const R_TREBLE: f64 = 250e3;

impl Stage1 {
    /// val between 0-1
    pub fn set_volume1(&mut self, scale: f64) {
        self.vol.update(R_VOL1, scale);
    }

    /// val between 0-1
    pub fn set_treble(&mut self, scale: f64) {
        self.treble.update(R_TREBLE, scale);
    }

    /// val between 0-1
    pub fn set_bass(&mut self, scale: f64) {
        self.bass.update(R_BASS, scale);
    }

    /// val between 0-1
    pub fn set_middle(&mut self, scale: f64) {
        self.mid.update(R_MIDDLE, scale);
    }

    pub fn bass_shift(&mut self, active: bool) {
        // active = closed
        self.bass_shift = active
    }

    pub fn treble_shift(&mut self, active: bool) {
        // active = closed
        self.treble_shift = active
    }

    pub fn rhythm_bright(&mut self, active: bool) {
        // active = closed
        self.bright = active
    }

    pub fn set_v1a(&mut self, model: TriodeModel) {
        self.v1a = model;
        self.triode_params.update(model, 0);
    }

    pub fn set_v1b(&mut self, model: TriodeModel) {
        self.v1b = model;
        self.triode_params.update(model, 1);
    }
}

mna::build_capacitors!(
    Capacitors, NonLinearState, NODES, ELEM, LEN, {
        c2: 0.47e-6       => (N002,),
        c3: 15e-6         => (N002, N003), // 15µ or 22µ
        c4: 0.047e-6      => (N004, N009),
        c5: 0.1e-6        => (N004, N008),
        c6: 250e-12       => (N001, N006),
        c7: 750e-12       => (N001, N005),
        c9: 15e-6         => (N015,),      // 15µ or 22µ
        c_bright: 180e-12 => (N011, N013),

        v1a_cag: CAG      => (N001, N000),
        v1a_cak: CAK      => (N001, N002),
        v1a_cgk: CGK      => (N000, N002),

        v1b_cag: CAG      => (N014, N013),
        v1b_cak: CAK      => (N014, N015),
        v1b_cgk: CGK      => (N013, N015),
    }
);

impl Mna for Stage1 {
    type State = NonLinearState<NODES, ELEM, LEN>;

    fn new(sample_rate: f64) -> Self {
        let model = TriodeModel::Rsd1;
        let triode_params = TriodeParams::new_x2(model, model);

        Self {
            capacitors: Capacitors::new(sample_rate),
            vol: Potentiometer::new(R_VOL1, 0.75),
            treble: Potentiometer::new(R_TREBLE, 0.8),
            bass: VariResistor::new(R_BASS, 0.25),
            mid: VariResistor::new(R_MIDDLE, 0.33),

            bass_shift: false,
            treble_shift: true,
            bright: false,

            v1a: model,
            v1b: model,
            triode_params,
        }
    }

    fn stamp_resistors(&self, state: &mut Self::State) {
        const RESISTORS: Matrix<LEN, ELEM> = mna::build_resistor!(
            ELEM, NODES, {
                r1: 1e6   => (N000,),
                r2: 1.5e3 => (N002,),
                r3: 15e3  => (N003,),
                r4: 150e3 => (N010, N001),
                r5: 100e3 => (N001, N004),
                r6: 10e6  => (N005, N006),
                r8: 100e3 => (N010, N014),
                r9: 1.5e3 => (N015,),
            }
        );
        state.set_resistors(RESISTORS);
    }

    fn update_sample_rate(&mut self, new: f64, old: f64) {
        self.capacitors.update_sample_rate(new, old);
    }

    #[inline]
    fn stamp_linear(&self, state: &mut Self::State) {
        state.stamp_voltage_source_a_gnd(N000, 0);
        state.stamp_voltage_source_a_gnd(N010, 1);

        state.stamp_switch_ideal_gnd(N003, SWITCHES, 0, self.bass_shift);
        state.stamp_switch_ideal(N005, N006, SWITCHES, 1, self.treble_shift);
        state.stamp_switch_ideal(N007, N011, SWITCHES, 2, self.bright);

        state.stamp_potentiometer(N006, N007, N008, &self.treble);
        state.stamp_vari_resistor(N008, N009, &self.bass);
        state.stamp_vari_resistor_gnd(N009, &self.mid);
        state.stamp_potentiometer_gnd(N007, N013, &self.vol);

        self.capacitors.stamp(state);
    }

    #[inline]
    fn stamp_reactive_state(&self, state: &mut Self::State) {
        self.capacitors.stamp_z_state(state);
    }

    fn set_input(&self, state: &mut Self::State, input: f64) {
        state.set_input(0, input);
        state.set_input(1, VE);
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
            [state.next_x[N001], state.next_x[N014]],
            [state.next_x[N000], state.next_x[N013]],
            [state.next_x[N002], state.next_x[N015]],
        );

        // let i_g_1a = ig[0] - g_grid[0] * (v_g_1a - v_k_1a);
        // let i_p_1a = ip[0] - g_plate[0] * (v_p_1a - v_k_1a) - g_m[0] * (v_g_1a - v_k_1a);
        // let i_g_1b = ig[1] - g_grid[1] * (v_g_1b - v_k_1b);
        // let i_p_1b = ip[1] - g_plate[1] * (v_p_1b - v_k_1b) - g_m[1] * (v_g_1b - v_k_1b);

        state.stamp_current_source(N000, N002, ig_eq[0]);
        state.stamp_current_source(N001, N002, ip_eq[0]);
        state.stamp_current_source(N013, N015, ig_eq[1]);
        state.stamp_current_source(N014, N015, ip_eq[1]);

        state.stamp_triode_conductance(N000, N001, N002, g_grid[0], g_plate[0], g_m[0]);
        state.stamp_triode_conductance(N013, N014, N015, g_grid[1], g_plate[1], g_m[1]);
    }

    #[inline]
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear(&self, state: &mut Self::State) {
        let v_g_1a = state.next_x[N000];
        let v_p_1a = state.next_x[N001];
        let v_k_1a = state.next_x[N002];

        let v_g_1b = state.next_x[N013];
        let v_p_1b = state.next_x[N014];
        let v_k_1b = state.next_x[N015];

        let state_1a = self.v1a.calc(v_p_1a - v_k_1a, v_g_1a - v_k_1a);
        let state_1b = self.v1b.calc(v_p_1b - v_k_1b, v_g_1b - v_k_1b);

        let i_p_1a = state_1a.ip - state_1a.g_plate * (v_p_1a - v_k_1a) - state_1a.g_m * (v_g_1a - v_k_1a);
        let i_g_1a = state_1a.ig - state_1a.g_grid * (v_g_1a - v_k_1a);
        let i_p_1b = state_1b.ip - state_1b.g_plate * (v_p_1b - v_k_1b) - state_1b.g_m * (v_g_1b - v_k_1b);
        let i_g_1b = state_1b.ig - state_1b.g_grid * (v_g_1b - v_k_1b);

        state.stamp_current_source(N001, N002, i_p_1a);
        state.stamp_current_source(N000, N002, i_g_1a);
        state.stamp_current_source(N014, N015, i_p_1b);
        state.stamp_current_source(N013, N015, i_g_1b);

        state.stamp_triode_conductance(N000, N001, N002, state_1a.g_grid, state_1a.g_plate, state_1a.g_m);
        state.stamp_triode_conductance(N013, N014, N015, state_1b.g_grid, state_1b.g_plate, state_1b.g_m);
    }

    #[inline]
    fn process(&mut self, state: &mut Self::State) -> f64 {
        state.solve(self, N000);
        self.capacitors.update_z_state(state);
        state.x[N014]
    }
}

#[cfg(test)]
mod s1_standard_mna {
    use super::*;
    use math::vector::VecF;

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
        let mut s: Circuit<Stage1> = Circuit::new(48e3);
        let mut out: VecF<NUM_SAMPLE> = math::vecf!();
        let sine = sine_wave();
        for i in 0..NUM_SAMPLE {
            out[i] = s.process(sine[i]);
        }
        println!(" >> output: {out:?}");
        #[cfg(feature = "stats")]
        s.state.stats.print_stats("stage2 - standard", NUM_SAMPLE as f64);
    }
}
