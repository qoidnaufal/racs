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
    pub c2: Capacitor,
    pub c3: Capacitor, // highpass for low-freq

    // --- eq sections ---
    pub c4: Capacitor,
    pub c5: Capacitor,
    pub c6: Capacitor,
    pub c7: Capacitor,
    pub c_bright: Capacitor,

    pub vol: Potentiometer,
    pub treble: Potentiometer,
    pub bass: VariResistor,
    pub mid: VariResistor,

    pub c9: Capacitor,

    pub v1a_cag: Capacitor,
    pub v1a_cak: Capacitor,
    pub v1a_cgk: Capacitor,
    pub v1b_cag: Capacitor,
    pub v1b_cak: Capacitor,
    pub v1b_cgk: Capacitor,

    pub bass_shift: bool,
    pub treble_shift: bool,
    pub bright: bool,

    pub v1a: TriodeModel,
    pub v1b: TriodeModel,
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
        self.v1a = model
    }

    pub fn set_v1b(&mut self, model: TriodeModel) {
        self.v1b = model
    }
}

impl Mna for Stage1 {
    type State = NonLinearState<NODES, ELEM, LEN>;

    fn new(sample_rate: f64) -> Self {
        Self {
            vol: Potentiometer::new(R_VOL1, 0.75),
            treble: Potentiometer::new(R_TREBLE, 0.8),
            bass: VariResistor::new(R_BASS, 0.25),
            mid: VariResistor::new(R_MIDDLE, 0.33),

            c2: Capacitor::new(0.47e-6, sample_rate),
            c3: Capacitor::new(22e-6, sample_rate),    // bass_shift -> 22e-6 / 15e6
            c4: Capacitor::new(0.047e-6, sample_rate),
            c5: Capacitor::new(0.1e-6, sample_rate),
            c6: Capacitor::new(250e-12, sample_rate),
            c7: Capacitor::new(750e-12, sample_rate),
            c9: Capacitor::new(22e-6, sample_rate),    // v1b cathode bypass 22e-6 / 15e-6
            c_bright: Capacitor::new(180e-12, sample_rate),

            v1a_cag: Capacitor::cag_triode(sample_rate),
            v1a_cak: Capacitor::cak_triode(sample_rate),
            v1a_cgk: Capacitor::cgk_triode(sample_rate),

            v1b_cag: Capacitor::cag_triode(sample_rate),
            v1b_cak: Capacitor::cak_triode(sample_rate),
            v1b_cgk: Capacitor::cgk_triode(sample_rate),

            bass_shift: false,
            treble_shift: true,
            bright: false,

            v1a: TriodeModel::Rsd1,
            v1b: TriodeModel::Rsd1,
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
        self.c2.update_sample_rate(new, old);
        self.c3.update_sample_rate(new, old);
        self.c4.update_sample_rate(new, old);
        self.c5.update_sample_rate(new, old);
        self.c6.update_sample_rate(new, old);
        self.c7.update_sample_rate(new, old);
        self.c9.update_sample_rate(new, old);
        self.c_bright.update_sample_rate(new, old);

        self.v1a_cag.update_sample_rate(new, old);
        self.v1a_cak.update_sample_rate(new, old);
        self.v1a_cgk.update_sample_rate(new, old);

        self.v1b_cag.update_sample_rate(new, old);
        self.v1b_cak.update_sample_rate(new, old);
        self.v1b_cgk.update_sample_rate(new, old);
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

        state.stamp_capacitor_gnd(N002, &self.c2);
        state.stamp_capacitor(N002, N003, &self.c3); // bass_shift -> 22e-6
        state.stamp_capacitor(N004, N009, &self.c4);
        state.stamp_capacitor(N004, N008, &self.c5);
        state.stamp_capacitor(N001, N006, &self.c6);
        state.stamp_capacitor(N001, N005, &self.c7);
        state.stamp_capacitor(N011, N013, &self.c_bright);
        state.stamp_capacitor_gnd(N015, &self.c9);

        state.stamp_capacitor(N001, N000, &self.v1a_cag);
        state.stamp_capacitor(N001, N002, &self.v1a_cak);
        state.stamp_capacitor(N000, N002, &self.v1a_cgk);

        state.stamp_capacitor(N014, N013, &self.v1b_cag);
        state.stamp_capacitor(N014, N015, &self.v1b_cak);
        state.stamp_capacitor(N013, N015, &self.v1b_cgk);
    }

    #[inline]
    fn stamp_reactive_state(&self, state: &mut Self::State) {
        state.stamp_capacitor_z_state_gnd(N002, &self.c2);
        state.stamp_capacitor_z_state(N002, N003, &self.c3);
        state.stamp_capacitor_z_state(N004, N009, &self.c4);
        state.stamp_capacitor_z_state(N004, N008, &self.c5);
        state.stamp_capacitor_z_state(N001, N006, &self.c6);
        state.stamp_capacitor_z_state(N001, N005, &self.c7);
        state.stamp_capacitor_z_state(N011, N013, &self.c_bright);
        state.stamp_capacitor_z_state_gnd(N015, &self.c9);

        state.stamp_capacitor_z_state(N001, N000, &self.v1a_cag);
        state.stamp_capacitor_z_state(N001, N002, &self.v1a_cak);
        state.stamp_capacitor_z_state(N000, N002, &self.v1a_cgk);

        state.stamp_capacitor_z_state(N014, N013, &self.v1b_cag);
        state.stamp_capacitor_z_state(N014, N015, &self.v1b_cak);
        state.stamp_capacitor_z_state(N013, N015, &self.v1b_cgk);
    }

    fn set_input(&self, state: &mut Self::State, input: f64) {
        state.set_input(0, input);
        state.set_input(1, VE);
    }

    #[inline]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear(&self, state: &mut Self::State) {
        let v_g_1a = state.next_x[N000];
        let v_p_1a = state.next_x[N001];
        let v_k_1a = state.next_x[N002];

        let v_g_1b = state.next_x[N013];
        let v_p_1b = state.next_x[N014];
        let v_k_1b = state.next_x[N015];

        let TriodeSimdOutput {
            ig,
            ip,
            g_grid,
            g_plate,
            g_m,
        } = TriodeSimdOutput::calc_simd_2(
            self.v1a,
            self.v1b,
            [v_p_1a - v_k_1a, v_p_1b - v_k_1b],
            [v_g_1a - v_k_1a, v_g_1b - v_k_1b]
        );

        let i_g_1a = ig[0] - g_grid[0] * (v_g_1a - v_k_1a);
        let i_p_1a = ip[0] - g_plate[0] * (v_p_1a - v_k_1a) - g_m[0] * (v_g_1a - v_k_1a);
        let i_g_1b = ig[1] - g_grid[1] * (v_g_1b - v_k_1b);
        let i_p_1b = ip[1] - g_plate[1] * (v_p_1b - v_k_1b) - g_m[1] * (v_g_1b - v_k_1b);

        state.stamp_current_source(N000, N002, i_g_1a);
        state.stamp_current_source(N001, N002, i_p_1a);
        state.stamp_current_source(N013, N015, i_g_1b);
        state.stamp_current_source(N014, N015, i_p_1b);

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

        state.update_capacitor_z_state_gnd(N002, &mut self.c2);
        state.update_capacitor_z_state(N002, N003, &mut self.c3);
        state.update_capacitor_z_state(N004, N009, &mut self.c4);
        state.update_capacitor_z_state(N004, N008, &mut self.c5);
        state.update_capacitor_z_state(N001, N006, &mut self.c6);
        state.update_capacitor_z_state(N001, N005, &mut self.c7);
        state.update_capacitor_z_state(N011, N013, &mut self.c_bright);
        state.update_capacitor_z_state_gnd(N015, &mut self.c9);

        state.update_capacitor_z_state(N001, N000, &mut self.v1a_cag);
        state.update_capacitor_z_state(N001, N002, &mut self.v1a_cak);
        state.update_capacitor_z_state(N000, N002, &mut self.v1a_cgk);

        state.update_capacitor_z_state(N014, N013, &mut self.v1b_cag);
        state.update_capacitor_z_state(N014, N015, &mut self.v1b_cak);
        state.update_capacitor_z_state(N013, N015, &mut self.v1b_cgk);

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
