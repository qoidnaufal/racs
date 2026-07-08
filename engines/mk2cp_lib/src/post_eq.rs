use core::cell::Cell;

use mna::state2::{NonLinearState2, MnaCircuit};
use mna::components::bjt::*;
use mna::components::linear::*;

mna::build_nodes!(
    NodeId {
        // N042,
        N043,
        N051,
        N053,

        N054,
        N055,
        N056,
        N057,
        N058,
        N059,
        N060,
        N061,
        N062,
        N063,
        N064,
        N065,
        N066,
        N067,
        N068,
        N069,

        N044,
        N045,

        N046,
        N047,
        N048,

        N049,
        N050,
        N052,
    }
);

const NUM_NL: usize = 4 * 2;
const SWITCHES: usize = 1;
const NODES: usize = NodeId::NODE_COUNT;
const VS: usize = 2;
const ELEM: usize = NODES + SWITCHES + VS;

pub struct GraphEq {
    capacitors: Capacitors,
    inductors: Inductors,

    pub pot80: Potentiometer,
    pub pot240: Potentiometer,
    pub pot750: Potentiometer,
    pub pot22k: Potentiometer,
    pub pot66k: Potentiometer,

    v_be_prev: Cell<[f64; 4]>,
    v_bc_prev: Cell<[f64; 4]>,

    pub active: bool,
}

const R_POT: f64 = 50e3;

pub const DEFAULT_EQ80: f64 = 0.75;
pub const DEFAULT_EQ240: f64 = 0.7;
pub const DEFAULT_EQ750: f64 = 0.208;
pub const DEFAULT_EQ2200: f64 = 0.625;
pub const DEFAULT_EQ6600: f64 = 0.666;

impl GraphEq {
    pub fn set_active(&mut self, active: bool) {
        self.active = active
    }

    /// val between 0-1
    pub fn set_80_hz(&mut self, val: f64) {
        self.pot80.update(R_POT, val);
    }

    /// val between 0-1
    pub fn set_240_hz(&mut self, val: f64) {
        self.pot240.update(R_POT, val);
    }

    /// val between 0-1
    pub fn set_750_hz(&mut self, val: f64) {
        self.pot750.update(R_POT, val);
    }

    /// val between 0-1
    pub fn set_2200_hz(&mut self, val: f64) {
        self.pot22k.update(R_POT, val);
    }

    /// val between 0-1
    pub fn set_6600_hz(&mut self, val: f64) {
        self.pot66k.update(R_POT, val);
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    pub fn stamp_nl_neon(&self, state: &mut <Self as MnaCircuit>::State) {
        let SimdEbersMollv2 {
            ic_eq,
            ib_eq,
            g_pi,
            g_mu,
            g_m,
            g_mr,
            det_inv,
            v_be,
            v_bc,
        } = SimdEbersMollv2::<4>::calc4(
            &PARAMS,
            get_voltage(&state.next_x, 0),
            get_voltage(&state.next_x, 1),
            get_voltage(&state.next_x, 2),
            self.v_be_prev.get(),
            self.v_bc_prev.get(),
        );

        self.v_be_prev.set(v_be);
        self.v_bc_prev.set(v_bc);

        for i in 0..4 {
            let nb = BJT_NODES[i * 3] as usize;
            let nc = BJT_NODES[i * 3 + 1] as usize;
            let ne = BJT_NODES[i * 3 + 2] as usize;

            state.stamp_current_source(nb, ne, ib_eq[i]);
            state.stamp_current_source(nc, ne, ic_eq[i]);
            state.stamp_bjt_conductance(
                g_pi[i],
                g_mu[i],
                g_m[i],
                g_mr[i],
                det_inv[i],
                i
            );
        }
    }

    #[inline(always)]
    pub fn stamp_nl(&self, state: &mut <Self as MnaCircuit>::State) {
        let mut v_be_prev = self.v_be_prev.get();
        let mut v_bc_prev = self.v_bc_prev.get();

        for i in 0..4 {
            let nb = BJT_NODES[i * 3] as usize;
            let nc = BJT_NODES[i * 3 + 1] as usize;
            let ne = BJT_NODES[i * 3 + 2] as usize;

            let output = DEVICES[i].ebers_moll(
                state.next_x[nb],
                state.next_x[nc],
                state.next_x[ne],
                v_be_prev[i],
                v_bc_prev[i],
            );

            v_be_prev[i] = output.v_be;
            v_bc_prev[i] = output.v_bc;

            state.stamp_current_source(nb, ne, output.ib_eq);
            state.stamp_current_source(nc, ne, output.ic_eq);
            state.stamp_bjt_conductance(
                output.g_pi,
                output.g_mu,
                output.g_m,
                output.g_mr,
                output.det_inv,
                i
            );
        }

        self.v_be_prev.set(v_be_prev);
        self.v_bc_prev.set(v_bc_prev);
    }
}

// pub const V_SUPPLY: f64 = -crate::VC;

/// nb, nc, ne
const BJT_NODES: [NodeId; 12] = [
    N044, N050, N045,
    N046, N049, N047,
    N048, N050, N047,
    N049, N052, N050,
];

const fn get_voltage(next_x: &math::vector::VecF<ELEM>, offset: usize) -> [f64; 4] {
    [
        next_x.data[BJT_NODES[offset] as usize],
        next_x.data[BJT_NODES[offset + 3] as usize],
        next_x.data[BJT_NODES[offset + 6] as usize],
        next_x.data[BJT_NODES[offset + 9] as usize],
    ]
}

const DEVICES: [Transistor; 4] = [
    Transistor::MPSA63,
    Transistor::MPSA70,
    Transistor::MPSA70,
    Transistor::MPSA20,
];

mna::build_capacitors2!(
    Capacitors, <GraphEq as MnaCircuit>::State, ELEM, NODES, {
        c1: 0.1e-6    => (N043, N044),
        c2: 10e-6     => (N051,),
        c3: 10e-12    => (N049, N052),
        c4: 10e-12    => (N048, N052),
        c5: 10e-6     => (N052, N053),

        c55: 3.3e-6   => (N056, N069),
        c56: 0.47e-6  => (N059, N069),
        c57: 0.22e-6  => (N062, N069),
        c58: 0.15e-6  => (N065, N069),
        c59: 0.033e-6 => (N068, N069),
    }
);

mna::build_inductors2!(
    Inductors, <GraphEq as MnaCircuit>::State, ELEM, NODES, {
        l55: 1.0   => (N055, N056),
        l56: 0.39  => (N058, N059),
        l57: 0.22  => (N061, N062),
        l58: 0.068 => (N064, N065),
        l59: 0.033 => (N067, N068),
    }
);

const PARAMS: SimdParams<4> = SimdParams::new(DEVICES);

impl MnaCircuit for GraphEq {
    type State = NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL>;

    fn new(sample_rate: f64) -> Self {
        Self {
            capacitors: Capacitors::new(sample_rate),
            inductors: Inductors::new(sample_rate),

            pot80: Potentiometer::new(R_POT, 0.5),
            pot240: Potentiometer::new(R_POT, 0.5),
            pot750: Potentiometer::new(R_POT, 0.5),
            pot22k: Potentiometer::new(R_POT, 0.5),
            pot66k: Potentiometer::new(R_POT, 0.5),

            v_be_prev: Cell::new([0f64; 4]),
            v_bc_prev: Cell::new([0f64; 4]),

            active: true,
        }
    }

    fn stamp_linear_components(&self, state: &mut Self::State) {
        self.capacitors.stamp(state);
        self.inductors.stamp(state);
        mna::build_resistor!(
            ELEM, NODES, state, {
                r_in: 1.7e6     => (N043,),
                r1: 470e3       => (N044,),
                r2: 470e3       => (N044, N051),
                r3: 3.3e3       => (N050, N051),
                r4: 3.3e3       => (N045,),
                r5: 3.3e3       => (N045, N046),
                r6: 22e3        => (N047,),
                r7: 3.3e3       => (N048, N052),
                r8: 3.3e3       => (N052,),
                r_output: 1e6   => (N053,),
                r_active: 68e3  => (N069,),

                r55: 470.0      => (N054, N055),
                r56: 470.0      => (N057, N058),
                r57: 470.0      => (N060, N061),
                r58: 1e3        => (N063, N064),
                r59: 1e3        => (N066, N067),
            }
        );
    }

    fn update_sample_rate(&mut self, new: f64, old: f64, state: &mut Self::State) {
        self.capacitors.update_sample_rate(new, old, state);
        self.inductors.update_sample_rate(new, old, state);
    }

    fn register_constant_state(&self, state: &mut Self::State) {
        state.constant_state_builder()
            .set_input_signal(N043 as usize)
            .set_power_supply(N050 as usize, -42.0)
            .stamp_bjt_incident(N044 as usize, N050 as usize, N045 as usize)
            .stamp_bjt_incident(N046 as usize, N049 as usize, N047 as usize)
            .stamp_bjt_incident(N048 as usize, N050 as usize, N047 as usize)
            .stamp_bjt_incident(N049 as usize, N052 as usize, N050 as usize)
            .stamp_switch_incident_gnd(N069 as usize)
            .finish();
    }

    fn stamp_variables(&self, state: &mut Self::State) {
        state.update_switch_gnd(N069 as usize, 0, self.active);
        state.stamp_potentiometer(N048 as usize, N054 as usize, N046 as usize, &self.pot80);
        state.stamp_potentiometer(N048 as usize, N057 as usize, N046 as usize, &self.pot240);
        state.stamp_potentiometer(N048 as usize, N060 as usize, N046 as usize, &self.pot750);
        state.stamp_potentiometer(N048 as usize, N063 as usize, N046 as usize, &self.pot22k);
        state.stamp_potentiometer(N048 as usize, N066 as usize, N046 as usize, &self.pot66k);
    }

    fn stamp_reactive_state(&self, state: &mut Self::State) {
        self.capacitors.stamp_z_state(state);
        self.inductors.stamp_z_state(state);
    }

    fn stamp_non_linear(&self, state: &mut Self::State) {
        #[cfg(target_feature = "neon")]
        self.stamp_nl_neon(state);
        #[cfg(not(target_feature = "neon"))]
        self.stamp_nl(state);
    }

    fn process(&mut self, state: &mut Self::State) -> f64 {
        state.solve(self);
        self.capacitors.update_z_state(state);
        self.inductors.update_z_state(state);
        state.x[N053 as usize]
    }
}

#[cfg(test)]
mod peq1 {
    #![allow(unused)]
    use super::*;
    use mna::state2::Circuit2;

    const NUM_SAMPLE: usize = 400;

    fn sine_wave(amplitude: f64) -> Box<[f64]> {
        (0..NUM_SAMPLE).map(|n| {
            let t = n as f64 / 48e3;
            (2.0 * core::f64::consts::PI * 440.0 * t).sin() * amplitude
        })
        .collect()
    }

    #[test]
    fn bjt() {
        let mut c: Circuit2<GraphEq> = Circuit2::new(48e3);
        c.model.set_80_hz(DEFAULT_EQ80);
        c.model.set_240_hz(DEFAULT_EQ240);
        c.model.set_750_hz(DEFAULT_EQ750);
        c.model.set_2200_hz(DEFAULT_EQ2200);
        c.model.set_6600_hz(DEFAULT_EQ6600);
        // c.model.set_active(false);

        for _ in 0..48000 { c.process(0.0); }
        #[cfg(feature = "stats")] c.state.stats.reset_stats();

        let input = sine_wave(50.0);
        for i in 0..NUM_SAMPLE {
            // let v_in = 0.0;
            let v_in = input[i];
            let out = c.process(v_in);
            println!(
                "input: {v_in:.2e} | output: {out:.2e}
                | vb_q1: {:.2e} | vc_q1: {:.2e} | ve_q1: {:.2e}
                | vb_q2: {:.2e} | vc_q2: {:.2e} | ve_q2: {:.2e}
                | vb_q3: {:.2e} | vc_q3: {:.2e} | ve_q3: {:.2e}
                | vb_q4: {:.2e} | vc_q4: {:.2e} | ve_q4: {:.2e}",
                c.state.x[N044 as usize], c.state.x[N050 as usize], c.state.x[N045 as usize],
                c.state.x[N046 as usize], c.state.x[N049 as usize], c.state.x[N047 as usize],
                c.state.x[N048 as usize], c.state.x[N050 as usize], c.state.x[N047 as usize],
                c.state.x[N049 as usize], c.state.x[N052 as usize], c.state.x[N050 as usize],
            );
        }
        #[cfg(feature = "stats")] c.state.stats.print_stats("post-eq", NUM_SAMPLE as f64);
    }
}

// // --- Q1 internal nodes ---
// const N100: usize = 27;
// const N101: usize = 28;
// const N102: usize = 29;

// // --- Q2 internal nodes ---
// const N200: usize = 30;
// const N201: usize = 31;
// const N202: usize = 32;

// // --- Q3 internal nodes ---
// const N300: usize = 33;
// const N301: usize = 34;
// const N302: usize = 35;

// // --- Q4 internal nodes ---
// const N400: usize = 36;
// const N401: usize = 37;
// const N042: usize = 38;
