use math::matrix::Matrix;
use mna::state2::MnaState2;
use mna::state2::Model;
use mna::state2::Circuit;
use mna::state2::ReactiveBuilder;
use mna::state2::VariablesBuilder;
use components::triode::{self, TriodeModel, SimdState};
use components::linear::*;

const N003: usize = 0;
const N004: usize = 1;
const N005: usize = 2;
const N010: usize = 3;
const N011: usize = 4;

const N006: usize = 5;  // pot
const N007: usize = 6;  // pot
const N008: usize = 7;  // pot
const N009: usize = 8;  // pot

const N000: usize = 9;  // nl
const N001: usize = 10; // nl
const N002: usize = 11; // nl
const N013: usize = 12; // nl
const N014: usize = 13; // nl
const N015: usize = 14; // nl

const NODES: usize = 15;
const VS: usize = 2;
const SWITCHES: usize = 3;
const NUM_X: usize = 14;

const R_VOL1: f64 = 1e6;
const R_BASS: f64 = 250e3;
const R_MIDDLE: f64 = 10e3;
const R_TREBLE: f64 = 250e3;

mna::define_state!(Stage1, Stage1Inner, NODES, VS, SWITCHES, 2, 2, 2, NUM_X);

mna::build_resistor!(
    NODES, ResistorState, 14 {
        r1: 1e6              => (N000,),
        r2: 1.5e3            => (N002,),
        r3: 15e3             => (N003,),
        r4: 150e3            => (N010, N001),
        r5: 100e3            => (N001, N004),
        r6: 10e6             => (N005, N006),
        r8: 100e3            => (N010, N014),
        r9: 1.5e3            => (N015,),

        vol_top: R_VOL1      => (N007, N013),
        vol_bot: R_VOL1      => (N013,),
        treble_top: R_TREBLE => (N006, N007),
        treble_bot: R_TREBLE => (N007, N008),
        bass: R_BASS         => (N008, N009),
        mid: R_MIDDLE        => (N009,)
    }
);

// mna::build_reactive!(
//     NODES, ReactiveState,
//     c: 14 {
//         c2: 0.47e-6          => (N002,),
//         c3: 22e-6            => (N002, N003), // bass_shift -> 22e-6 / 15e6
//         c4: 0.047e-6         => (N004, N009),
//         c5: 0.1e-6           => (N004, N008),
//         c6: 250e-12          => (N001, N006),
//         c7: 750e-12          => (N001, N005),
//         c_bright: 180e-12    => (N011, N013),
//         c9: 22e-6            => (N015,),      // v1b cathode bypass 22e-6 / 15e-6

//         v1a_cag: triode::CAG => (N001, N000),
//         v1a_cak: triode::CAK => (N001, N002),
//         v1a_cgk: triode::CGK => (N000, N002),
//         v1b_cag: triode::CAG => (N014, N013),
//         v1b_cak: triode::CAK => (N014, N015),
//         v1b_cgk: triode::CGK => (N013, N015),
//     }
// );

pub struct Stage1Inner {
    pub vol: Potentiometer,
    pub treble: Potentiometer,
    pub bass: VariResistor,
    pub mid: VariResistor,

    pub bass_shift: bool,
    pub treble_shift: bool,
    pub bright: bool,

    pub v1a: TriodeModel,
    pub v1b: TriodeModel,
}

impl Stage1Inner {
    pub fn set_vol(&mut self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>, scale: f64) {
        const G_VOL: f64 = 1.0 / R_VOL1;
        self.vol.update(R_VOL1, scale);
        mna.update_variable_state(1.0/(self.vol.g_top - G_VOL), 0);
        mna.update_variable_state(1.0/(self.vol.g_bot - G_VOL), 1);
    }

    pub fn set_treble(&mut self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>, scale: f64) {
        const G_TREBLE: f64 = 1.0 / R_TREBLE;
        self.treble.update(R_TREBLE, scale);
        mna.update_variable_state(1.0/(self.treble.g_top - G_TREBLE), 2);
        mna.update_variable_state(1.0/(self.treble.g_bot - G_TREBLE), 3);
    }

    pub fn set_bass(&mut self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>, scale: f64) {
        const G_BASS: f64 = 1.0 / R_BASS;
        self.bass.update(R_BASS, scale);
        mna.update_variable_state(1.0/(self.bass.g - G_BASS), 4);
    }

    pub fn set_mid(&mut self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>, scale: f64) {
        const G_MID: f64 = 1.0 / R_MIDDLE;
        self.mid.update(R_MIDDLE, scale);
        mna.update_variable_state(1.0/(self.mid.g - G_MID), 5);
    }

    pub fn toggle_bass_shift(&mut self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>, active: bool) {
        self.bass_shift = active;
        mna.update_switch_state_grounded(N003, 0, active);
    }

    pub fn toggle_treble_shift(&mut self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>, active: bool) {
        self.treble_shift = active;
        mna.update_switch_state(N005, N006, 1, active);
    }

    pub fn toggle_bright(&mut self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>, active: bool) {
        self.bright = active;
        mna.update_switch_state(N007, N011, 2, active);
    }
}

impl Model<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X> for Stage1Inner {
    fn new() -> Self {
        Self {
            vol: Potentiometer::new(R_VOL1, 0.7),
            treble: Potentiometer::new(R_TREBLE, 0.8),
            bass: VariResistor::new(R_BASS, 0.2),
            mid: VariResistor::new(R_MIDDLE, 0.33),
            bass_shift: false,
            treble_shift: true,
            bright: false,
            v1a: TriodeModel::Rsd1,
            v1b: TriodeModel::Rsd1,
        }
    }

    fn set_constant_input_state(&self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>) {
        mna.stamp_voltage_source_incident(N000, 0);
        mna.stamp_voltage_source_incident(N010, 1);
        mna.set_input(1, crate::VE3);
    }

    fn build_resistor_state(&self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>) {
        mna.set_resistor_state(ResistorState::STATE.as_slice());
    }

    fn build_reactive_state(&self, builder: &mut ReactiveBuilder<'_, NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>) {
        builder
            .stamp_capacitor_grounded(N002, 0.047e-6)
            .stamp_capacitor(N002, N003, 22e-6)       // bass_shift -> 22e-6 / 15e-6
            .stamp_capacitor(N004, N009, 0.047e-6)
            .stamp_capacitor(N004, N008, 0.1e-6)
            .stamp_capacitor(N001, N006, 250e-12)
            .stamp_capacitor(N001, N005, 750e-12)
            .stamp_capacitor(N011, N013, 180e-12)
            .stamp_capacitor_grounded(N015, 22e-6)    // v1b cathode bypass -> 22e-6 / 15e-6
            .stamp_capacitor(N001, N000, triode::CAG)
            .stamp_capacitor(N001, N002, triode::CAK)
            .stamp_capacitor(N000, N002, triode::CGK)
            .stamp_capacitor(N014, N013, triode::CAG)
            .stamp_capacitor(N014, N015, triode::CAK)
            .stamp_capacitor(N013, N015, triode::CGK)
            .finish();
    }

    fn build_variables(&self, builder: &mut VariablesBuilder<'_, NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL>) {
        builder
            .stamp_switch_ideal_grounded(N003, self.bass_shift)
            .stamp_switch_ideal(N005, N006, self.treble_shift)
            .stamp_switch_ideal(N007, N011, self.bright)
            .stamp_pot_incident_grounded(N007, N013)
            .stamp_pot_incident(N006, N007, N008)
            .stamp_var_resistor_incident(N008, N009)
            .stamp_var_resistor_incident_grounded(N009)
            .stamp_non_linear_incident(N000, N001, N002)
            .stamp_non_linear_incident(N013, N014, N015)
            .finish();
    }

    fn stamp_non_linear(&self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>) {
        let v_g_1a = mna.get_voltage(N000);
        let v_p_1a = mna.get_voltage(N001);
        let v_k_1a = mna.get_voltage(N002);

        let v_g_1b = mna.get_voltage(N013);
        let v_p_1b = mna.get_voltage(N014);
        let v_k_1b = mna.get_voltage(N015);

        let SimdState {
            ig, ip,
            g_grid, g_plate, g_m,
        } = triode::calc_simd_2(
            self.v1a,
            self.v1b,
            [v_p_1a - v_k_1a, v_p_1b - v_k_1b],
            [v_g_1a - v_k_1a, v_g_1b - v_k_1b]
        );

        let i_g_1a = ig[0] - g_grid[0] * (v_g_1a - v_k_1a);
        let i_p_1a = ip[0] - g_plate[0] * (v_p_1a - v_k_1a) - g_m[0] * (v_g_1a - v_k_1a);
        let i_g_1b = ig[1] - g_grid[1] * (v_g_1b - v_k_1b);
        let i_p_1b = ip[1] - g_plate[1] * (v_p_1b - v_k_1b) - g_m[1] * (v_g_1b - v_k_1b);

        mna.stamp_current_source(N000, N002, i_g_1a);
        mna.stamp_current_source(N001, N002, i_p_1a);
        mna.stamp_current_source(N013, N015, i_g_1b);
        mna.stamp_current_source(N014, N015, i_p_1b);

        // let j_nl_inv = math::mat!(NUM_NL_2 => [
        //     1.0/g_grid[0],                  0.0,             0.0,                            0.0,
        //     -g_m[0]/(g_grid[0]*g_plate[0]), 1.0/g_plate[0],  0.0,                            0.0,
        //     0.0,                            0.0,             1.0/g_grid[1],                  0.0,
        //     0.0,                            0.0,             -g_m[1]/(g_grid[1]*g_plate[1]), 1.0/g_plate[1],
        // ]);

        mna.stamp_nl_conductance(g_grid[0], g_plate[0], g_m[0], 0);
        mna.stamp_nl_conductance(g_grid[1], g_plate[1], g_m[1], 1);
    }

    fn process(&mut self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>, v_in: f64) -> f64 {
        mna.set_input(0, v_in);
        mna.solve(self);
        mna.get_voltage(N014)
    }
}

#[cfg(test)]
mod s1_mna2 {
    #![allow(unused)]
    use super::*;
    use math::heap::heap_matrix::HeapVector;

    const NUM_SAMPLE: usize = 200;

    fn sine_wave() -> Box<[f64]> {
        (0..NUM_SAMPLE).map(|n| {
            let t = n as f64 / 48e3;
            (2.0 * core::f64::consts::PI * 440.0 * t).sin()
        }).collect()
    }

    #[test]
    fn circuit_test() {
        let mut stage1 = Stage1::new(48e3, 1.0);

        stage1.update_pot(Stage1Inner::set_vol, 0.75);
        stage1.update_pot(Stage1Inner::set_treble, 0.8);
        stage1.update_pot(Stage1Inner::set_bass, 0.25);
        stage1.update_pot(Stage1Inner::set_mid, 0.33);

        stage1.process(0.0);

        println!("{:#?}", stage1.mna);

        // let samples = sine_wave();
        // let mut out: HeapVector<NUM_SAMPLE> = HeapVector::zero();
        // for i in 0..NUM_SAMPLE {
        //     out[i] = stage1.process(samples[i]);
        // }
        // println!(" >> output: {:?}", out.data);
        // #[cfg(feature = "stats")]
        // stage1.mna.stats.print_stats("stage1 - state2", NUM_SAMPLE as f64);
    }
}
