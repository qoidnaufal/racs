use math::vector::VecF;
use math::matrix::Matrix;
use mna::{circuit::*, state::*, tonestack};
use components::triode::*;
use components::linear::*;

use crate::VE3;

const N003: usize = 0;
const N004: usize = 1;
const N005: usize = 2;
const N006: usize = 3;
const N007: usize = 4;
const N008: usize = 5;
const N009: usize = 6;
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

tonestack!(Stage1, V1aV1b, NODES, VS);

pub struct V1aV1b {
    // pub reactive: ReactiveState,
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

impl V1aV1b {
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

    pub fn update_volume1(&mut self, scale: f64, mna: &mut MnaState<NODES, ELEM, LEN>) {
        self.vol.update(R_VOL1, scale);
        let top = self.vol.g_top - (1.0 / R_VOL1);
        let bot = self.vol.g_bot - (1.0 / R_VOL1);
        let v = math::incidence!((2, ELEM) => (N007, N013), (N013,));
        let c = math::diagonal!((2, 2) => top, bot);
        mna.a.update_woodbury(&mna.a_linear.matrix, &v, &c);
    }

    pub fn update_treble(&mut self, scale: f64, mna: &mut MnaState<NODES, ELEM, LEN>) {
        self.treble.update(R_TREBLE, scale);
        let top = self.treble.g_top - (1.0 / R_VOL1);
        let bot = self.treble.g_bot - (1.0 / R_VOL1);
        let v = math::incidence!((2, ELEM) => (N006, N007), (N007, N008));
        let c = math::diagonal!((2, 2) => top, bot);
        mna.a.update_woodbury(&mna.a_linear.matrix, &v, &c);
    }

    pub fn update_bass(&mut self, scale: f64, mna: &mut MnaState<NODES, ELEM, LEN>) {
        self.bass.update(R_BASS, scale);
        let update = self.bass.g - (1.0 / R_BASS);
        let c = math::mat!((1, 1) => update);
        let v = math::incidence!((1, ELEM) => (N008, N009));
        mna.a.update_woodbury(&mna.a_linear.matrix, &v, &c);
    }

    pub fn update_mid(&mut self, scale: f64, mna: &mut MnaState<NODES, ELEM, LEN>) {
        self.mid.update(R_MIDDLE, scale);
        let update = self.mid.g - (1.0 / R_MIDDLE);
        let c = math::mat!((1, 1) => update);
        let v = math::incidence!((1, ELEM) => (N009,));
        mna.a.update_woodbury(&mna.a_linear.matrix, &v, &c);
    }

    pub fn toggle_bass_shift(&mut self, active: bool, mna: &mut MnaState<NODES, ELEM, LEN>) {
        self.bass_shift = active;
        let p = (active as u8 as f64) - 1.0;
        let u = math::t_incidence!((ELEM, 1) => (N003,));
        let v = math::mat!((1, ELEM) =>
            p, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0 - p, 0.0, 0.0, 0.0, 0.0,
        );
        mna.a.update_woodbury_v::<_, _, 1>(&mna.a_linear.matrix, &v, &u);
    }

    pub fn toggle_treble_shift(&mut self, active: bool, mna: &mut MnaState<NODES, ELEM, LEN>) {
        self.treble_shift = active;
        let p = (active as u8 as f64) - 1.0;
        let u = math::t_incidence!((ELEM, 1) => (N005, N006));
        let v = math::mat!((1, ELEM) =>
            0.0, 0.0, p, -p, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0 - p, 0.0, 0.0, 0.0,
        );
        mna.a.update_woodbury_v::<_, _, 1>(&mna.a_linear.matrix, &v, &u);
    }

    pub fn toggle_bright(&mut self, active: bool, mna: &mut MnaState<NODES, ELEM, LEN>) {
        self.bright = active;
        let p = (active as u8 as f64) - 1.0;
        let u = math::t_incidence!((ELEM, 1) => (N007, N011));
        let v = math::mat!((1, ELEM) =>
            0.0, 0.0, 0.0, 0.0, p, 0.0, 0.0, 0.0, -p, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0 - p, 0.0, 0.0,
        );
        mna.a.update_woodbury_v::<_, _, 1>(&mna.a_linear.matrix, &v, &u);
    }
}

// mna::build_input!(NODES, VS, InputState {
//     (N000,), (N010,)
// });

// mna::build_resistor!(
//     NODES, ResistorState, 14 {
//         r1: 1e6   => (N000,),
//         r2: 1.5e3 => (N002,),
//         r3: 15e3  => (N003,),
//         r4: 150e3 => (N010, N001),
//         r5: 100e3 => (N001, N004),
//         r6: 10e6  => (N005, N006),
//         r8: 100e3 => (N010, N014),
//         r9: 1.5e3 => (N015,),

//         vol_top: R_VOL1      => (N007, N013),
//         vol_bot: R_VOL1      => (N013,),
//         treble_top: R_TREBLE => (N006, N007),
//         treble_bot: R_TREBLE => (N007, N008),
//         bass: R_BASS         => (N008, N009),
//         mid: R_MIDDLE        => (N009,)
//     }
// );

// mna::build_reactive!(
//     NODES, ReactiveState,
//     c: 14 {
//         c2: 0.47e-6          => (N002,),
//         c3: 22e-6            => (N002, N003), // bass_shift -> 22e-6 / 15e6
//         c4: 0.047e-6         => (N004, N009),
//         c5: 0.1e-6           => (N004, N008),
//         c6: 250e-12          => (N001, N006),
//         c7: 750e-12          => (N001, N005),
//         c9: 22e-6            => (N015,),      // v1b cathode bypass 22e-6 / 15e-6
//         c_bright: 180e-12    => (N011, N013),
//         v1a_cag: triode::CAG => (N001, N000),
//         v1a_cak: triode::CAK => (N001, N002),
//         v1a_cgk: triode::CGK => (N000, N002),
//         v1b_cag: triode::CAG => (N014, N013),
//         v1b_cak: triode::CAK => (N014, N015),
//         v1b_cgk: triode::CGK => (N013, N015),
//     }
// );

impl Circuit<NODES, ELEM, LEN> for V1aV1b {
    const INIT: Self = Self {
        vol: Potentiometer::new(R_VOL1, 0.75),
        treble: Potentiometer::new(R_TREBLE, 0.8),
        bass: VariResistor::new(R_BASS, 0.25),
        mid: VariResistor::new(R_MIDDLE, 0.33),

        // reactive: ReactiveState::INIT,

        c2: Capacitor::new(0.47e-6),
        c3: Capacitor::new(22e-6), // bass_shift -> 22e-6 / 15e6
        c4: Capacitor::new(0.047e-6),
        c5: Capacitor::new(0.1e-6),
        c6: Capacitor::new(250e-12),
        c7: Capacitor::new(750e-12),
        c9: Capacitor::new(22e-6), // v1b cathode bypass 22e-6 / 15e-6
        c_bright: Capacitor::new(180e-12),

        v1a_cag: Capacitor::new(CAG),
        v1a_cak: Capacitor::new(CAK),
        v1a_cgk: Capacitor::new(CGK),
        v1b_cag: Capacitor::new(CAG),
        v1b_cak: Capacitor::new(CAK),
        v1b_cgk: Capacitor::new(CGK),

        bass_shift: false,
        treble_shift: true,
        bright: false,

        v1a: TriodeModel::Rsd1,
        v1b: TriodeModel::Rsd1,
    };

    const LINEAR: Matrix<LEN, ELEM> = mna::build_linear!(
        NODES, ELEM, 8 {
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

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        mna.stamp_voltage_source_a_gnd(N000, 0);
        mna.stamp_voltage_source_a_gnd(N010, 1);

        mna.stamp_switch_ideal_gnd(N003, SWITCHES, 0, self.bass_shift);
        mna.stamp_switch_ideal(N005, N006, SWITCHES, 1, self.treble_shift);
        mna.stamp_switch_ideal(N007, N011, SWITCHES, 2, self.bright);

        mna.stamp_potentiometer(N006, N007, N008, &self.treble);
        mna.stamp_vari_resistor(N008, N009, &self.bass);
        mna.stamp_vari_resistor_gnd(N009, &self.mid);
        mna.stamp_potentiometer_gnd(N007, N013, &self.vol);

        mna.stamp_capacitor_gnd(N002, &self.c2);
        mna.stamp_capacitor(N002, N003, &self.c3); // bass_shift -> 22e-6
        mna.stamp_capacitor(N004, N009, &self.c4);
        mna.stamp_capacitor(N004, N008, &self.c5);
        mna.stamp_capacitor(N001, N006, &self.c6);
        mna.stamp_capacitor(N001, N005, &self.c7);
        mna.stamp_capacitor(N011, N013, &self.c_bright);
        mna.stamp_capacitor_gnd(N015, &self.c9);

        mna.stamp_capacitor(N001, N000, &self.v1a_cag);
        mna.stamp_capacitor(N001, N002, &self.v1a_cak);
        mna.stamp_capacitor(N000, N002, &self.v1a_cgk);

        mna.stamp_capacitor(N014, N013, &self.v1b_cag);
        mna.stamp_capacitor(N014, N015, &self.v1b_cak);
        mna.stamp_capacitor(N013, N015, &self.v1b_cgk);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_voltage_source_b(1, VE3);

        // self.reactive.stamp_z_state(&mut mna.b_linear);

        mna.stamp_capacitor_z_state_gnd(N002, &self.c2);
        mna.stamp_capacitor_z_state(N002, N003, &self.c3);
        mna.stamp_capacitor_z_state(N004, N009, &self.c4);
        mna.stamp_capacitor_z_state(N004, N008, &self.c5);
        mna.stamp_capacitor_z_state(N001, N006, &self.c6);
        mna.stamp_capacitor_z_state(N001, N005, &self.c7);
        mna.stamp_capacitor_z_state(N011, N013, &self.c_bright);
        mna.stamp_capacitor_z_state_gnd(N015, &self.c9);

        mna.stamp_capacitor_z_state(N001, N000, &self.v1a_cag);
        mna.stamp_capacitor_z_state(N001, N002, &self.v1a_cak);
        mna.stamp_capacitor_z_state(N000, N002, &self.v1a_cgk);

        mna.stamp_capacitor_z_state(N014, N013, &self.v1b_cag);
        mna.stamp_capacitor_z_state(N014, N015, &self.v1b_cak);
        mna.stamp_capacitor_z_state(N013, N015, &self.v1b_cgk);
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let v_p_1a = x[N001];
        let v_g_1a = x[N000];
        let v_k_1a = x[N002];

        let v_p_1b = x[N014];
        let v_g_1b = x[N013];
        let v_k_1b = x[N015];

        let SimdState {
            ig,
            ip,
            g_grid,
            g_plate,
            g_m,
        } = calc_simd_2(
            self.v1a,
            self.v1b,
            [v_p_1a - v_k_1a, v_p_1b - v_k_1b],
            [v_g_1a - v_k_1a, v_g_1b - v_k_1b]
        );

        let i_p_1a = ip[0] - g_plate[0] * (v_p_1a - v_k_1a) - g_m[0] * (v_g_1a - v_k_1a);
        let i_g_1a = ig[0] - g_grid[0] * (v_g_1a - v_k_1a);
        let i_p_1b = ip[1] - g_plate[1] * (v_p_1b - v_k_1b) - g_m[1] * (v_g_1b - v_k_1b);
        let i_g_1b = ig[1] - g_grid[1] * (v_g_1b - v_k_1b);

        mna.stamp_current_source(N001, N002, i_p_1a);
        mna.stamp_current_source(N000, N002, i_g_1a);
        mna.stamp_current_source(N014, N015, i_p_1b);
        mna.stamp_current_source(N013, N015, i_g_1b);

        mna.stamp_conductance(N001, N002, g_plate[0]);
        mna.stamp_conductance(N000, N002, g_grid[0]);
        mna.stamp_transconductance(N001, N000, N002, g_m[0]);

        mna.stamp_conductance(N014, N015, g_plate[1]);
        mna.stamp_conductance(N013, N015, g_grid[1]);
        mna.stamp_transconductance(N014, N013, N015, g_m[1]);
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let v_p_1a = x[N001];
        let v_g_1a = x[N000];
        let v_k_1a = x[N002];

        let v_p_1b = x[N014];
        let v_g_1b = x[N013];
        let v_k_1b = x[N015];

        let state_1a = self.v1a.calc(v_p_1a - v_k_1a, v_g_1a - v_k_1a);
        let state_1b = self.v1b.calc(v_p_1b - v_k_1b, v_g_1b - v_k_1b);

        let i_p_1a = state_1a.ip - state_1a.g_plate * (v_p_1a - v_k_1a) - state_1a.g_m * (v_g_1a - v_k_1a);
        let i_g_1a = state_1a.ig - state_1a.g_grid * (v_g_1a - v_k_1a);
        let i_p_1b = state_1b.ip - state_1b.g_plate * (v_p_1b - v_k_1b) - state_1b.g_m * (v_g_1b - v_k_1b);
        let i_g_1b = state_1b.ig - state_1b.g_grid * (v_g_1b - v_k_1b);

        mna.stamp_current_source(N001, N002, i_p_1a);
        mna.stamp_current_source(N000, N002, i_g_1a);
        mna.stamp_current_source(N014, N015, i_p_1b);
        mna.stamp_current_source(N013, N015, i_g_1b);

        mna.stamp_conductance(N001, N002, state_1a.g_plate);
        mna.stamp_conductance(N000, N002, state_1a.g_grid);
        mna.stamp_transconductance(N001, N000, N002, state_1a.g_m);

        mna.stamp_conductance(N014, N015, state_1b.g_plate);
        mna.stamp_conductance(N013, N015, state_1b.g_grid);
        mna.stamp_transconductance(N014, N013, N015, state_1b.g_m);
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) -> f64 {
        mna.solve(self, v_in, N000);

        // self.reactive.update_z_state(&mna.x, mna.sample_rate);

        mna.update_capacitor_z_state_gnd(N002, &mut self.c2);
        mna.update_capacitor_z_state(N002, N003, &mut self.c3);
        mna.update_capacitor_z_state(N004, N009, &mut self.c4);
        mna.update_capacitor_z_state(N004, N008, &mut self.c5);
        mna.update_capacitor_z_state(N001, N006, &mut self.c6);
        mna.update_capacitor_z_state(N001, N005, &mut self.c7);
        mna.update_capacitor_z_state(N011, N013, &mut self.c_bright);
        mna.update_capacitor_z_state_gnd(N015, &mut self.c9);

        mna.update_capacitor_z_state(N001, N000, &mut self.v1a_cag);
        mna.update_capacitor_z_state(N001, N002, &mut self.v1a_cak);
        mna.update_capacitor_z_state(N000, N002, &mut self.v1a_cgk);

        mna.update_capacitor_z_state(N014, N013, &mut self.v1b_cag);
        mna.update_capacitor_z_state(N014, N015, &mut self.v1b_cak);
        mna.update_capacitor_z_state(N013, N015, &mut self.v1b_cgk);

        mna.x[N014]
    }
}

#[cfg(test)]
mod s1 {
    use super::*;

    fn sine_wave() -> [f64; 10] {
        let mut b = [0f64; 10];
        (0..10).for_each(|n| {
            let t = n as f64 / 48e3;
            b[n] = (2.0 * core::f64::consts::PI * 440.0 * t).sin();
        });
        b
    }

    #[test]
    fn abc() {
        let mut s = Stage1::new(48e3, 1.0);
        let mut out: VecF<10> = math::vecf!();
        let sine = sine_wave();
        for i in 0..10 {
            out[i] = s.process(sine[i]);
        }
        // let out = s.process(0.6);
        println!("{out:?}");
        #[cfg(feature = "stats")]
        s.mna.print_stats("stage 1", 10.0);
    }
}
