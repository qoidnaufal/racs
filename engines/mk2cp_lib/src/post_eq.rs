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

    q1: Transistor,
    q2: Transistor,
    q3: Transistor,
    q4: Transistor,

    pub active: bool,
}

const R_POT: f64 = 50e3;
pub const V_SUPPLY: f64 = 24.0;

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

mna::build_capacitors!(
    Capacitors, NonLinearState, NODES, ELEM, LEN, {
        c1: 0.1e-6    => (N043, N044),
        c2: 3.3e-6    => (N051,),      // 3.3e-6 or 10e-6
        c3: 47e-12    => (N049, N052), // 10e-12 or 47e-12
        c4: 47e-12    => (N048, N052), // 10e-12 or 47e-12
        c5: 0.22e-6   => (N052, N053),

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

pub const DEFAULT_EQ80: f64 = 0.75;
pub const DEFAULT_EQ240: f64 = 0.7;
pub const DEFAULT_EQ750: f64 = 0.208;
pub const DEFAULT_EQ2200: f64 = 0.625;
pub const DEFAULT_EQ6600: f64 = 0.666;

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

            q1: Transistor::QMPSA20,
            q2: Transistor::QMPSA20,
            q3: Transistor::QMPSA20,
            q4: Transistor::MPSA70,
            active: true,
        }
    }

    fn stamp_resistors(&self, state: &mut Self::State) {
        state.set_resistors(
            mna::build_resistor!(
                ELEM, NODES, {
                    r1: 1e6     => (N044,),
                    r2: 470e3   => (N051, N044),
                    r3: 22e3    => (N050, N051), // 3.32e3 or 22e3
                    r4: 3.32e3  => (N045,),
                    r5: 3.32e3  => (N045, N046),
                    r6: 22e3    => (N047,),
                    r7: 3.32e3  => (N048, N052),
                    r8: 3.32e3  => (N052,),
                    r9: 100e3   => (N053,),
                    r_active: 68e3 => (N069,),

                    r55: 470.0  => (N054, N055),
                    r56: 470.0  => (N057, N058),
                    r57: 470.0  => (N060, N061),
                    r58: 1e3    => (N063, N064),
                    r59: 1e3    => (N066, N067),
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
        let SimdGummelPoon {
            i_be_eq,
            i_bc_eq,
            i_ce_eq,
            g_mu,
            g_pi,
            g_o,
            g_m,
        } = SimdGummelPoon::<4>::calc4(
            self.q1, self.q2, self.q3, self.q4,
            [state.x[N044], state.x[N046], state.x[N048], state.x[N049]],
            [state.x[N050], state.x[N049], state.x[N050], state.x[N052]],
            [state.x[N045], state.x[N047], state.x[N047], state.x[N050]],
        );

        // nb, nc, ne
        let nodes = [
            N044, N050, N045,
            N046, N049, N047,
            N048, N050, N047,
            N049, N052, N050,
        ];

        for i in 0..4 {
            let nb = nodes[i * 3];
            let nc = nodes[i * 3 + 1];
            let ne = nodes[i * 3 + 2];

            state.stamp_current_source(nb, nc, i_bc_eq[i]);
            state.stamp_current_source(nb, ne, i_be_eq[i]);
            state.stamp_current_source(nc, ne, i_ce_eq[i]);
            state.stamp_bjt_gummel_poon(
                nb, nc, ne,
                g_mu[i],
                g_pi[i],
                g_o[i],
                g_m[i],
            );
        }
    }

    #[cfg(not(target_feature = "neon"))]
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
            state.stamp_bjt_gummel_poon(
                nb, nc, ne,
                output.g_mu,
                output.g_pi,
                output.g_o,
                output.g_m
            );
        }
    }

    fn set_input(&self, state: &mut Self::State, input: f64) {
        state.set_input(0, input);
        state.set_input(1, V_SUPPLY);
    }

    fn process(&mut self, state: &mut Self::State) -> f64 {
        state.solve(self, N044);
        self.capacitors.update_z_state(state);
        self.inductors.update_z_state(state);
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

        let input = sine_wave(50.0);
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
