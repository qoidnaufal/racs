use crate::triode::*;
use crate::vector::VecF;
use crate::vecf;
use super::state::*;
use super::tonestack::*;

pub mod v1a {
    use super::*;
    
    const V_N019: usize = 0;
    const V_N033: usize = 1;
    const V_N004: usize = 2;
    const V_N003: usize = 3;
    const V_N010: usize = 4;

    const NS: usize = 5;
    const VS: usize = 2;
    const M: usize = NS + VS;
    const LEN: usize = M * M;

    crate::sub_circuit!(V1AStage, V1A, 5, 2);
    crate::create_vec!(VecF5 => [f64; 5]);

    pub struct V1A {
        pub r1: f64,
        pub r2: f64,
        pub r3: f64,
        pub r4: f64,
        pub r_bass_shift: f64,

        pub c1: f64,
        pub c2: f64,

        pub cap_z_state: VecF5,
        pub triode: TriodeModel,
    }

    const VE: f64 = 405.0;

    impl V1A {
        #[inline(always)]
        pub fn bass_shift(&mut self, active: bool) {
            if active {
                self.r_bass_shift = 1.0;
            } else {
                self.r_bass_shift = 1e12;
            }
        }
    }

    impl Block<NS, VS, M, LEN> for V1A {
        const INIT: Self = Self {
            r1: 1e6,
            r2: 1.5e3,
            r3: 15e3,
            r4: 150e3,
            r_bass_shift: 1e12,
            c1: 0.47e-6,
            c2: 15e-6,
            cap_z_state: vecf!(),
            triode: TriodeModel::Ehx,
        };

        #[inline(always)]
        fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
            mna.stamp_voltage_source_a(V_N019, GND, 0);
            mna.stamp_voltage_source_a(V_N003, GND, 1);

            mna.stamp_resistor_linear(V_N019, GND, self.r1);
            mna.stamp_resistor_linear(V_N033, GND, self.r2);
            mna.stamp_resistor_linear(V_N010, GND, self.r3);
            mna.stamp_resistor_linear(V_N004, V_N003, self.r4);
            mna.stamp_resistor_linear(V_N010, GND, self.r_bass_shift);

            mna.stamp_capacitor_a(V_N033, GND, self.c1);
            mna.stamp_capacitor_a(V_N033, V_N010, self.c2);

            mna.stamp_capacitor_a(V_N019, V_N033, Triode::CGK);
            mna.stamp_capacitor_a(V_N004, V_N019, Triode::CAG);
            mna.stamp_capacitor_a(V_N004, V_N033, Triode::CAK);
        }

        #[inline(always)]
        fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) {
            mna.stamp_voltage_source_b(0, v_in);
            mna.stamp_voltage_source_b(1, VE);

            mna.stamp_capacitor_b(V_N033, GND, self.cap_z_state[0]);
            mna.stamp_capacitor_b(V_N033, V_N010, self.cap_z_state[1]);

            mna.stamp_capacitor_b(V_N019, V_N033, self.cap_z_state[2]);
            mna.stamp_capacitor_b(V_N004, V_N019, self.cap_z_state[3]);
            mna.stamp_capacitor_b(V_N004, V_N033, self.cap_z_state[4]);
        }

        #[inline(always)]
        fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
            let v_p = x[V_N004];
            let v_g = x[V_N019];
            let v_k = x[V_N033];

            let ts = Triode::calculate(v_p - v_k, v_g - v_k, self.triode);

            let i_p_lin = ts.ip - ts.g_p * (v_p - v_k) - ts.g_g * (v_g - v_k);
            mna.stamp_current_source(V_N004, V_N033, i_p_lin);

            let i_g_lin = ts.ig - ts.g_ig * (v_g - v_k);
            mna.stamp_current_source(V_N019, V_N033, i_g_lin);

            if matches!(mode, StampMode::AB) {
                mna.stamp_conductance(V_N004, V_N033, ts.g_p);
                mna.stamp_conductance(V_N019, V_N033, ts.g_ig);

                mna.a[V_N004 * M + V_N019] += ts.g_g;
                mna.a[V_N004 * M + V_N033] -= ts.g_g;

                mna.a[V_N033 * M + V_N019] -= ts.g_g;
                mna.a[V_N033 * M + V_N033] += ts.g_g;
            }
        }

        #[inline(always)]
        fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) -> f64 {
            mna.solve(self, v_in);

            mna.update_capacitor_state(mna.x[V_N033], 0.0, self.c1, &mut self.cap_z_state[0]);
            mna.update_capacitor_state(mna.x[V_N033], mna.x[V_N010], self.c2, &mut self.cap_z_state[1]);

            mna.update_capacitor_state(mna.x[V_N019], mna.x[V_N033], Triode::CGK, &mut self.cap_z_state[2]);
            mna.update_capacitor_state(mna.x[V_N004], mna.x[V_N019], Triode::CAG, &mut self.cap_z_state[3]);
            mna.update_capacitor_state(mna.x[V_N004], mna.x[V_N033], Triode::CAK, &mut self.cap_z_state[4]);

            mna.x[V_N004]
        }
    }
}

pub mod pre_gain_eq {
    use super::*;

    const V_N004: usize = 0;
    const V_N005: usize = 1;
    const V_N008: usize = 2;
    const V_N015: usize = 3;
    const V_N016: usize = 4;
    const V_N028: usize = 5;
    const V_N007: usize = 6;
    const V_N011: usize = 7;
    const V_N020: usize = 8;

    const NS: usize = 9;
    const VS: usize = 1;
    const M: usize = NS + VS;
    const LEN: usize = M * M;

    crate::create_vec!(VecF5 => [f64; 5]);
    crate::sub_circuit!(PreGainEq, ToneControl, 9, 1);

    pub struct ToneControl {
        pub r5: f64,
        pub r6: f64,
        pub r_trebble_shift: f64,
        pub r_bright: f64,

        pub rtop_vol1: f64,
        pub rbot_vol1: f64,
        pub rtop_treble: f64,
        pub rbot_treble: f64,
        pub r_bass: f64,
        pub r_mid: f64,

        pub c3: f64,
        pub c4: f64,
        pub c5: f64,
        pub c6: f64,
        pub c8: f64,

        pub cap_z_state: VecF5,
    }

    const R_VOL1: f64 = 1e6;
    const R_BASS: f64 = 250e3;
    const R_MIDDLE: f64 = 10e3;
    const R_TREBBLE: f64 = 250e3;

    impl ToneControl {
        /// val between 0-1
        #[inline(always)]
        pub fn set_volume1(&mut self, volume: f64) {
            let val = volume * volume;
            self.rtop_vol1 = (R_VOL1 * (1.0 - val)).max(1e-12);
            self.rbot_vol1 = (R_VOL1 * val).max(1e-12);
        }

        /// val between 0-1
        #[inline(always)]
        pub fn set_treble(&mut self, trebble: f64) {
            let val = trebble * trebble;
            self.rtop_treble = (R_TREBBLE * (1.0 - val)).max(1e-12);
            self.rbot_treble = (R_TREBBLE * val).max(1e-12);
        }

        /// val between 0-1
        #[inline(always)]
        pub fn set_bass(&mut self, bass: f64) {
            let val = bass * bass;
            self.r_bass = (R_BASS * val).max(1e-12);
        }

        /// val between 0-1
        #[inline(always)]
        pub fn set_middle(&mut self, middle: f64) {
            let val = middle * middle;
            self.r_mid = (R_MIDDLE * val).max(1e-12);
        }

        #[inline(always)]
        pub fn trebble_shift(&mut self, active: bool) {
            if active {
                self.r_trebble_shift = 1.0
            } else {
                self.r_trebble_shift = 1e12
            }
        }

        #[inline(always)]
        pub fn bright_switch(&mut self, active: bool) {
            if active {
                self.r_trebble_shift = 1.0
            } else {
                self.r_trebble_shift = 1e12
            }
        }
    }

    impl Block<NS, VS, M, LEN> for ToneControl {
        const INIT: Self = Self {
            r5: 100e3,
            r6: 10e6,
            r_trebble_shift: 1.0,
            r_bright: 1e12,
            rtop_vol1: R_VOL1 * (1.0 - (0.75 * 0.75)),
            rbot_vol1: R_VOL1 * (0.75 * 0.75),
            rtop_treble: R_TREBBLE * (1.0 - (0.6 * 0.6)),
            rbot_treble: R_TREBBLE * (0.6 * 0.6),
            r_bass: R_BASS * (0.25 * 0.25),
            r_mid: R_MIDDLE * (0.45 * 0.45),
            c3: 0.047e-6,
            c4: 0.1e-6,
            c5: 250e-12,
            c6: 750e-12,
            c8: 180e-12,
            cap_z_state: vecf!(),
        };

        #[inline(always)]
        fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
            mna.stamp_voltage_source_a(V_N004, GND, 0);

            mna.stamp_resistor_linear(V_N004, V_N015, self.r5);
            mna.stamp_resistor_linear(V_N008, V_N005, self.r6);
            mna.stamp_resistor_linear(V_N008, V_N005, self.r_trebble_shift);
            mna.stamp_resistor_linear(V_N011, V_N020, self.r_bright);

            mna.stamp_resistor_linear(V_N020, V_N007, self.rtop_vol1);
            mna.stamp_resistor_linear(V_N020, GND,    self.rbot_vol1);
            mna.stamp_resistor_linear(V_N005, V_N007, self.rtop_treble);
            mna.stamp_resistor_linear(V_N007, V_N016, self.rbot_treble);
            mna.stamp_resistor_linear(V_N016, V_N028, self.r_bass);
            mna.stamp_resistor_linear(V_N028, GND,    self.r_mid);

            mna.stamp_capacitor_a(V_N004, V_N005, self.c5);
            mna.stamp_capacitor_a(V_N004, V_N008, self.c6);
            mna.stamp_capacitor_a(V_N015, V_N016, self.c4);
            mna.stamp_capacitor_a(V_N015, V_N028, self.c3);
            mna.stamp_capacitor_a(V_N011, V_N007, self.c8);
        }

        #[inline(always)]
        fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) {
            mna.stamp_voltage_source_b(0, v_in);

            mna.stamp_capacitor_b(V_N004, V_N005, self.cap_z_state[0]);
            mna.stamp_capacitor_b(V_N004, V_N008, self.cap_z_state[1]);
            mna.stamp_capacitor_b(V_N015, V_N016, self.cap_z_state[2]);
            mna.stamp_capacitor_b(V_N015, V_N028, self.cap_z_state[3]);
            mna.stamp_capacitor_b(V_N011, V_N007, self.cap_z_state[4]);
        }

        #[inline(always)]
        fn stamp_non_linear(&self, _x: &VecF<M>, _mna: &mut MnaState<NS, VS, M, LEN>, _mode: StampMode) {
        }

        #[inline(always)]
        fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) -> f64 {
            mna.solve(self, v_in);

            mna.update_capacitor_state(mna.x[V_N004], mna.x[V_N005], self.c5, &mut self.cap_z_state[0]);
            mna.update_capacitor_state(mna.x[V_N004], mna.x[V_N008], self.c6, &mut self.cap_z_state[1]);
            mna.update_capacitor_state(mna.x[V_N015], mna.x[V_N016], self.c4, &mut self.cap_z_state[2]);
            mna.update_capacitor_state(mna.x[V_N015], mna.x[V_N028], self.c3, &mut self.cap_z_state[3]);
            mna.update_capacitor_state(mna.x[V_N011], mna.x[V_N007], self.c8, &mut self.cap_z_state[4]);

            mna.x[V_N020]
        }
    }
}

pub mod v1b {
    use super::*;

    const V_N020: usize = 0;
    const V_N009: usize = 1;
    const V_N027: usize = 2;
    const V_N001: usize = 3;
    const V_N003: usize = 4;

    const NS: usize = 5;
    const VS: usize = 2;
    const M: usize = NS + VS;
    const LEN: usize = M * M;

    crate::create_vec!(VecF5 => [f64; 5]);
    crate::sub_circuit!(V1BStage, V1B, 5, 2);

    pub struct V1B {
        pub r7: f64,
        pub r8: f64,
        pub r9: f64,
        pub c7: f64,
        pub c13: f64,
        pub cap_z_state: VecF5,
        pub triode: TriodeModel,
    }

    const VE: f64 = 405.0;

    impl Block<NS, VS, M, LEN> for V1B {
        const INIT: Self = Self {
            r7: 1.5e3,
            r8: 100e3,
            r9: 100e3,
            c7: 0.047e-6,
            c13: 15e-6,
            cap_z_state: vecf!(),
            triode: TriodeModel::Ehx,
        };

        #[inline(always)]
        fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
            mna.stamp_voltage_source_a(V_N020, GND, 0);
            mna.stamp_voltage_source_a(V_N003, GND, 1);

            mna.stamp_resistor_linear(V_N027, GND, self.r7);
            mna.stamp_resistor_linear(V_N001, GND, self.r9);
            mna.stamp_resistor_linear(V_N003, V_N009, self.r8);

            mna.stamp_capacitor_a(V_N027, GND, self.c13);
            mna.stamp_capacitor_a(V_N009, V_N001, self.c7);

            mna.stamp_capacitor_a(V_N020, V_N027, Triode::CGK);
            mna.stamp_capacitor_a(V_N009, V_N020, Triode::CAG);
            mna.stamp_capacitor_a(V_N009, V_N027, Triode::CAK);
        }

        #[inline(always)]
        fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) {
            mna.stamp_voltage_source_b(0, v_in);
            mna.stamp_voltage_source_b(1, VE);

            mna.stamp_capacitor_b(V_N027, GND, self.cap_z_state[0]);
            mna.stamp_capacitor_b(V_N009, V_N001, self.cap_z_state[1]);

            mna.stamp_capacitor_b(V_N020, V_N027, self.cap_z_state[2]);
            mna.stamp_capacitor_b(V_N009, V_N020, self.cap_z_state[3]);
            mna.stamp_capacitor_b(V_N009, V_N027, self.cap_z_state[4]);
        }

        #[inline(always)]
        fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
            let v_p = x[V_N009];
            let v_g = x[V_N020];
            let v_k = x[V_N027];
            let ts = Triode::calculate(v_p - v_k, v_g - v_k, self.triode);

            let i_p_lin = ts.ip - ts.g_p * (v_p - v_k) - ts.g_g * (v_g - v_k);
            mna.stamp_current_source(V_N009, V_N027, i_p_lin);

            let i_g_lin = ts.ig - ts.g_ig * (v_g - v_k);
            mna.stamp_current_source(V_N020, V_N027, i_g_lin);

            if matches!(mode, StampMode::AB) {
                mna.stamp_conductance(V_N009, V_N027, ts.g_p);
                mna.stamp_conductance(V_N020, V_N027, ts.g_ig);

                mna.a[V_N009 * M + V_N020] += ts.g_g;
                mna.a[V_N009 * M + V_N027] -= ts.g_g;

                mna.a[V_N027 * M + V_N020] -= ts.g_g;
                mna.a[V_N027 * M + V_N027] += ts.g_g;
            }
        }

        #[inline(always)]
        fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) -> f64 {
            mna.solve(self, v_in);
            mna.update_capacitor_state(mna.x[V_N027], 0.0, self.c13, &mut self.cap_z_state[0]);
            mna.update_capacitor_state(mna.x[V_N009], mna.x[V_N001], self.c7, &mut self.cap_z_state[1]);
            mna.update_capacitor_state(mna.x[V_N020], mna.x[V_N027], Triode::CGK, &mut self.cap_z_state[2]);
            mna.update_capacitor_state(mna.x[V_N009], mna.x[V_N020], Triode::CAG, &mut self.cap_z_state[3]);
            mna.update_capacitor_state(mna.x[V_N009], mna.x[V_N027], Triode::CAK, &mut self.cap_z_state[4]);
            mna.x[V_N001]
        }
    }
}
