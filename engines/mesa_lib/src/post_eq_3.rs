use mna::state2::{LinearState2, MnaCircuit};
use mna::components::linear::*;

mna::build_nodes!(
    NodeId {
        N042, // geq_in + source impedance
        N043, // coupling cap
        N044, // op amp +
        N046, // op amp -
        N047, // op amp out + coupling cap
        N048, // load resistor
        N049, // load resistor

        N051, N052, N053,
        N054, N055, N056,
        N057, N058, N059,
        N060, N061, N062,
        N063, N064, N065,
        N066,

        // N070,
        // N071,
        // N072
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

    pub active: bool,
}

const R_POT: f64 = 50e3;

impl GraphEq {
    pub fn set_active(&mut self, active: bool) {
        self.active = active
    }

    pub fn flat(&mut self) {
        self.pot80.update(R_POT, 0.5);
        self.pot240.update(R_POT, 0.5);
        self.pot750.update(R_POT, 0.5);
        self.pot2200.update(R_POT, 0.5);
        self.pot6600.update(R_POT, 0.5);
    }

    crate::impl_freq!(
        set_80_hz, pot80;
        set_240_hz, pot240;
        set_750_hz, pot750;
        set_2200_hz, pot2200;
        set_6600_hz, pot6600;
    );

    /// no op for now
    pub fn set_presence(&mut self, scale: f64) {
        let _ = scale;
    }
}

pub const DEFAULT_EQ80: f64 = 0.7;
pub const DEFAULT_EQ240: f64 = 0.5;
pub const DEFAULT_EQ750: f64 = 0.208;
pub const DEFAULT_EQ2200: f64 = 0.605;
pub const DEFAULT_EQ6600: f64 = 0.666;

const NODES: usize = NodeId::NODE_COUNT;
const SWITCHES: usize = 1;
const OP_AMP_COUNT: usize = 1;
const EXTRA: usize = SWITCHES + OP_AMP_COUNT + 1;

mna::build_capacitors2!(
    Capacitors, LinearState2<NODES, EXTRA, SWITCHES>, NODES, NODES, {
        c41: 100e-9   => (N043, N044),
        c42: 47e-12   => (N047, N046),
        #[doc = "use 10u for 10k load or 0.22u for 100k load"]
        c47: 220e-9   => (N047, N048),

        c60: 3.3e-6   => (N053, N066),
        c61: 470e-9   => (N056, N066),
        c62: 220e-9   => (N059, N066),
        c63: 150e-9   => (N062, N066),
        c64: 33e-9    => (N065, N066),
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

            active: true,
        }
    }

    fn stamp_linear_components(&self, state: &mut Self::State) {
        self.capacitors.stamp(state);
        self.inductors.stamp(state);
        mna::build_resistor!(
            NODES, NODES, state, {
                r40: 5.6e3      => (N042, N043),
                r41: 1e6        => (N044,),
                r42: 470e3      => (N044,),
                r45: 3.3e3      => (N047, N046),
                r_active: 1e6   => (N066,),
                rload1: 100e3   => (N048, N049),
                rload2: 1e3     => (N049,),

                r60: 470.0      => (N051, N052),
                r61: 470.0      => (N054, N055),
                r62: 470.0      => (N057, N058),
                r63: 1e3        => (N060, N061),
                r64: 1e3        => (N063, N064),
            }
        );
    }

    fn update_sample_rate(&mut self, new: f64, old: f64, state: &mut Self::State) {
        self.capacitors.update_sample_rate(new, old, state);
        self.inductors.update_sample_rate(new, old, state);
    }

    fn register_constant_state(&self, state: &mut Self::State) {
        let mut builder = state.constant_state_builder(0);
        builder
            .set_input_signal(N042 as usize)
            .stamp_op_amp_vcvs(N044 as usize, N046 as usize, N047 as usize);
        builder.finish();
    }

    fn stamp_potentiometers(&self, state: &mut Self::State) {
        state.stamp_potentiometer(N046 as usize, N051 as usize, N044 as usize, &self.pot80);
        state.stamp_potentiometer(N046 as usize, N054 as usize, N044 as usize, &self.pot240);
        state.stamp_potentiometer(N046 as usize, N057 as usize, N044 as usize, &self.pot750);
        state.stamp_potentiometer(N046 as usize, N060 as usize, N044 as usize, &self.pot2200);
        state.stamp_potentiometer(N046 as usize, N063 as usize, N044 as usize, &self.pot6600);
    }

    fn update_switches(&self, state: &mut Self::State) {
        state.update_switch_gnd(N066 as usize, 0, self.active);
    }

    fn stamp_reactive_state(&self, state: &mut Self::State) {
        self.capacitors.stamp_z_state(state);
        self.inductors.stamp_z_state(state);
    }

    fn stamp_non_linear(&self, _state: &mut Self::State) {}

    #[inline]
    fn process(&mut self, state: &mut Self::State) -> f64 {
        state.solve(self);
        self.capacitors.update_z_state(state);
        self.inductors.update_z_state(state);
        state.get_voltage(N049 as usize)
    }
}

#[cfg(test)]
mod peq3 {
    #![allow(unused)]
    use super::*;
    use mna::state2::{Circuit2, MnaState2};

    #[test]
    fn bjt() {
        let mut c: Circuit2<GraphEq> = Circuit2::new(48e3);
        c.model.set_active(false);

        for _ in 0..48000 { c.process(0.0); }
        #[cfg(feature = "stats")] c.state.stats.reset_stats();

        let mut in_min = 1f64;
        let mut in_max = -1f64;

        let mut out_min = 1f64;
        let mut out_max = -1f64;

        const NUM_SAMPLE: usize = 48000;
        const FREQ: f64 = 2.0 * core::f64::consts::PI * 1e3;

        for i in 0..NUM_SAMPLE {
            let t = i as f64 / 48e3;
            let v_in = (FREQ * t).sin() * 40.0;
            let out = c.process(v_in);
            if v_in > in_max { in_max = v_in }
            if v_in < in_min { in_min = v_in }
            if out > out_max { out_max = out }
            if out < out_min { out_min = out }
        }
        #[cfg(feature = "stats")] c.state.print_stats("post-eq", NUM_SAMPLE as f64);
        println!("> in_min: {in_min:.2e}, in_max: {in_max:.2e}");
        println!("> out_min: {out_min:.2e}, out_max: {out_max:.2e}");
    }
}
