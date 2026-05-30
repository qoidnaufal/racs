use math::matrix::Matrix;
use math::vector::VecF;
use mna::state2::MnaState2;
use mna::state2::Model;
use mna::state2::Circuit;
use components::triode::{self, TriodeModel, SimdState};

const N014: usize = 0;
const N016: usize = 1;
const N017: usize = 2;
const N022: usize = 3;
const N026: usize = 4;
const N027: usize = 5;
const N028: usize = 6;
const N029: usize = 7;
const N030: usize = 8;
const N018: usize = 9;

const N019: usize = 10;
const N020: usize = 11;
const N021: usize = 12;
const N023: usize = 13;
const N024: usize = 14;
const N025: usize = 15;

const NODES: usize = 16;
const VS: usize = 2;
const SWITCHES: usize = 3;
const NUM_X: usize = 18;
const LEN_X: usize = NUM_X * NUM_X;

const R_LEAD_DRIVE: f64 = 1e6;

mna::build_resistor!(
    NODES, ResistorState, 14 {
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
        r20: 15e3  => (N026,),      // 15e3 / 6.8e3 / (22e3) mark iv
        r21: 3.3e3 => (N025,),
        r22: 220e3 => (N028, N029),
        r23: 100e3 => (N029,),
    }
);

mna::build_reactive!(
    NODES, ReactiveState,
    c: 18 {
        c10: 0.047e-6 => (N014, N016),
        c11: 20e-12   => (N016, N030),
        c12: 47e-12   => (N030,),

        c14: 120e-12  => (N021, N019),
        c15: 2.2e-6   => (N021,),
        c17: 0.022e-6 => (N020, N022),
        c18: 1000e-12 => (N023,),
        c19: 1000e-12 => (N027, N024),  // 1000pF / (500pF) mark iv
        c20: 0.22e-6  => (N025, N026),  // c_bright
        c21: 0.047e-6 => (N024, N028),
        c22: 250e-12  => (N028, N029),
        c23: 500e-12  => (N029,),

        v3b_cag: triode::CAG => (N020, N019),
        v3b_cak: triode::CAK => (N020, N021),
        v3b_cgk: triode::CGK => (N019, N021),
        v4a_cag: triode::CAG => (N024, N023),
        v4a_cak: triode::CAK => (N024, N025),
        v4a_cgk: triode::CGK => (N023, N025),
    }
);

mna::build_potentiometer!(
    NODES, PotentiometerState,
    p2: 1 {
        lead_drive, update_lead_drive: R_LEAD_DRIVE, 0.7 => (N018, N019, )
    }
);

mna::build_switch!(
    NODES, SwitchState, 3 {
        lead_a, toggle_lead_a          : true => (N016, N017),
        lead_b, toggle_lead_b          : true => (N029, N030),
        lead_bright, toggle_lead_bright: true => (N026,)
    }
);

mna::define_state!(Mna, Stage2, Stage2Inner, NODES, VS, SWITCHES, 2, 1, 0);

pub struct Stage2Inner {
    pub pots: PotentiometerState,
    pub switches: SwitchState,
    pub gx: Matrix<LEN_X, NUM_X>,
    pub z_state: VecF<NUM_X>,
    pub v3b: TriodeModel,
    pub v4a: TriodeModel,
}

impl Stage2Inner {
    pub fn set_lead_drive(&mut self, mna: &mut Mna, scale: f64) {
        self.pots.update_lead_drive(scale);
        const G_GAIN: f64 = 1.0 / R_LEAD_DRIVE;
        let delta_g_top = (1.0 / self.pots.lead_drive.0) - G_GAIN;
        let delta_g_bot = (1.0 / self.pots.lead_drive.1) - G_GAIN;
        let update = math::mat!(2 => [
            1.0/delta_g_top, 0.0,
            0.0, 1.0/delta_g_bot,
        ]);
        mna.a.update_c1_inv(&update, 0);
    }

    pub fn toggle_lead(&mut self, mna: &mut Mna, active: bool) {
        self.switches.toggle_lead_a(active);
        self.switches.toggle_lead_b(active);
        mna.update_switch_state(N016, N017, 0, active);
        mna.update_switch_state(N029, N030, 1, active);
    }

    pub fn toggle_lead_bright(&mut self, mna: &mut Mna, active: bool) {
        self.switches.toggle_lead_bright(active);
        mna.update_switch_state_grounded(N026, 2, active);
    }
}

impl Model<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, NUM_VAR, LEN_N_NL, LEN_NL, NUM_NL_2, LEN_VAR_NL> for Stage2Inner {
    fn new(sample_rate: f64, oversampling: f64) -> Self {
        Self {
            pots: PotentiometerState::INIT,
            switches: SwitchState::INIT,
            v3b: TriodeModel::Rsd1,
            v4a: TriodeModel::Rsd1,
            gx: ReactiveState::diagonal(sample_rate * oversampling),
            z_state: math::vecf!(),
        }
    }

    fn set_sample_rate(&mut self, sample_rate: f64, oversampling: f64) {
        self.gx = ReactiveState::diagonal(sample_rate * oversampling);
    }

    fn build_linear_state(&self, mna: &mut Mna) {
        const LEN_VS: usize = NODES * VS;
        const NL_INCIDENT: Matrix<LEN_N_NL, NUM_NL_2, NODES> = math::incidence!((NUM_NL_2, NODES) =>
            (N019, N021), (N020, N021),
            (N023, N025), (N024, N025),
        );
        const NL_T_INCIDENT: Matrix<LEN_N_NL, NODES, NUM_NL_2> = NL_INCIDENT.const_transpose();
        const INPUT_INCIDENT: Matrix<LEN_VS, VS, NODES> = math::incidence!((2, NODES) => (N014,), (N027,));
        const INPUT_T_INCIDENT: Matrix<LEN_VS, NODES, VS> = INPUT_INCIDENT.const_transpose();

        mna.b.const_add_mut(&INPUT_T_INCIDENT, 0, SWITCHES);
        mna.c.const_add_mut(&INPUT_INCIDENT, SWITCHES, 0);
        mna.set_input(1, crate::VC3);

        mna.a.a0.matrix.const_add_mut(&ResistorState::STATE, 0, 0);
        mna.a.a0.matrix.const_add_mut(&PotentiometerState::STATE, 0, 0);
        mna.a.a0.matrix.const_add_mut(&ReactiveState::state(&self.gx), 0, 0);

        mna.stamp_switch_ideal(N016, N017, 0, self.switches.lead_a);
        mna.stamp_switch_ideal(N029, N030, 1, self.switches.lead_b);
        mna.stamp_switch_ideal_grounded(N026, 2, self.switches.lead_bright);

        mna.a.prepare_uv(
            &PotentiometerState::T_INCIDENT,
            &PotentiometerState::INCIDENT,
            &NL_T_INCIDENT,
            &NL_INCIDENT
        );
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut Mna) {
        mna.stamp_z_state(&ReactiveState::NX_T, &self.z_state);
    }

    #[inline(always)]
    fn stamp_non_linear(&self, x: &VecF<NODES>, mna: &mut Mna) {
        let v_p_3b = x[N020];
        let v_g_3b = x[N019];
        let v_k_3b = x[N021];

        let v_p_4a = x[N024];
        let v_g_4a = x[N023];
        let v_k_4a = x[N025];

        let SimdState {
            ig,
            ip,
            g_grid,
            g_plate,
            g_m,
        } = triode::calc_simd_2(
            self.v3b,
            self.v4a,
            [v_p_3b - v_k_3b, v_p_4a - v_k_4a],
            [v_g_3b - v_k_3b, v_g_4a - v_k_4a],
        );

        let i_p3b_lin = ip[0] - g_plate[0] * (v_p_3b - v_k_3b) - g_m[0] * (v_g_3b - v_k_3b);
        let i_g3b_lin = ig[0] - g_grid[0] * (v_g_3b - v_k_3b);
        let i_p4a_lin = ip[1] - g_plate[1] * (v_p_4a - v_k_4a) - g_m[1] * (v_g_4a - v_k_4a);
        let i_g4a_lin = ig[1] - g_grid[1] * (v_g_4a - v_k_4a);

        mna.stamp_current_source(N020, N021, i_p3b_lin);
        mna.stamp_current_source(N019, N021, i_g3b_lin);
        mna.stamp_current_source(N024, N025, i_p4a_lin);
        mna.stamp_current_source(N023, N025, i_g4a_lin);

        let j_nl_inv = math::mat!(NUM_NL_2 => [
            1.0/g_grid[0],                  0.0,             0.0,                            0.0,
            -g_m[0]/(g_grid[0]*g_plate[0]), 1.0/g_plate[0],  0.0,                            0.0,
            0.0,                            0.0,             1.0/g_grid[1],                  0.0,
            0.0,                            0.0,             -g_m[1]/(g_grid[1]*g_plate[1]), 1.0/g_plate[1],
        ]);
        mna.a.update_c2_inv(&j_nl_inv, 0);
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut Mna, v_in: f64) -> f64 {
        const LEN_EXTRA_VAR: usize = EXTRA * NUM_VAR;
        const LEN_EXTRA_NL: usize = EXTRA * NUM_NL_2;
        mna.set_input(0, v_in);
        mna.solve::<_, LEN_EXTRA_VAR, LEN_EXTRA_NL>(self);
        mna.update_z_state(
            &ReactiveState::Z,
            &ReactiveState::NX,
            &self.gx,
            &mut self.z_state,
        );
        mna.x[N030]
    }
}

#[cfg(test)]
mod s2_mna2 {
    use super::*;
    use crate::version2::stage1::{Stage1, Stage1Inner};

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
        let mut stage2 = Stage2::new(48e3, 1.0);

        stage1.update_pot(Stage1Inner::set_vol, 0.75);
        stage1.update_pot(Stage1Inner::set_treble, 0.8);
        stage1.update_pot(Stage1Inner::set_bass, 0.25);
        stage1.update_pot(Stage1Inner::set_mid, 0.33);
        stage2.update_pot(Stage2Inner::set_lead_drive, 0.7);

        let samples = sine_wave();
        let mut out: VecF<NUM_SAMPLE> = math::vecf!();
        for i in 0..NUM_SAMPLE {
            let out1 = stage1.process(samples[i]);
            out[i] = stage2.process(out1);
        }
        println!(" >> output: {out:?}");
        #[cfg(feature = "stats")]
        stage2.mna.stats.print_stats("stage2 - state2", NUM_SAMPLE as f64);
    }
}
