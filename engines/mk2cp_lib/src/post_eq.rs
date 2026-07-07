use core::cell::Cell;

use math::matrix::Matrix;
use mna::circuit::*;
use mna::state::NonLinearState;
use mna::components::bjt::*;
use mna::components::linear::*;

const N043: usize = 0;
const N051: usize = 1;
const N053: usize = 2;

const N054: usize = 3;
const N055: usize = 4;
const N056: usize = 5;
const N057: usize = 6;
const N058: usize = 7;
const N059: usize = 8;
const N060: usize = 9;
const N061: usize = 10;
const N062: usize = 11;
const N063: usize = 12;
const N064: usize = 13;
const N065: usize = 14;
const N066: usize = 15;
const N067: usize = 16;
const N068: usize = 17;
const N069: usize = 18;

const N044: usize = 19;
const N045: usize = 20;

const N046: usize = 21;
const N047: usize = 22;
const N048: usize = 23;

const N049: usize = 24;
const N050: usize = 25;
const N052: usize = 26;

const SWITCHES: usize = 1;
const NODES: usize = 27 + SWITCHES;
const VS: usize = 2;
const ELEM: usize = NODES + VS;
const LEN: usize = ELEM * ELEM;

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

    // #[inline(always)]
    // #[cfg(target_feature = "neon")]
    // pub fn gummel_poon(&self, state: &mut <Self as Mna>::State) {
    //     let SimdGummelPoon {
    //         i_be_eq,
    //         i_ce_eq,
    //         // g_mu,
    //         g_pi,
    //         g_o,
    //         g_m,
    //         v_be,
    //         v_bc,
    //     } = SimdGummelPoon::<4>::calc4(
    //         &PARAMS,
    //         [state.x[N044], state.x[N046], state.x[N048], state.x[N049]],
    //         [state.x[N050], state.x[N049], state.x[N050], state.x[N052]],
    //         [state.x[N045], state.x[N047], state.x[N047], state.x[N050]],
    //         self.v_be_prev.get(),
    //         self.v_bc_prev.get(),
    //     );

    //     self.v_be_prev.set(v_be);
    //     self.v_bc_prev.set(v_bc);

    //     for i in 0..4 {
    //         let nb = BJT_NODES[i * 3];
    //         let nc = BJT_NODES[i * 3 + 1];
    //         let ne = BJT_NODES[i * 3 + 2];

    //         state.stamp_current_source(nb, ne, i_be_eq[i]);
    //         // state.stamp_current_source(nb, nc, i_bc_eq[i]);
    //         state.stamp_current_source(nc, ne, i_ce_eq[i]);
    //         state.stamp_bjt_gummel_poon(nb, nc, ne, g_mu[i], g_pi[i], g_o[i], g_m[i]);
    //     }
    // }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    pub fn ebers_moll(&self, state: &mut <Self as Mna>::State) {
        let SimdEbersMoll {
            ic_eq,
            ib_eq,
            g_m,
            g_o,
            g_pi,
            g_mu,
            g_mr,
            v_be,
            v_bc,
        } = SimdEbersMoll::<4>::calc4(
            &PARAMS,
            [state.x[N044], state.x[N046], state.x[N048], state.x[N049]],
            [state.x[N050], state.x[N049], state.x[N050], state.x[N052]],
            [state.x[N045], state.x[N047], state.x[N047], state.x[N050]],
            self.v_be_prev.get(),
            self.v_bc_prev.get(),
        );

        self.v_be_prev.set(v_be);
        self.v_bc_prev.set(v_bc);

        for i in 0..4 {
            let nb = BJT_NODES[i * 3];
            let nc = BJT_NODES[i * 3 + 1];
            let ne = BJT_NODES[i * 3 + 2];

            state.stamp_current_source(nb, ne, ib_eq[i]);
            state.stamp_current_source(nc, ne, ic_eq[i]);
            state.stamp_bjt_ebers_moll(
                nb, nc, ne,
                g_m[i],
                g_o[i],
                g_pi[i],
                g_mu[i],
                g_mr[i]
            );
        }
    }
}

pub const V_SUPPLY: f64 = -crate::VC;

/// nb, nc, ne
const BJT_NODES: [usize; 12] = [
    N044, N050, N045,
    N046, N049, N047,
    N048, N050, N047,
    N049, N052, N050,
];

const DEVICES: [Transistor; 4] = [
    Transistor::MPSA63,
    Transistor::MPSA70,
    Transistor::MPSA70,
    Transistor::MPSA20,
];

mna::build_capacitors!(
    Capacitors, NonLinearState, NODES, ELEM, LEN, {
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

mna::build_inductors!(
    Inductors, NonLinearState, NODES, ELEM, LEN, {
        l55: 1.0   => (N055, N056),
        l56: 0.39  => (N058, N059),
        l57: 0.22  => (N061, N062),
        l58: 0.068 => (N064, N065),
        l59: 0.033 => (N067, N068),
    }
);

const PARAMS: SimdParams<4> = SimdParams::new(DEVICES);

impl Mna for GraphEq {
    type State = NonLinearState<NODES, ELEM, LEN>;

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

    fn stamp_resistors(&self, state: &mut Self::State) {
        state.set_resistors(
            mna::build_resistor!(
                ELEM, NODES, {
                    r1: 1e6         => (N044,),
                    r2: 470e3       => (N044, N051),
                    r3: 3.3e3       => (N050, N051),
                    r4: 3.3e3       => (N045,),
                    r5: 3.3e3       => (N045, N046),
                    r6: 22e3        => (N047,),
                    r7: 3.3e3       => (N048, N052),
                    r8: 3.3e3       => (N052,),
                    r_output: 10e3  => (N053,),
                    r_active: 68e3  => (N069,),

                    r55: 470.0      => (N054, N055),
                    r56: 470.0      => (N057, N058),
                    r57: 470.0      => (N060, N061),
                    r58: 1e3        => (N063, N064),
                    r59: 1e3        => (N066, N067),
                }
            )
        );
    }

    fn update_sample_rate(&mut self, new: f64, old: f64) {
        self.capacitors.update_sample_rate(new, old);
        self.inductors.update_sample_rate(new, old);
    }

    fn stamp_linear(&self, state: &mut Self::State) {
        state.stamp_voltage_source_a_gnd(N043, 0);
        state.stamp_voltage_source_a_gnd(N050, 1);

        state.stamp_switch_ideal_gnd(N069, SWITCHES, 0, self.active);

        self.capacitors.stamp(state);
        self.inductors.stamp(state);

        state.stamp_potentiometer(N048, N054, N046, &self.pot80);
        state.stamp_potentiometer(N048, N057, N046, &self.pot240);
        state.stamp_potentiometer(N048, N060, N046, &self.pot750);
        state.stamp_potentiometer(N048, N063, N046, &self.pot22k);
        state.stamp_potentiometer(N048, N066, N046, &self.pot66k);
    }

    fn stamp_reactive_state(&self, state: &mut Self::State) {
        self.capacitors.stamp_z_state(state);
        self.inductors.stamp_z_state(state);
    }

    #[cfg(target_feature = "neon")]
    fn stamp_non_linear(&self, state: &mut Self::State) {
        self.ebers_moll(state);
        // self.gummel_poon(state);
    }

    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear(&self, state: &mut Self::State) {
        let mut v_be_prev = self.v_be_prev.get();
        let mut v_bc_prev = self.v_bc_prev.get();

        for i in 0..4 {
            let nb = BJT_NODES[i * 3];
            let nc = BJT_NODES[i * 3 + 1];
            let ne = BJT_NODES[i * 3 + 2];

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
            state.stamp_bjt_ebers_moll(
                nb, nc, ne,
                output.g_m,
                output.g_o,
                output.g_pi,
                output.g_mu,
                output.g_mr
            );
        }

        self.v_be_prev.set(v_be_prev);
        self.v_bc_prev.set(v_bc_prev);
    }

    fn set_input(&self, state: &mut Self::State, input: f64) {
        state.set_input(0, input);
        state.set_input(1, V_SUPPLY);
    }

    fn process(&mut self, state: &mut Self::State) -> f64 {
        // N044 here is to tell the solver where non linear nodes start
        state.solve(self, N044);
        self.capacitors.update_z_state(state);
        self.inductors.update_z_state(state);
        state.x[N053]
    }
}

#[cfg(test)]
mod peq1 {
    #![allow(unused)]
    use super::*;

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
        let mut c: Circuit<GraphEq> = Circuit::new(48e3);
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
                c.state.x[N044], c.state.x[N050], c.state.x[N045],
                c.state.x[N046], c.state.x[N049], c.state.x[N047],
                c.state.x[N048], c.state.x[N050], c.state.x[N047],
                c.state.x[N049], c.state.x[N052], c.state.x[N050],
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
