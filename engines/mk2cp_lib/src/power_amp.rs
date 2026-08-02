#![allow(unused)]

use mna::state2::{NonLinearState2, MnaCircuit};
use mna::components::linear::VariResistor;
use mna::components::triode::*;

mna::build_nodes!(
    NodeId {
        N000,
        N001,
        N002,
        N003,
        N004,
        N005,
        N006,
        N007,
        N008,
        N009,
        N010,
        N011,
        N012,
        N013,
        N014,
        N015,
        N016,
        N017,
        N018,
        N019,
        N020,
        N021,
        N022,
        N023,
        N024,
        N025,
        N026,
        N027,
        N028,
    }
);

const NODES: usize = NodeId::NODE_COUNT;
const NUM_NL: usize = 6 * 2;
const SWITCHES: usize = 1;
const VS: usize = 5;
const ELEM: usize = NODES + SWITCHES + VS;

mna::build_capacitors2!(
    Capacitors, <PowerAmp as MnaCircuit>::State, ELEM, NODES, {
        c1: 0.1e-6    => (N000, N001),
        c2: 0.1e-6    => (N002, N012),
        c3: 250e-12   => (N002, N004),
        c4: 0.1e-6    => (N004, N014),
        c5: 0.1e-6    => (N003, N007),
        c6: 5e-9      => (N007, N009),
        c7: 0.047e-6  => (N008,),
    }
);

pub struct PowerAmp {
    capacitors: Capacitors,
    pressence: VariResistor,
    simul_class: bool,

    v5a: TriodeModel,
    v5b: TriodeModel,
}

impl MnaCircuit for PowerAmp {
    type State = NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL>;

    fn new(sample_rate: f64) -> Self {
        todo!()
    }

    fn update_sample_rate(&mut self, new: f64, old: f64, state: &mut Self::State) {
        todo!()
    }

    fn stamp_linear_components(&self, state: &mut Self::State) {
        mna::build_resistor!(
            ELEM, NODES, state, {}
        );
    }

    fn register_constant_state(&self, state: &mut Self::State) {
        todo!()
    }

    fn stamp_potentiometers(&self, state: &mut Self::State) {
        todo!()
    }

    fn update_switches(&self, state: &mut Self::State) {
        todo!()
    }

    fn stamp_reactive_state(&self, state: &mut Self::State) {
        todo!()
    }

    fn stamp_non_linear(&self, state: &mut Self::State) {
        todo!()
    }

    fn process(&mut self, state: &mut Self::State) -> f64 {
        todo!()
    }
}
