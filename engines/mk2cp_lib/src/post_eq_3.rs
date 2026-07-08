use mna::state2::{LinearState2, MnaCircuit};
use mna::components::linear::*;
use mna::components::opamp::OpAmpKind;

mna::build_nodes!(
    NodeId {
        N041,
        // N042,
        N050,

        N051,
        N052,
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

        N044,
        N046,
        N047,
        N048,
        N049,
    }
);

pub struct GraphEq {
    capacitors: Capacitors,
    inductors: Inductors,

    pub pot80: Potentiometer,
    pub pot240: Potentiometer,
    pub pot750: Potentiometer,
    pub pot2200: Potentiometer,
    pub pot6600: Potentiometer,

    u1a: OpAmpKind,
    u1b: OpAmpKind,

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

    pub const fn debug_node() -> usize {
        N044 as usize
    }
}

pub const DEFAULT_EQ80: f64 = 0.7;
pub const DEFAULT_EQ240: f64 = 0.5;
pub const DEFAULT_EQ750: f64 = 0.208;
pub const DEFAULT_EQ2200: f64 = 0.605;
pub const DEFAULT_EQ6600: f64 = 0.666;

const NODES: usize = NodeId::NODE_COUNT;
const SWITCHES: usize = 1;
const OP_AMP_COUNT: usize = 0;
const EXTRA: usize = SWITCHES + OP_AMP_COUNT + 1;

mna::build_capacitors2!(
    Capacitors, LinearState2<NODES, EXTRA, SWITCHES>, NODES, NODES, {
        c41: 0.1e-6   => (N041, N044),
        c47: 10e-6    => (N049, N050), // output cap

        c60: 3.3e-6   => (N053, N066),
        c61: 0.47e-6  => (N056, N066),
        c62: 0.22e-6  => (N059, N066),
        c63: 0.15e-6  => (N062, N066),
        c64: 0.033e-6 => (N065, N066),
    }
);

mna::build_inductors2!(
    Inductors, LinearState2<NODES, EXTRA, SWITCHES>, NODES, NODES, {
        l60: 1.0   => (N052, N053),
        l61: 0.39  => (N055, N056),
        l62: 0.22  => (N058, N059),
        l63: 0.068 => (N061, N062),
        l64: 0.033 => (N064, N065),
    }
);

impl MnaCircuit for GraphEq {
    type State = LinearState2<NODES, EXTRA, SWITCHES>;

    fn new(sample_rate: f64) -> Self {
        Self {
            capacitors: Capacitors::new(sample_rate),
            inductors: Inductors::new(sample_rate),

            pot80: Potentiometer::new(R_POT, DEFAULT_EQ80),
            pot240: Potentiometer::new(R_POT, DEFAULT_EQ240),
            pot750: Potentiometer::new(R_POT, DEFAULT_EQ750),
            pot2200: Potentiometer::new(R_POT, DEFAULT_EQ2200),
            pot6600: Potentiometer::new(R_POT, DEFAULT_EQ6600),

            u1a: OpAmpKind::TL072,
            u1b: OpAmpKind::TL072,

            active: true,
        }
    }

    fn stamp_linear_components(&self, state: &mut Self::State) {
        self.capacitors.stamp(state);
        self.inductors.stamp(state);
        mna::build_resistor!(
            NODES, NODES, state, {
                // r_in0: 470e3     => (N041, N042),
                // r_in0: 4.7e3     => (N042,),
                r41: 1e6         => (N044,),

                r44: 3.32e3      => (N046, N047),
                r45: 68e3        => (N066,),
                r46: 3.32e3      => (N049, N048),
                r_output: 1e6    => (N050,),

                r60: 470.0  => (N051, N052),
                r61: 470.0  => (N054, N055),
                r62: 470.0  => (N057, N058),
                r63: 1e3    => (N060, N061),
                r64: 1e3    => (N063, N064),
            }
        );
    }

    fn update_sample_rate(&mut self, new: f64, old: f64, state: &mut Self::State) {
        self.capacitors.update_sample_rate(new, old, state);
        self.inductors.update_sample_rate(new, old, state);
    }

    fn register_constant_state(&self, state: &mut Self::State) {
        state.constant_state_builder(0)
            .set_input_signal(N041 as usize)
            .stamp_op_amp_vccs(N044 as usize, N046 as usize, N046 as usize, self.u1a)
            .stamp_op_amp_vccs(N047 as usize, N048 as usize, N049 as usize, self.u1b)
            // .stamp_op_amp_vcvs(N044 as usize, N046 as usize, N046 as usize)
            // .stamp_op_amp_vcvs(N047 as usize, N048 as usize, N049 as usize)
            .stamp_switch_incident_gnd(N066 as usize)
            .finish();
    }

    fn stamp_variables(&self, state: &mut Self::State) {
        state.update_switch_gnd(N066 as usize, 0, self.active);

        state.stamp_potentiometer(N048 as usize, N051 as usize, N047 as usize, &self.pot80);
        state.stamp_potentiometer(N048 as usize, N054 as usize, N047 as usize, &self.pot240);
        state.stamp_potentiometer(N048 as usize, N057 as usize, N047 as usize, &self.pot750);
        state.stamp_potentiometer(N048 as usize, N060 as usize, N047 as usize, &self.pot2200);
        state.stamp_potentiometer(N048 as usize, N063 as usize, N047 as usize, &self.pot6600);
    }

    fn stamp_reactive_state(&self, state: &mut Self::State) {
        self.capacitors.stamp_z_state(state);
        self.inductors.stamp_z_state(state);
    }

    fn stamp_non_linear(&self, _state: &mut Self::State) {
        // use mna::components::opamp::OpAmpState;

        // const OP_AMP_NODES: [NodeId; 4] = [N044, N046, N047, N048];
        // let devices = [&self.u1a, &self.u1b];
        // for i in 0..2 {
        //     let n_p = OP_AMP_NODES[i * 2] as usize;
        //     let n_n = OP_AMP_NODES[i * 2 + 1] as usize;
        //     let OpAmpState { v_eq, g } = OpAmpState::calc(devices[i], state.x[n_p], state.x[n_n]);
        //     state.stamp_op_amp_state(n_p, n_n, v_eq, g, i);
        // }
    }

    #[inline]
    fn process(&mut self, state: &mut Self::State) -> f64 {
        state.solve(self);

        self.capacitors.update_z_state(state);
        self.inductors.update_z_state(state);

        state.x[N050 as usize]
    }
}

#[cfg(test)]
mod peq3 {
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
    fn op_amp() {
        let mut c: Circuit2<GraphEq> = Circuit2::new(48e3);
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
                c.state.x[N044 as usize],
                c.state.x[N046 as usize],
                c.state.x[N047 as usize],
                c.state.x[N048 as usize],
                c.state.x[N049 as usize]
            );
        }
        #[cfg(feature = "stats")] c.state.stats.print_stats("post-eq", NUM_SAMPLE as f64);
    }
}
