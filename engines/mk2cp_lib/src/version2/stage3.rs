use math::matrix::Matrix;
use math::vector::VecF;
use mna::state2::MnaState2;
use mna::state2::Model;
use mna::state2::Circuit;
use components::triode::{self, TriodeModel, SimdState};

const N033: usize = 0;
const N034: usize = 1;
const N035: usize = 2;
const N036: usize = 3;
const N040: usize = 4;
const N041: usize = 5;
const N042: usize = 6;
const N043: usize = 7;

const N030: usize = 8;
const N031: usize = 9;
const N032: usize = 10;
const N037: usize = 11;
const N038: usize = 12;
const N039: usize = 13;

const NODES: usize = 14;
const VS: usize = 2;
const SWITCHES: usize = 2;
const NUM_X: usize = 13;
const LEN_X: usize = NUM_X * NUM_X;

const R_MASTER: f64 = 1e6;
const R_LEAD_MASTER: f64 = 250e3;

mna::build_resistor!(
    NODES, ResistorState, 11 {
        r24: 1.5e3 => (N032,),
        r25: 100e3 => (N043, N031),
        r26: 47e3  => (N033, N034),
        r27: 150e3 => (N034, N036),
        r28: 2.2e3 => (N036, N037),
        r29: 4.7e3 => (N036,),
        r30: 47e3  => (N037,),
        r31: 68e3  => (N040,),      // 68e3 / 15e3
        r32: 1e3   => (N039,),
        r33: 120e3 => (N043, N038),
        r34: 15e3  => (N041, N042), // 22e3 / 15e3
    }
);

mna::build_reactive!(
    NODES, ReactiveState,
    c: 13 {
        c26: 0.047e-6 => (N031, N033),
        c31: 22e-6 => (N039, N040),           // 22e-6 / 15e-6
        c32: 0.47e-6 => (N039,),
        c33: 500e-12 => (N043, N038),
        c34: 0.047e-6 => (N038, N041),

        v2a_cag: triode::CAG => (N031, N030),
        v2a_cak: triode::CAK => (N031, N032),
        v2a_cgk: triode::CGK => (N030, N032),
        v2b_cag: triode::CAG => (N038, N037),
        v2b_cak: triode::CAK => (N038, N039),
        v2b_cgk: triode::CGK => (N037, N039),
    }
);

mna::build_potentiometer!(
    NODES, PotentiometerState,
    p1: 2 {
        lead_master, update_lead_master: R_LEAD_MASTER, 0.5 => (N034, N035),
        master, update_master: R_MASTER, 0.5 => (N042,),
    }
);

mna::build_switch!(
    NODES, SwitchState, 2 {
        lead, toggle_lead: true  => (N035, ),
        deep, toggle_deep: false => (N040, ),
    }
);

mna::define_state!(Mna, Stage3, Stage3Inner, NODES, VS, SWITCHES, 2, 0, 2);

pub struct Stage3Inner {
    pub pots: PotentiometerState,
    pub switches: SwitchState,
    pub gx: Matrix<LEN_X, NUM_X>,
    pub z_state: VecF<NUM_X>,
    pub v2a: TriodeModel,
    pub v2b: TriodeModel,
}

impl Stage3Inner {
    pub fn set_lead_master(&mut self, mna: &mut Mna, scale: f64) {
        self.pots.update_lead_master(scale);
        const G_LEAD_MASTER: f64 = 1.0 / R_LEAD_MASTER;
        let delta = (1.0/self.pots.lead_master) - G_LEAD_MASTER;
        let update = math::mat!(1 => [1.0/delta]);
        mna.a.update_c1_inv(&update, 0);
    }

    pub fn set_master(&mut self, mna: &mut Mna, scale: f64) {
        self.pots.update_master(scale);
        const G_MASTER: f64 = 1.0/R_MASTER;
        let delta = (1.0/self.pots.master) - G_MASTER;
        let update = math::mat!(1 => [1.0/delta]);
        mna.a.update_c1_inv(&update, 1);
    }

    pub fn toggle_lead(&mut self, mna: &mut Mna, active: bool) {
        self.switches.toggle_lead(active);
        mna.update_switch_state_grounded(N035, 0, active);
    }

    pub fn toggle_deep(&mut self, mna: &mut Mna, active: bool) {
        self.switches.toggle_deep(active);
        mna.update_switch_state_grounded(N040, 1, active);
    }
}

impl Model<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, NUM_VAR, LEN_N_NL, LEN_NL, NUM_NL_2, LEN_VAR_NL> for Stage3Inner {
    fn new(sample_rate: f64, oversampling: f64) -> Self {
        Self {
            pots: PotentiometerState::INIT,
            switches: SwitchState::INIT,
            gx: ReactiveState::diagonal(sample_rate * oversampling),
            z_state: math::vecf!(),
            v2a: TriodeModel::Rsd1,
            v2b: TriodeModel::Rsd1,
        }
    }

    fn set_sample_rate(&mut self, sample_rate: f64, oversampling: f64) {
        self.gx = ReactiveState::diagonal(sample_rate * oversampling)
    }

    fn build_linear_state(&self, mna: &mut Mna) {
        const LEN_VS: usize = NODES * VS;
        const NL_INCIDENT: Matrix<LEN_N_NL, NUM_NL_2, NODES> = math::incidence!((NUM_NL_2, NODES) =>
            (N030, N032), (N031, N032),
            (N037, N039), (N038, N039),
        );
        const NL_T_INCIDENT: Matrix<LEN_N_NL, NODES, NUM_NL_2> = NL_INCIDENT.const_transpose();
        const INPUT_INCIDENT: Matrix<LEN_VS, VS, NODES> = math::incidence!((2, NODES) => (N030,), (N043,));
        const INPUT_T_INCIDENT: Matrix<LEN_VS, NODES, VS> = INPUT_INCIDENT.const_transpose();

        mna.b.const_add_mut(&INPUT_T_INCIDENT, 0, SWITCHES);
        mna.c.const_add_mut(&INPUT_INCIDENT, SWITCHES, 0);
        mna.set_input(1, crate::VC3);

        mna.a.a0.matrix.const_add_mut(&ResistorState::STATE, 0, 0);
        mna.a.a0.matrix.const_add_mut(&PotentiometerState::STATE, 0, 0);
        mna.a.a0.matrix.const_add_mut(&ReactiveState::state(&self.gx), 0, 0);

        mna.stamp_switch_ideal_grounded(N035, 0, self.switches.lead);
        mna.stamp_switch_ideal_grounded(N040, 1, self.switches.deep);

        mna.a.prepare_uv(
            &PotentiometerState::T_INCIDENT,
            &PotentiometerState::INCIDENT,
            &NL_T_INCIDENT,
            &NL_INCIDENT,
        );
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut Mna) {
        mna.stamp_z_state(&ReactiveState::NX_T, &self.z_state);
    }

    #[inline(always)]
    fn stamp_non_linear(&self, x: &VecF<NODES>, mna: &mut Mna) {
        let vg_2a = x[N030];
        let vp_2a = x[N031];
        let vk_2a = x[N032];

        let vg_2b = x[N037];
        let vp_2b = x[N038];
        let vk_2b = x[N039];

        let SimdState {
            ig,
            ip,
            g_grid,
            g_plate,
            g_m,
        } = triode::calc_simd_2(
            self.v2a, self.v2b,
            [vp_2a - vk_2a, vp_2b - vk_2b],
            [vg_2a - vk_2a, vg_2b - vk_2b],
        );

        let i_p2a_lin = ip[0] - g_plate[0] * (vp_2a - vk_2a) - g_m[0] * (vg_2a - vk_2a);
        let i_g2a_lin = ig[0] - g_grid[0] * (vg_2a - vk_2a);
        let i_p2b_lin = ip[1] - g_plate[1] * (vp_2b - vk_2b) - g_m[1] * (vg_2b - vk_2b);
        let i_g2b_lin = ig[1] - g_grid[1] * (vg_2b - vk_2b);

        mna.stamp_current_source(N031, N032, i_p2a_lin);
        mna.stamp_current_source(N030, N032, i_g2a_lin);
        mna.stamp_current_source(N038, N039, i_p2b_lin);
        mna.stamp_current_source(N037, N039, i_g2b_lin);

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
            &mut self.z_state
        );
        mna.x[N042]
    }
}
