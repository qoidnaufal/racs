use math::vector::VecF;
use math::matrix::Matrix;
use mna::circuit::*;
use mna::state::*;
use mna::build_resistor;
use components::transistor::*;
use components::linear::*;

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

const N044: usize = 14;
const N045: usize = 15;

const N046: usize = 16;
const N047: usize = 17;
const N048: usize = 18;

const N049: usize = 19;
const N050: usize = 20;
const N052: usize = 21;

const SWITCHES: usize = 1;
const NODES: usize = 22 + SWITCHES;
const VS: usize = 2;
const ELEM: usize = NODES + VS;
const LEN: usize = ELEM * ELEM;

mna::tonestack!(PostEq, GraphEq, NODES, VS);

pub struct GraphEq {
    pub c1: Capacitor,
    pub c2: Capacitor,
    pub c3: Capacitor,
    pub c4: Capacitor,
    pub c5: Capacitor,

    pub pot_80: Potentiometer,
    pub rl_80: FoldedRL,
    pub c_80: Capacitor,

    pub pot240: Potentiometer,
    pub rl240: FoldedRL,
    pub c240: Capacitor,

    pub pot750: Potentiometer,
    pub rl750: FoldedRL,
    pub c750: Capacitor,

    pub pot22k: Potentiometer,
    pub rl22k: FoldedRL,
    pub c22k: Capacitor,

    pub pot66k: Potentiometer,
    pub rl66k: FoldedRL,
    pub c66k: Capacitor,

    q1: Transistor,
    q2: Transistor,
    q3: Transistor,
    q4: Transistor,

    pub active: bool,
    // cached_x: [VecF<ELEM>; 2],
    // cache_index: Option<usize>,
}

const R_POT: f64 = 50e3;
const V_SUPPLY: f64 = 24.0;

impl GraphEq {
    pub fn set_active(&mut self, active: bool) {
        self.active = active
        // if active != self.active {
        //     self.cache_index = Some(self.active as usize);
        //     self.active = active
        // }
    }

    /// val between 0-1
    pub fn set_80_hz(&mut self, val: f64) {
        self.pot_80.update(R_POT, val);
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

    // fn swap_state_if_necessary(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>) {
    //     if let Some(idx) = self.cache_index.take() {
    //         self.cached_x[idx] = mna.x;
    //         mna.x = self.cached_x[1 - idx];
    //     }
    // }
}

pub const DEFAULT_EQ80: f64 = 0.75;
pub const DEFAULT_EQ240: f64 = 0.7;
pub const DEFAULT_EQ750: f64 = 0.208;
pub const DEFAULT_EQ2200: f64 = 0.625;
pub const DEFAULT_EQ6600: f64 = 0.666;

impl Model<NODES, ELEM, LEN> for GraphEq {
    const RESISTORS: Matrix<LEN, ELEM> = build_resistor!(
        ELEM, NODES, {
            r1: 1e6    => (N044,),
            r2: 470e3  => (N044, N051),
            r3: 3.32e3 => (N050, N051),
            r4: 3.32e3 => (N045,),
            r5: 3.32e3 => (N045, N046),
            r6: 22e3   => (N047,),
            r7: 3.32e3 => (N048, N052),
            r8: 3.32e3 => (N052,),
            r9: 68e3   => (N063,),
        }
    );

    fn new(sample_rate: f64) -> Self {
        Self {
            c1: Capacitor::new(0.1e-6, sample_rate),
            c2: Capacitor::new(10e-6, sample_rate),
            c3: Capacitor::new(10e-12, sample_rate),
            c4: Capacitor::new(10e-12, sample_rate),
            c5: Capacitor::new(0.22e-6, sample_rate),

            pot_80: Potentiometer::new(R_POT, 0.5),
            rl_80: FoldedRL::new(470.0, 1.0, sample_rate),
            c_80: Capacitor::new(3.3e-6, sample_rate),

            pot240: Potentiometer::new(R_POT, 0.5),
            rl240: FoldedRL::new(470.0, 0.39, sample_rate),
            c240: Capacitor::new(0.47e-6, sample_rate),

            pot750: Potentiometer::new(R_POT, 0.5),
            rl750: FoldedRL::new(470.0, 0.22, sample_rate),
            c750: Capacitor::new(0.22e-6, sample_rate),

            pot22k: Potentiometer::new(R_POT, 0.5),
            rl22k: FoldedRL::new(1e3, 0.068, sample_rate),
            c22k: Capacitor::new(0.15e-6, sample_rate),

            pot66k: Potentiometer::new(R_POT, 0.5),
            rl66k: FoldedRL::new(1e3, 0.033, sample_rate),
            c66k: Capacitor::new(0.033e-6, sample_rate),

            q1: Transistor::MPSA20,
            q2: Transistor::MPSA20,
            q3: Transistor::MPSA20,
            q4: Transistor::MPSA63,
            active: true,

            // cached_x: [math::vecf!(); 2],
            // cache_index: None,
        }
    }

    fn update_sample_rate(&mut self, new: f64, old: f64) {
        self.c1.update_sample_rate(new, old);
        self.c2.update_sample_rate(new, old);
        self.c3.update_sample_rate(new, old);
        self.c4.update_sample_rate(new, old);
        self.c5.update_sample_rate(new, old);

        self.rl_80.update_sample_rate(new, old);
        self.rl240.update_sample_rate(new, old);
        self.rl750.update_sample_rate(new, old);
        self.rl22k.update_sample_rate(new, old);
        self.rl66k.update_sample_rate(new, old);

        self.c_80.update_sample_rate(new, old);
        self.c240.update_sample_rate(new, old);
        self.c750.update_sample_rate(new, old);
        self.c22k.update_sample_rate(new, old);
        self.c66k.update_sample_rate(new, old);
    }

    fn stamp_linear(&self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        mna.stamp_voltage_source_a_gnd(N043, 0);
        mna.stamp_voltage_source_a_gnd(N050, 1);

        mna.stamp_switch_ideal_gnd(N063, SWITCHES, 0, self.active);

        mna.stamp_capacitor(N043, N044, &self.c1);
        mna.stamp_capacitor_gnd(N051, &self.c2);
        mna.stamp_capacitor(N049, N052, &self.c3);
        mna.stamp_capacitor(N048, N052, &self.c4);
        mna.stamp_capacitor(N052, N053, &self.c5);

        mna.stamp_potentiometer(N048, N054, N046, &self.pot_80);
        mna.stamp_potentiometer(N048, N056, N046, &self.pot240);
        mna.stamp_potentiometer(N048, N058, N046, &self.pot750);
        mna.stamp_potentiometer(N048, N060, N046, &self.pot22k);
        mna.stamp_potentiometer(N048, N062, N046, &self.pot66k);

        mna.stamp_rl(N054, N055, &self.rl_80);
        mna.stamp_rl(N056, N057, &self.rl240);
        mna.stamp_rl(N058, N059, &self.rl750);
        mna.stamp_rl(N060, N061, &self.rl22k);
        mna.stamp_rl(N062, N063, &self.rl66k);

        mna.stamp_capacitor(N055, N064, &self.c_80);
        mna.stamp_capacitor(N057, N064, &self.c240);
        mna.stamp_capacitor(N059, N064, &self.c750);
        mna.stamp_capacitor(N061, N064, &self.c22k);
        mna.stamp_capacitor(N063, N064, &self.c66k);
    }

    fn stamp_dynamic(&self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) {
        mna.set_input(0, v_in);
        mna.set_input(1, V_SUPPLY);

        mna.stamp_capacitor_z_state(N043, N044, &self.c1);
        mna.stamp_capacitor_z_state_gnd(N051, &self.c2);
        mna.stamp_capacitor_z_state(N049, N052, &self.c3);
        mna.stamp_capacitor_z_state(N048, N052, &self.c4);
        mna.stamp_capacitor_z_state(N052, N053, &self.c5);

        mna.stamp_capacitor_z_state(N055, N064, &self.c_80);
        mna.stamp_capacitor_z_state(N057, N064, &self.c240);
        mna.stamp_capacitor_z_state(N059, N064, &self.c750);
        mna.stamp_capacitor_z_state(N061, N064, &self.c22k);
        mna.stamp_capacitor_z_state(N063, N064, &self.c66k);

        mna.stamp_rl_z_state(N054, N055, &self.rl_80);
        mna.stamp_rl_z_state(N056, N057, &self.rl240);
        mna.stamp_rl_z_state(N058, N059, &self.rl750);
        mna.stamp_rl_z_state(N060, N061, &self.rl22k);
        mna.stamp_rl_z_state(N062, N063, &self.rl66k);
    }

    fn stamp_non_linear(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        // b, c, e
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

            let vb = x[nb];
            let vc = x[nc];
            let ve = x[ne];

            let v_be = vb - ve;
            let v_bc = vb - vc;

            let state = devices[i].calc(v_be, v_bc);
            let i_b = state.i_b - state.gbe * v_be - state.gbc * v_bc;
            let i_c = state.i_c - state.gm * v_be - state.go * v_bc;

            mna.stamp_current_source(nb, ne, i_b);
            mna.stamp_current_source(nc, ne, i_c);
            mna.stamp_bjt_conductance(nb, nc, ne, &state);
        }
    }

    fn process(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) -> f64 {
        // self.swap_state_if_necessary(mna);

        // N044 is where non-linear starts for partially factorize the a_linear matrix
        mna.solve(self, v_in, N044);

        mna.update_capacitor_z_state(N043, N044, &mut self.c1);
        mna.update_capacitor_z_state_gnd(N051, &mut self.c2);
        mna.update_capacitor_z_state(N049, N052, &mut self.c3);
        mna.update_capacitor_z_state(N048, N052, &mut self.c4);
        mna.update_capacitor_z_state(N052, N053, &mut self.c5);

        mna.update_capacitor_z_state(N055, N064, &mut self.c_80);
        mna.update_capacitor_z_state(N057, N064, &mut self.c240);
        mna.update_capacitor_z_state(N059, N064, &mut self.c750);
        mna.update_capacitor_z_state(N061, N064, &mut self.c22k);
        mna.update_capacitor_z_state(N063, N064, &mut self.c66k);

        mna.update_rl_z_state(N054, N055, &mut self.rl_80);
        mna.update_rl_z_state(N056, N057, &mut self.rl240);
        mna.update_rl_z_state(N058, N059, &mut self.rl750);
        mna.update_rl_z_state(N060, N061, &mut self.rl22k);
        mna.update_rl_z_state(N062, N063, &mut self.rl66k);

        mna.x[N053]
    }
}

#[cfg(test)]
mod peq1 {
    use super::*;

    const NUM_SAMPLE: usize = 100;

    #[test]
    fn opamp() {
        let mut c = PostEq::new(48e3, 1.0);
        c.model.set_80_hz(DEFAULT_EQ80);
        c.model.set_240_hz(DEFAULT_EQ240);
        c.model.set_750_hz(DEFAULT_EQ750);
        c.model.set_2200_hz(DEFAULT_EQ2200);
        c.model.set_6600_hz(DEFAULT_EQ6600);
        // c.model.set_active(false);

        for _ in 0..NUM_SAMPLE {
            let out = c.process(1.0);
            println!("output: {out}");
        }
        #[cfg(feature = "stats")] c.mna.stats.print_stats("post-eq", NUM_SAMPLE as f64);
    }
}
