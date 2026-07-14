use math::matrix::Matrix;
use mna::circuit::*;
use mna::state::NonLinearState;
use mna::components::triode::*;
use mna::components::linear::*;

const N010: usize = 0;
const N016: usize = 1;
const N017: usize = 2;
const N018: usize = 3;
const N022: usize = 4;
const N026: usize = 5;
const N027: usize = 6;
const N028: usize = 7;
const N029: usize = 8;

const N013: usize = 9;
const N014: usize = 10;
const N015: usize = 11;

const N019: usize = 12;
const N020: usize = 13;
const N021: usize = 14;
const N023: usize = 15;
const N024: usize = 16;
const N025: usize = 17;

const N030: usize = 18;
const N031: usize = 19;
const N032: usize = 20;

const SWITCHES: usize = 3;
const NODES: usize = 21 + SWITCHES;
const VS: usize = 3;
const ELEM: usize = NODES + VS;
const LEN: usize = ELEM * ELEM;

pub struct Stage2 {
    capacitors: Capacitors,
    pub lead_drive: Potentiometer,
    pub lead: bool,
    pub bright_lead: bool,

    pub v1b: TriodeModel,
    pub v3b: TriodeModel,
    pub v4a: TriodeModel,
    pub v2a: TriodeModel,
    triode_params: DZMultiParams<4>,
}

impl Stage2 {
    pub fn set_lead_drive(&mut self, val: f64) {
        self.lead_drive.update(R_GAIN, val);
    }

    pub fn lead_bright(&mut self, active: bool) {
        self.bright_lead = active;
    }

    pub fn lead_channel(&mut self, active: bool) {
        self.lead = active;
    }

    pub fn set_v1b(&mut self, model: TriodeModel) {
        self.v1b = model;
        self.triode_params.update(model, 0);
    }

    pub fn set_v3b(&mut self, model: TriodeModel) {
        self.v3b = model;
        self.triode_params.update(model, 1);
    }

    pub fn set_v4a(&mut self, model: TriodeModel) {
        self.v4a = model;
        self.triode_params.update(model, 2);
    }

    pub fn set_v2a(&mut self, model: TriodeModel) {
        self.v2a = model;
        self.triode_params.update(model, 3);
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    pub fn stamp_nl_neon(&self, state: &mut <Self as Mna>::State) {
        let TriodeSimdOutput {
            ig_eq,
            ip_eq,
            g_grid,
            g_gp: _,
            g_m,
            g_plate,
            det_inv: _,
        } = TriodeSimdOutput::dempwolf_zolzer_x4(
            &self.triode_params,
            [state.next_x[N013], state.next_x[N019], state.next_x[N023], state.next_x[N030]],
            [state.next_x[N014], state.next_x[N020], state.next_x[N024], state.next_x[N031]],
            [state.next_x[N015], state.next_x[N021], state.next_x[N025], state.next_x[N032]],
        );
        let nodes = [
            N013, N014, N015,
            N019, N020, N021,
            N023, N024, N025,
            N030, N031, N032,
        ];
        for i in 0..4 {
            let offset = i * 3;
            let ng = nodes[offset];
            let np = nodes[offset + 1];
            let nk = nodes[offset + 2];
            state.stamp_current_source(ng, nk, ig_eq[i]);
            state.stamp_current_source(np, nk, ip_eq[i]);
            state.stamp_triode_conductance(ng, np, nk, g_grid[i], g_plate[i], g_m[i]);
        }
    }

    #[inline(always)]
    pub fn stamp_nl(&self, state: &mut <Self as Mna>::State) {
        let nodes = [
            N013, N014, N015,
            N019, N020, N021,
            N023, N024, N025,
            N030, N031, N032,
        ];
        let devices = [&self.v1b, &self.v3b, &self.v4a, &self.v2a];
        for i in 0..4 {
            let offset = i * 3;
            let ng = nodes[offset];
            let np = nodes[offset + 1];
            let nk = nodes[offset + 2];

            let output = devices[i].dempwolf_zolzer(
                state.next_x[ng] - state.next_x[nk],
                state.next_x[np] - state.next_x[nk],
            );

            state.stamp_current_source(ng, nk, output.ig_eq);
            state.stamp_current_source(np, nk, output.ip_eq);
            state.stamp_triode_conductance(ng, np, nk, output.g_grid, output.g_plate, output.g_m);
        }
    }
}

const R_GAIN: f64 = 1e6;

mna::build_capacitors!(
    Capacitors, NonLinearState, NODES, ELEM, LEN, {
        c9: 15e-6     => (N015,),
        c10: 0.047e-6 => (N014, N016),
        c11: 20e-12   => (N016, N030),
        c12: 47e-12   => (N030,),

        c14: 120e-12  => (N021, N019),
        c15: 2.2e-6   => (N021,),
        c17: 0.022e-6 => (N020, N022),
        c18: 1000e-12 => (N023,),
        c19: 1000e-12 => (N027, N024),
        c20: 0.22e-6  => (N025, N026), // bright cap
        c21: 0.047e-6 => (N024, N028),
        c22: 250e-12  => (N028, N029),
        c23: 500e-12  => (N029,),

        v1b_cag: CAG  => (N014, N013),
        v1b_cak: CAK  => (N014, N015),
        v1b_cgk: CGK  => (N013, N015),

        v3b_cag: CAG  => (N020, N019),
        v3b_cak: CAK  => (N020, N021),
        v3b_cgk: CGK  => (N019, N021),

        v4a_cag: CAG  => (N024, N023),
        v4a_cak: CAK  => (N024, N025),
        v4a_cgk: CGK  => (N023, N025),

        v2a_cag: CAG  => (N031, N030),
        v2a_cak: CAK  => (N031, N032),
        v2a_cgk: CGK  => (N030, N032),
    }
);

impl Mna for Stage2 {
    type State = NonLinearState<NODES, ELEM, LEN>;

    fn new(sample_rate: f64) -> Self {
        Self {
            capacitors: Capacitors::new(sample_rate),
            lead_drive: Potentiometer::new(R_GAIN, 0.56),
            lead: true,
            bright_lead: true,
            v1b: TriodeModel::Rsd1,
            v3b: TriodeModel::Rsd1,
            v4a: TriodeModel::Rsd1,
            v2a: TriodeModel::Rsd1,
            triode_params: DZMultiParams::new([
                TriodeModel::Rsd1,
                TriodeModel::Rsd1,
                TriodeModel::Rsd1,
                TriodeModel::Rsd1,
            ]),
        }
    }

    fn stamp_resistors(&self, state: &mut Self::State) {
        state.set_resistors(
            mna::build_resistor!(
                ELEM, NODES, {
                    r8: 100e3  => (N010, N014),
                    r9: 1.5e3  => (N015,),

                    r10: 100e3 => (N016,),
                    r11: 3.3e6 => (N016, N030),
                    r12: 680e3 => (N030,),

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

                    r24: 1.5e3 => (N032,),
                    r25: 100e3 => (N027, N031),
                }
            )
        );
    }

    fn update_sample_rate(&mut self, new: f64, old: f64) {
        self.capacitors.update_sample_rate(new, old);
    }

    #[inline]
    fn stamp_linear(&self, state: &mut Self::State) {
        state.stamp_voltage_source_a_gnd(N013, 0);
        state.stamp_voltage_source_a_gnd(N010, 1);
        state.stamp_voltage_source_a_gnd(N027, 2);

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
        state.set_input(1, crate::VE);
        state.set_input(2, crate::VC);
    }

    #[inline]
    fn stamp_non_linear(&self, state: &mut Self::State) {
        #[cfg(target_feature = "neon")]
        self.stamp_nl_neon(state);

        #[cfg(not(target_feature = "neon"))]
        self.stamp_nl(state)
    }

    #[inline]
    fn process(&mut self, state: &mut Self::State) -> f64 {
        state.solve(self, N013);
        self.capacitors.update_z_state(state);

        state.x[N030]
    }
}
