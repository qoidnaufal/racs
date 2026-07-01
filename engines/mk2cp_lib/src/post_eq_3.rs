use math::matrix::Matrix;
use mna::circuit::*;
use mna::state::NonLinearState;
use mna::components::opamp::*;
use mna::components::linear::*;

const N041: usize = 0;
const N042: usize = 1;
const N050: usize = 2;

const N051: usize = 3;
const N052: usize = 4;
const N053: usize = 5;

const N054: usize = 6;
const N055: usize = 7;
const N056: usize = 8;

const N057: usize = 9;
const N058: usize = 10;
const N059: usize = 11;

const N060: usize = 12;
const N061: usize = 13;
const N062: usize = 14;

const N063: usize = 15;
const N064: usize = 16;
const N065: usize = 17;

const N066: usize = 18;

const N044: usize = 19;
const N046: usize = 20;
const N047: usize = 21;
const N048: usize = 22;
const N049: usize = 23;

const SWITCHES: usize = 1;
const NODES: usize = 24 + SWITCHES;
const VS: usize = 3;
const ELEM: usize = NODES + VS;
const LEN: usize = ELEM * ELEM;

pub struct GraphEq {
    capacitors: Capacitors,
    inductors: Inductors,

    pub pot80: Potentiometer,
    pub pot240: Potentiometer,
    pub pot750: Potentiometer,
    pub pot2200: Potentiometer,
    pub pot6600: Potentiometer,

    u1a: OpAmp,
    u1b: OpAmp,

    pub active: bool,
}

const R_POT: f64 = 50e3;

impl GraphEq {
    pub fn set_active(&mut self, active: bool) {
        if self.active != active {
            self.active = active
        }
    }

    pub fn flat(&mut self) {
        self.pot80.update(R_POT, 0.5);
        self.pot240.update(R_POT, 0.5);
        self.pot750.update(R_POT, 0.5);
        self.pot2200.update(R_POT, 0.5);
        self.pot6600.update(R_POT, 0.5);
    }

    /// val between 0-1
    pub fn set_80_hz(&mut self, scale: f64) {
        self.pot80.update(R_POT, scale);
    }

    /// val between 0-1
    pub fn set_240_hz(&mut self, scale: f64) {
        self.pot240.update(R_POT, scale);
    }

    /// val between 0-1
    pub fn set_750_hz(&mut self, scale: f64) {
        self.pot750.update(R_POT, scale);
    }

    /// val between 0-1
    pub fn set_2200_hz(&mut self, scale: f64) {
        self.pot2200.update(R_POT, scale);
    }

    /// val between 0-1
    pub fn set_6600_hz(&mut self, scale: f64) {
        self.pot6600.update(R_POT, scale);
    }
}

pub const DEFAULT_EQ80: f64 = 0.7;
pub const DEFAULT_EQ240: f64 = 0.5;
pub const DEFAULT_EQ750: f64 = 0.208;
pub const DEFAULT_EQ2200: f64 = 0.605;
pub const DEFAULT_EQ6600: f64 = 0.666;

mna::build_capacitors!(
    Capacitors, NonLinearState, NODES, ELEM, LEN, {
        c41: 0.1e-6   => (N041, N042),
        c47: 10e-6    => (N049, N050),

        c60: 3.3e-6   => (N053, N066),
        c61: 0.47e-6  => (N056, N066),
        c62: 0.22e-6  => (N059, N066),
        c63: 0.15e-6  => (N062, N066),
        c64: 0.033e-6 => (N065, N066),
    }
);

mna::build_inductors!(
    Inductors, NonLinearState, NODES, ELEM, LEN, {
        l60: 1.0   => (N052, N053),
        l61: 0.39  => (N055, N056),
        l62: 0.22  => (N058, N059),
        l63: 0.068 => (N061, N062),
        l64: 0.033 => (N064, N065),
    }
);

impl Mna for GraphEq {
    type State = NonLinearState<NODES, ELEM, LEN>;

    fn new(sample_rate: f64) -> Self {
        Self {
            capacitors: Capacitors::new(sample_rate),
            inductors: Inductors::new(sample_rate),

            pot80: Potentiometer::new(R_POT, DEFAULT_EQ80),
            pot240: Potentiometer::new(R_POT, DEFAULT_EQ240),
            pot750: Potentiometer::new(R_POT, DEFAULT_EQ750),
            pot2200: Potentiometer::new(R_POT, DEFAULT_EQ2200),
            pot6600: Potentiometer::new(R_POT, DEFAULT_EQ6600),

            u1a: OpAmp::tl072(sample_rate, 30.0, -30.0),
            u1b: OpAmp::tl072(sample_rate, 30.0, -30.0),

            active: true,
        }
    }

    fn stamp_resistors(&self, state: &mut Self::State) {
        state.set_resistors(
            mna::build_resistor!(
                ELEM, NODES, {
                    r41: 470e3       => (N042, N044),
                    r42: 1e6         => (N044,),
                    r44: 3.32e3      => (N046, N047),
                    r46: 3.32e3      => (N049, N048),
                    r47: 10e3         => (N050,),
                    r_active: 68e3   => (N066,),

                    r60: 470.0  => (N051, N052),
                    r61: 470.0  => (N054, N055),
                    r62: 470.0  => (N057, N058),
                    r63: 1e3    => (N060, N061),
                    r64: 1e3    => (N063, N064),
                }
            )
        );
    }

    fn update_sample_rate(&mut self, new: f64, old: f64) {
        self.capacitors.update_sample_rate(new, old);
        self.inductors.update_sample_rate(new, old);
    }

    #[inline]
    fn stamp_linear(&self, state: &mut Self::State) {
        state.stamp_voltage_source_a_gnd(N041, 0);

        state.stamp_opamp_vcvs(N044, N046, N046, 1, &self.u1a);
        state.stamp_opamp_vcvs(N047, N048, N049, 2, &self.u1b);

        state.stamp_switch_ideal_gnd(N066, SWITCHES, 0, self.active);

        self.capacitors.stamp(state);
        self.inductors.stamp(state);

        state.stamp_potentiometer(N048, N051, N047, &self.pot80);
        state.stamp_potentiometer(N048, N054, N047, &self.pot240);
        state.stamp_potentiometer(N048, N057, N047, &self.pot750);
        state.stamp_potentiometer(N048, N060, N047, &self.pot2200);
        state.stamp_potentiometer(N048, N063, N047, &self.pot6600);
    }

    #[inline]
    fn stamp_reactive_state(&self, state: &mut Self::State) {
        self.capacitors.stamp_z_state(state);
        self.inductors.stamp_z_state(state);
    }

    fn set_input(&self, state: &mut Self::State, input: f64) {
        state.set_input(0, input);
        // state.set_input(1, 24.0);
    }

    fn stamp_non_linear(&self, state: &mut Self::State) {
        let v_p_1a = state.x[N044];
        let v_n_1a = state.x[N046];

        let op_state_1a = OpAmpState::calc(&self.u1a, v_p_1a, v_n_1a);
        state.stamp_opamp_nl_state(N044, N046, N046, 1, &op_state_1a);

        let v_p_1b = state.x[N047];
        let v_n_1b = state.x[N048];

        let op_state_1b = OpAmpState::calc(&self.u1b, v_p_1b, v_n_1b);
        state.stamp_opamp_nl_state(N047, N048, N049, 2, &op_state_1b);
    }

    #[inline]
    fn process(&mut self, state: &mut Self::State) -> f64 {
        state.solve(self, N044);
        // self.u1a.slew_limit(&mut state.x[N046]);
        // self.u1a.slew_limit(&mut state.x[N049]);

        self.capacitors.update_z_state(state);
        self.inductors.update_z_state(state);

        state.x[N050]
    }
}

#[cfg(test)]
mod peq3 {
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
    fn op_amp() {
        let mut c: Circuit<GraphEq> = Circuit::new(48e3);
        c.model.set_80_hz(DEFAULT_EQ80);
        c.model.set_240_hz(DEFAULT_EQ240);
        c.model.set_750_hz(DEFAULT_EQ750);
        c.model.set_2200_hz(DEFAULT_EQ2200);
        c.model.set_6600_hz(DEFAULT_EQ6600);
        // c.model.set_active(false);

        // for _ in 0..NUM_SAMPLE { c.process(0.0); }
        // #[cfg(feature = "stats")] c.state.stats.reset_stats();

        let input = sine_wave(133.40);
        for i in 0..NUM_SAMPLE {
            // let v_in = 0.0;
            let v_in = input[i];
            let out = c.process(v_in);
            println!(
                "input: {v_in:.2} | output: {out:.2} | v_n044: {:.2} | v_n046: {:.2} ==> v_n047: {:.2} | v_n048: {:.2} | v_n049: {:.2}",
                c.state.x[N044], c.state.x[N046], c.state.x[N047], c.state.x[N048], c.state.x[N049]
            );
        }
        #[cfg(feature = "stats")] c.state.stats.print_stats("post-eq", NUM_SAMPLE as f64);
    }
}
