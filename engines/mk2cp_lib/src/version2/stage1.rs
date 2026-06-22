use math::matrix::Matrix;
use mna::state2::MnaState2;
use mna::state2::Model;
use mna::state2::Circuit;
use mna::state2::{ReactiveBuilder, VariablesBuilder, ConstantStateBuilder};
use components::triode::{self, TriodeModel, TriodeSimdOutput};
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

mna::define_state!(Stage1, Stage1Inner, NODES, VS, SWITCHES, NUM_X);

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
    pub fn set_vol(&mut self, scale: f64) {
        self.vol.update(R_VOL1, scale);
    }

    pub fn set_treble(&mut self, scale: f64) {
        self.treble.update(R_TREBLE, scale);
    }

    pub fn set_bass(&mut self, scale: f64) {
        self.bass.update(R_BASS, scale);
    }

    pub fn set_mid(&mut self, scale: f64) {
        self.mid.update(R_MIDDLE, scale);
    }

    pub fn toggle_bass_shift(&mut self, active: bool) {
        self.bass_shift = active;
    }

    pub fn toggle_treble_shift(&mut self, active: bool) {
        self.treble_shift = active;
    }

    pub fn toggle_bright(&mut self, active: bool) {
        self.bright = active;
    }
}

impl Model<NODES, EXTRA, SWITCHES, NUM_X> for Stage1Inner {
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

    fn build_constant_state(&self, mut builder: ConstantStateBuilder<'_, NODES, EXTRA, SWITCHES>) {
        const LEN: usize = NODES * NODES;
        const RESISTORS: Matrix<LEN, NODES> = mna::build_resistor!(
            NODES, {
                r1: 1e6    => (N000,),
                r2: 1.5e3  => (N002,),
                r3: 15e3   => (N003,),
                r4: 150e3  => (N010, N001),
                r5: 100e3  => (N001, N004),
                r6: 10e6   => (N005, N006),
                r8: 100e3  => (N010, N014),
                r9: 1.5e3  => (N015,),
            }
        );

        builder.set_resistor_state(RESISTORS.as_slice());
        builder.stamp_voltage_source_incident(N000, 0);
        builder.stamp_voltage_source_incident(N010, 1);
        builder.set_power_supply(1, crate::VE);
        builder.finish();
    }

    fn build_reactive_state(&self, mut builder: ReactiveBuilder<'_, NODES, NUM_X>) {
        builder.stamp_capacitor_grounded(N002, 0.047e-6);
        builder.stamp_capacitor(N002, N003, 22e-6);       // bass_shift -> 22e-6 / 15e-6
        builder.stamp_capacitor(N004, N009, 0.047e-6);
        builder.stamp_capacitor(N004, N008, 0.1e-6);
        builder.stamp_capacitor(N001, N006, 250e-12);
        builder.stamp_capacitor(N001, N005, 750e-12);
        builder.stamp_capacitor(N011, N013, 180e-12);
        builder.stamp_capacitor_grounded(N015, 22e-6);    // v1b cathode bypass -> 22e-6 / 15e-6
        builder.stamp_capacitor(N001, N000, triode::CAG);
        builder.stamp_capacitor(N001, N002, triode::CAK);
        builder.stamp_capacitor(N000, N002, triode::CGK);
        builder.stamp_capacitor(N014, N013, triode::CAG);
        builder.stamp_capacitor(N014, N015, triode::CAK);
        builder.stamp_capacitor(N013, N015, triode::CGK);
        builder.finish();
    }

    fn build_variables(&self, mut builder: VariablesBuilder<'_, NODES, EXTRA, SWITCHES>) {
        builder.stamp_switch_ideal_grounded(N003, self.bass_shift);
        builder.stamp_switch_ideal(N005, N006, self.treble_shift);
        builder.stamp_switch_ideal(N007, N011, self.bright);
        builder.stamp_potentiometer_grounded(N007, N013, self.vol.g_top, self.vol.g_bot);
        builder.stamp_potentiometer(N006, N007, N008, self.treble.g_top, self.treble.g_bot);
        builder.stamp_var_resistor(N008, N009, self.bass.g);
        builder.stamp_var_resistor_grounded(N009, self.mid.g);
        builder.finish();
    }

    fn stamp_non_linear(&self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_X>) {
        let v_g_1a = mna.get_voltage(N000);
        let v_p_1a = mna.get_voltage(N001);
        let v_k_1a = mna.get_voltage(N002);

        let v_g_1b = mna.get_voltage(N013);
        let v_p_1b = mna.get_voltage(N014);
        let v_k_1b = mna.get_voltage(N015);

        let TriodeSimdOutput {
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

        mna.stamp_nl_conductance(N000, N001, N002, g_grid[0], g_plate[0], g_m[0]);
        mna.stamp_nl_conductance(N013, N014, N015, g_grid[1], g_plate[1], g_m[1]);
    }

    fn process(&self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_X>, v_in: f64) -> f64 {
        mna.set_input(0, v_in);
        mna.solve(self, N000);
        mna.get_voltage(N014)
    }
}
