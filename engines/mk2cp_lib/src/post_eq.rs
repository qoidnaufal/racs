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

const SWITCHES: usize = 1;
const NODES: usize = 27 + SWITCHES;
const VS: usize = 2;
const ELEM: usize = NODES + VS;
const LEN: usize = ELEM * ELEM;

pub struct GraphEq {
    pub c1: Capacitor,
    pub c2: Capacitor,
    pub c3: Capacitor,
    pub c4: Capacitor,
    pub c5: Capacitor,

    pub pot80: Potentiometer,
    pub l55: Inductor,
    pub c55: Capacitor,

    pub pot240: Potentiometer,
    pub l56: Inductor,
    pub c56: Capacitor,

    pub pot750: Potentiometer,
    pub l57: Inductor,
    pub c57: Capacitor,

    pub pot22k: Potentiometer,
    pub l58: Inductor,
    pub c58: Capacitor,

    pub pot66k: Potentiometer,
    pub l59: Inductor,
    pub c59: Capacitor,

    q1: Transistor,
    q2: Transistor,
    q3: Transistor,
    q4: Transistor,

    pub active: bool,
}

const R_POT: f64 = 50e3;
const V_SUPPLY: f64 = 24.0;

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
}

pub const DEFAULT_EQ80: f64 = 0.75;
pub const DEFAULT_EQ240: f64 = 0.7;
pub const DEFAULT_EQ750: f64 = 0.208;
pub const DEFAULT_EQ2200: f64 = 0.625;
pub const DEFAULT_EQ6600: f64 = 0.666;

impl Mna for GraphEq {
    type State = NonLinearState<NODES, ELEM, LEN>;

    fn new(sample_rate: f64) -> Self {
        Self {
            c1: Capacitor::new(0.1e-6, sample_rate),
            c2: Capacitor::new(10e-6, sample_rate),
            c3: Capacitor::new(10e-12, sample_rate),
            c4: Capacitor::new(10e-12, sample_rate),
            c5: Capacitor::new(0.22e-6, sample_rate),

            pot80: Potentiometer::new(R_POT, 0.5),
            l55: Inductor::new(1.0, sample_rate),
            c55: Capacitor::new(3.3e-6, sample_rate),

            pot240: Potentiometer::new(R_POT, 0.5),
            l56: Inductor::new(0.39, sample_rate),
            c56: Capacitor::new(0.47e-6, sample_rate),

            pot750: Potentiometer::new(R_POT, 0.5),
            l57: Inductor::new(0.22, sample_rate),
            c57: Capacitor::new(0.22e-6, sample_rate),

            pot22k: Potentiometer::new(R_POT, 0.5),
            l58: Inductor::new(0.068, sample_rate),
            c58: Capacitor::new(0.15e-6, sample_rate),

            pot66k: Potentiometer::new(R_POT, 0.5),
            l59: Inductor::new(0.033, sample_rate),
            c59: Capacitor::new(0.033e-6, sample_rate),

            q1: Transistor::MPSA20,
            q2: Transistor::MPSA20,
            q3: Transistor::MPSA20,
            q4: Transistor::MPSA63,
            active: true,
        }
    }

    fn stamp_resistors(&self, state: &mut Self::State) {
        const RESISTORS: Matrix<LEN, ELEM> = mna::build_resistor!(
            ELEM, NODES, {
                r1: 1e6     => (N044,),
                r2: 470e3   => (N044, N051),
                r3: 3.32e3  => (N050, N051),
                r4: 3.32e3  => (N045,),
                r5: 3.32e3  => (N045, N046),
                r6: 22e3    => (N047,),
                r7: 3.32e3  => (N048, N052),
                r8: 3.32e3  => (N052,),
                r10: 68e3   => (N069,),

                r55: 470.0  => (N054, N055),
                r56: 470.0  => (N057, N058),
                r57: 470.0  => (N060, N061),
                r58: 1e3    => (N063, N064),
                r59: 1e3    => (N066, N067),
            }
        );
        state.set_resistors(RESISTORS);
    }

    fn update_sample_rate(&mut self, new: f64, old: f64) {
        self.c1.update_sample_rate(new, old);
        self.c2.update_sample_rate(new, old);
        self.c3.update_sample_rate(new, old);
        self.c4.update_sample_rate(new, old);
        self.c5.update_sample_rate(new, old);

        self.l55.update_sample_rate(new, old);
        self.l56.update_sample_rate(new, old);
        self.l57.update_sample_rate(new, old);
        self.l58.update_sample_rate(new, old);
        self.l59.update_sample_rate(new, old);

        self.c55.update_sample_rate(new, old);
        self.c56.update_sample_rate(new, old);
        self.c57.update_sample_rate(new, old);
        self.c58.update_sample_rate(new, old);
        self.c59.update_sample_rate(new, old);
    }

    fn stamp_linear(&self, state: &mut Self::State) {
        state.stamp_voltage_source_a_gnd(N043, 0);
        state.stamp_voltage_source_a_gnd(N050, 1);

        state.stamp_switch_ideal_gnd(N069, SWITCHES, 0, self.active);

        state.stamp_capacitor(N043, N044, &self.c1);
        state.stamp_capacitor_gnd(N051, &self.c2);
        state.stamp_capacitor(N049, N052, &self.c3);
        state.stamp_capacitor(N048, N052, &self.c4);
        state.stamp_capacitor(N052, N053, &self.c5);

        state.stamp_potentiometer(N048, N054, N046, &self.pot80);
        state.stamp_potentiometer(N048, N057, N046, &self.pot240);
        state.stamp_potentiometer(N048, N060, N046, &self.pot750);
        state.stamp_potentiometer(N048, N063, N046, &self.pot22k);
        state.stamp_potentiometer(N048, N066, N046, &self.pot66k);

        state.stamp_inductor(N055, N056, &self.l55);
        state.stamp_inductor(N058, N059, &self.l56);
        state.stamp_inductor(N061, N062, &self.l57);
        state.stamp_inductor(N064, N065, &self.l58);
        state.stamp_inductor(N067, N068, &self.l59);

        state.stamp_capacitor(N056, N069, &self.c55);
        state.stamp_capacitor(N059, N069, &self.c56);
        state.stamp_capacitor(N062, N069, &self.c57);
        state.stamp_capacitor(N065, N069, &self.c58);
        state.stamp_capacitor(N068, N069, &self.c59);
    }

    fn stamp_reactive_state(&self, state: &mut Self::State) {
        state.stamp_capacitor_z_state(N043, N044, &self.c1);
        state.stamp_capacitor_z_state_gnd(N051, &self.c2);
        state.stamp_capacitor_z_state(N049, N052, &self.c3);
        state.stamp_capacitor_z_state(N048, N052, &self.c4);
        state.stamp_capacitor_z_state(N052, N053, &self.c5);

        state.stamp_inductor_z_state(N055, N056, &self.l55);
        state.stamp_inductor_z_state(N058, N059, &self.l56);
        state.stamp_inductor_z_state(N061, N062, &self.l57);
        state.stamp_inductor_z_state(N064, N065, &self.l58);
        state.stamp_inductor_z_state(N067, N068, &self.l59);

        state.stamp_capacitor_z_state(N056, N069, &self.c55);
        state.stamp_capacitor_z_state(N059, N069, &self.c56);
        state.stamp_capacitor_z_state(N062, N069, &self.c57);
        state.stamp_capacitor_z_state(N065, N069, &self.c58);
        state.stamp_capacitor_z_state(N068, N069, &self.c59);
    }

    fn stamp_non_linear(&self, state: &mut Self::State) {
        // nb, nc, ne
        let nodes = [
            N044, N050, N045,
            N046, N049, N047,
            N048, N050, N047,
            N049, N052, N050,
        ];

        let devices = [&self.q1, &self.q2, &self.q3, &self.q4];

        for i in 0..4 {
            let nb = nodes[i * 3];
            let nc = nodes[i * 3 + 1];
            let ne = nodes[i * 3 + 2];

            let output = devices[i].gummel_poon(state.next_x[nb], state.next_x[nc], state.next_x[ne]);

            state.stamp_current_source(nb, nc, output.i_bc_eq);
            state.stamp_current_source(nb, ne, output.i_be_eq);
            state.stamp_current_source(nc, ne, output.i_ce_eq);
            state.stamp_bjt_gummel_poon(nb, nc, ne, &output);
        }
    }

    fn set_input(&self, state: &mut Self::State, input: f64) {
        state.set_input(0, input);
        state.set_input(1, V_SUPPLY);
    }

    fn process(&mut self, state: &mut Self::State) -> f64 {
        state.solve(self, N044);

        state.update_capacitor_z_state(N043, N044, &mut self.c1);
        state.update_capacitor_z_state_gnd(N051, &mut self.c2);
        state.update_capacitor_z_state(N049, N052, &mut self.c3);
        state.update_capacitor_z_state(N048, N052, &mut self.c4);
        state.update_capacitor_z_state(N052, N053, &mut self.c5);

        state.update_inductor_z_state(N055, N056, &mut self.l55);
        state.update_inductor_z_state(N058, N059, &mut self.l56);
        state.update_inductor_z_state(N061, N062, &mut self.l57);
        state.update_inductor_z_state(N064, N065, &mut self.l58);
        state.update_inductor_z_state(N067, N068, &mut self.l59);

        state.update_capacitor_z_state(N056, N069, &mut self.c55);
        state.update_capacitor_z_state(N059, N069, &mut self.c56);
        state.update_capacitor_z_state(N062, N069, &mut self.c57);
        state.update_capacitor_z_state(N065, N069, &mut self.c58);
        state.update_capacitor_z_state(N068, N069, &mut self.c59);

        state.x[N053]
    }
}

#[cfg(test)]
mod peq1 {
    use super::*;

    const NUM_SAMPLE: usize = 200;

    fn sine_wave(amplitude: f64) -> [f64; NUM_SAMPLE] {
        core::array::from_fn(|n| {
            let t = n as f64 / 48e3;
            (2.0 * core::f64::consts::PI * 440.0 * t).sin() * amplitude
        })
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

        // let out = c.process(180.0);
        // println!(
        //     "output: {out:.2} | vb: {:.2} | vc: {:.2} | ve: {:.2}",
        //     c.state.x[N044], c.state.x[N050], c.state.x[N045]
        // );
        // #[cfg(feature = "stats")] c.state.stats.print_stats("post-eq", 1.0);

        for _ in 0..48000 { c.process(0.0); }
        #[cfg(feature = "stats")] c.state.stats.reset_stats();

        let input = sine_wave(100.0);
        for i in 0..NUM_SAMPLE {
            let out = c.process(input[i]);
            println!(
                "output: {out:.2} | vb: {:.2} | vc: {:.2} | ve: {:.2}",
                c.state.x[N044], c.state.x[N050], c.state.x[N045]
            );
        }
        #[cfg(feature = "stats")] c.state.stats.print_stats("post-eq", NUM_SAMPLE as f64);
    }
}
