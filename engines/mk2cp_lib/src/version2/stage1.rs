use math::matrix::Matrix;
use math::vector::VecF;
use mna::state2::MnaState2;
use mna::state2::Model;
use components::triode::{self, TriodeModel, SimdState};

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
const EXTRA: usize = VS + SWITCHES;

const NUM_NL: usize = 2;
const NUM_POT: usize = 2;
const NUM_RVAR: usize = 2;
const VARS: usize = NUM_NL * 2 + NUM_POT * 2 + NUM_RVAR;

const LEN_A: usize = NODES * NODES;
const LEN_BC: usize = NODES * EXTRA;
const LEN_D: usize = EXTRA * EXTRA;
const LEN_N_VAR: usize = NODES * VARS;
const LEN_VAR: usize = VARS * VARS;

const NUM_NL_2: usize = NUM_NL * 2;
const NL_OFFSET: usize = NUM_POT * 2 + NUM_RVAR;

const NUM_X: usize = 14;
const LEN_X: usize = NUM_X * NUM_X;

const R_VOL1: f64 = 1e6;
const R_BASS: f64 = 250e3;
const R_MIDDLE: f64 = 10e3;
const R_TREBLE: f64 = 250e3;

// mna::define_state!(Mna, NODES, VS, SWITCHES, NUM_NL, NUM_POT, NUM_RVAR);

type Mna = MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VARS>;

mna::build_resistor!(
    NODES, ResistorState, 8 {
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

mna::build_reactive!(
    NODES, ReactiveState,
    c: 14 {
        c2: 0.47e-6          => (N002,),
        c3: 22e-6            => (N002, N003), // bass_shift -> 22e-6 / 15e6
        c4: 0.047e-6         => (N004, N009),
        c5: 0.1e-6           => (N004, N008),
        c6: 250e-12          => (N001, N006),
        c7: 750e-12          => (N001, N005),
        c9: 22e-6            => (N015,),      // v1b cathode bypass 22e-6 / 15e-6
        c_bright: 180e-12    => (N011, N013),
        v1a_cag: triode::CAG => (N001, N000),
        v1a_cak: triode::CAK => (N001, N002),
        v1a_cgk: triode::CGK => (N000, N002),
        v1b_cag: triode::CAG => (N014, N013),
        v1b_cak: triode::CAK => (N014, N015),
        v1b_cgk: triode::CGK => (N013, N015),
    }
);

mna::build_potentiometer!(
    NODES, PotentiometerState,
    p2: 2 {
        vol, update_vol: R_VOL1, 0.7         => (N007, N013,),
        treble, update_treble: R_TREBLE, 0.8 => (N006, N007, N008),
    }
    p1: 2 {
        bass, update_bass: R_BASS, 0.25      => (N008, N009),
        mid, update_mid: R_MIDDLE, 0.33      => (N009,)
    }
);

mna::build_switch!(
    NODES, SwitchState, 3 {
        treble_shift, toggle_treble_shift: true => (N005, N006),
        bass_shift, toggle_bass_shift: false    => (N003,),
        bright, toggle_bright: false            => (N007, N011)
    }
);

pub struct Stage1 {
    pub pots: PotentiometerState,
    pub switches: SwitchState,
    pub v1a: TriodeModel,
    pub v1b: TriodeModel,
    pub gx: Matrix<LEN_X, NUM_X>,
    pub z_state: VecF<NUM_X>,
}

impl Stage1 {
    pub fn set_vol(&mut self, mna: &mut Mna, scale: f64) {
        self.pots.update_vol(scale);
        const G_VOL: f64 = 1.0 / R_VOL1;
        let delta_g_top = (1.0 / self.pots.vol.0) - G_VOL;
        let delta_g_bot = (1.0 / self.pots.vol.1) - G_VOL;
        let update = math::mat!(2 => [
            1.0 / delta_g_top, 0.0,
            0.0, 1.0 / delta_g_bot,
        ]);
        mna.a.update_c_inv(&update, 0);
    }

    pub fn set_treble(&mut self, mna: &mut Mna, scale: f64) {
        self.pots.update_treble(scale);
        const G_TREBLE: f64 = 1.0 / R_TREBLE;
        let delta_g_top = (1.0 / self.pots.treble.0) - G_TREBLE;
        let delta_g_bot = (1.0 / self.pots.treble.1) - G_TREBLE;
        let update = math::mat!(2 => [
            1.0 / delta_g_top, 0.0,
            0.0, 1.0 / delta_g_bot,
        ]);
        mna.a.update_c_inv(&update, 2);
    }

    pub fn set_bass(&mut self, mna: &mut Mna, scale: f64) {
        self.pots.update_bass(scale);
        const G_BASS: f64 = 1.0 / R_BASS;
        let delta = (1.0 / self.pots.bass) - G_BASS;
        let update = math::mat!(1 => [1.0 / delta]);
        mna.a.update_c_inv(&update, 4);
    }

    pub fn set_mid(&mut self, mna: &mut Mna, scale: f64) {
        self.pots.update_mid(scale);
        const G_MID: f64 = 1.0 / R_MIDDLE;
        let delta = (1.0 / self.pots.mid) - G_MID;
        let update = math::mat!(1 => [1.0 / delta]);
        mna.a.update_c_inv(&update, 5);
    }
}

impl Model<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VARS> for Stage1 {
    fn new(sample_rate: f64, oversampling: f64) -> Self {
        Self {
            pots: PotentiometerState::INIT,
            switches: SwitchState::INIT,
            v1a: TriodeModel::Rsd1,
            v1b: TriodeModel::Rsd1,
            gx: ReactiveState::diagonal(sample_rate * oversampling),
            z_state: math::vecf!(),
        }
    }

    fn build_linear_state(&self, mna: &mut Mna) {
        const LEN_VS: usize = NODES * VS;
        const LEN_N_NL: usize = NUM_NL_2 * NODES;
        const NL_INCIDENT: Matrix<LEN_N_NL, NUM_NL_2, NODES> = math::incidence!((NUM_NL_2, NODES) =>
            (N000, N002), (N001, N002),
            (N013, N015), (N014, N015),
        );
        const V: Matrix<LEN_N_VAR, VARS, NODES> = {
            let mut v = Matrix::ZERO;
            v.const_add_mut(&PotentiometerState::INCIDENT, 0, 0);
            v.const_add_mut(&NL_INCIDENT, NL_OFFSET, 0);
            v
        };
        const U: Matrix<LEN_N_VAR, NODES, VARS> = V.const_transpose();
        const INPUT_INCIDENT: Matrix<LEN_VS, VS, NODES> = math::incidence!((2, NODES) => (N000,), (N010,));
        const INPUT_T_INCIDENT: Matrix<LEN_VS, NODES, VS> = INPUT_INCIDENT.const_transpose();

        mna.b.const_add_mut(&INPUT_T_INCIDENT, 0, SWITCHES);
        mna.c.const_add_mut(&INPUT_INCIDENT, SWITCHES, 0);
        mna.set_input(1, crate::VE3);

        mna.a.a0.matrix.const_add_mut(&ResistorState::STATE, 0, 0);
        mna.a.a0.matrix.const_add_mut(&PotentiometerState::STATE, 0, 0);
        mna.a.a0.matrix.const_add_mut(&ReactiveState::state(&self.gx), 0, 0);

        mna.stamp_switch_ideal_grounded(N003, 0, self.switches.bass_shift);
        mna.stamp_switch_ideal(N005, N006, 1, self.switches.treble_shift);
        mna.stamp_switch_ideal(N007, N011, 2, self.switches.bright);

        mna.a.prepare_uv(&U, &V);
    }

    fn stamp_dynamic(&self, mna: &mut Mna) {
        mna.stamp_z_state(&ReactiveState::NX_T, &self.z_state);
    }

    fn stamp_non_linear(&self, x: &VecF<NODES>, mna: &mut Mna) {
        let v_g_1a = x[N000];
        let v_p_1a = x[N001];
        let v_k_1a = x[N002];

        let v_g_1b = x[N013];
        let v_p_1b = x[N014];
        let v_k_1b = x[N015];

        let SimdState {
            ig, ip,
            g_grid, g_plate, g_m,
        } = triode::calc_simd_2(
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

        let j_nl_inv = math::mat!(NUM_NL_2 => [
            1.0/g_grid[0],                  0.0,             0.0,                            0.0,
            -g_m[0]/(g_grid[0]*g_plate[0]), 1.0/g_plate[0],  0.0,                            0.0,
            0.0,                            0.0,             1.0/g_grid[1],                  0.0,
            0.0,                            0.0,             -g_m[1]/(g_grid[1]*g_plate[1]), 1.0/g_plate[1],
        ]);
        mna.a.update_c_inv(&j_nl_inv, NL_OFFSET);
    }

    fn process(&mut self, mna: &mut Mna, v_in: f64) {
        const LEN_EXTRA_VARS: usize = EXTRA * VARS;
        mna.set_input(0, v_in);
        mna.solve::<_, LEN_EXTRA_VARS>(self);
        mna.update_z_state(
            &ReactiveState::Z,
            &ReactiveState::NX,
            &self.gx,
            &mut self.z_state
        );
    }
}

#[cfg(test)]
mod s1_mna2_test {
    use super::*;

    const NUM_SAMPLE: usize = 200;

    #[allow(unused)]
    fn sine_wave() -> [f64; NUM_SAMPLE] {
        let mut b = [0f64; NUM_SAMPLE];
        (0..NUM_SAMPLE).for_each(|n| {
            let t = n as f64 / 48e3;
            b[n] = (2.0 * core::f64::consts::PI * 440.0 * t).sin();
        });
        b
    }

    #[test]
    fn circuit_test() {
        let mut stage1 = Stage1::new(48e3, 1.0);
        let mut mna = Mna::INIT;

        stage1.build_linear_state(&mut mna);

        stage1.set_vol(&mut mna, 0.7);
        stage1.set_treble(&mut mna, 0.8);
        stage1.set_bass(&mut mna, 0.25);
        stage1.set_mid(&mut mna, 0.33);

        // for _ in 0..100 {
        //     stage1.process(&mut mna, 0.0);
        // }
        // mna.total_iter = 0;
        // mna.converged = 0;
        // mna.diverged = 0;
        // mna.failed = 0;
        let samples = sine_wave();
        let mut out: VecF<NUM_SAMPLE> = math::vecf!();
        for i in 0..NUM_SAMPLE {
            stage1.process(&mut mna, samples[i]);
            out[i] = mna.x[N014];
        }
        println!(" >> output: {out:?}");
        println!("total_iter: {}", mna.total_iter);
        println!(" converged: {}", mna.converged);
        println!("  diverged: {}", mna.diverged);
        println!("    failed: {}", mna.failed);

        // assert!(mna.converged > 0);
    }
}
