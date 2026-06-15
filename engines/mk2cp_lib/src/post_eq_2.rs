use math::vector::VecF;
use math::matrix::Matrix;
use mna::circuit::*;
use mna::state::*;
use components::opamp::*;
use components::linear::*;

const N042: usize = 0;
const N050: usize = 1;

const N051: usize = 2;
const N052: usize = 3;
const N053: usize = 4;
const N054: usize = 5;
const N055: usize = 6;
const N056: usize = 7;
const N057: usize = 8;
const N058: usize = 9;
const N059: usize = 10;
const N060: usize = 11;
const N061: usize = 12;
const N062: usize = 13;
const N063: usize = 14;
const N064: usize = 15;
const N065: usize = 16;
const N066: usize = 17;

const N044: usize = 18;
const N046: usize = 19;
const N047: usize = 20;
const N048: usize = 21;
const N049: usize = 22;

const SWITCHES: usize = 1;
const NODES: usize = 23 + SWITCHES;
const VS: usize = 1;
const ELEM: usize = NODES + VS;
const LEN: usize = ELEM * ELEM;

mna::tonestack!(PostEq, GraphEq, NODES, VS);

pub struct GraphEq {
    pub c41: Capacitor,
    pub c46: Capacitor,

    pub pot80: Potentiometer,
    pub l60: Inductor,
    // pub rl60: FoldedRL,
    pub c60: Capacitor,

    pub pot240: Potentiometer,
    pub l61: Inductor,
    // pub rl61: FoldedRL,
    pub c61: Capacitor,

    pub pot750: Potentiometer,
    pub l62: Inductor,
    // pub rl62: FoldedRL,
    pub c62: Capacitor,

    pub pot2200: Potentiometer,
    pub l63: Inductor,
    // pub rl63: FoldedRL,
    pub c63: Capacitor,

    pub pot6600: Potentiometer,
    pub l64: Inductor,
    // pub rl64: FoldedRL,
    pub c64: Capacitor,

    u1a: OpAmp,
    u2a: OpAmp,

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

impl Model<NODES, ELEM, LEN> for GraphEq {
    const RESISTORS: Matrix<LEN, ELEM> = mna::build_resistor!(
        ELEM, NODES, {
            r41: 1e6    => (N044,),
            r42: 3.32e3 => (N046, N047),
            r43: 68e3   => (N066,),         // 47e3 / 68e3
            r44: 3.32e3 => (N048, N049),
            // r46: 100e3  => (N050,),

            r60: 470.0  => (N051, N052),
            r61: 470.0  => (N054, N055),
            r62: 470.0  => (N057, N058),
            r63: 1e3    => (N060, N061),
            r64: 1e3    => (N063, N064),
        }
    );

    fn new(sample_rate: f64) -> Self {
        Self {
            c41: Capacitor::new(0.1e-6, sample_rate),
            c46: Capacitor::new(0.22e-6, sample_rate), // 0.22 / 10e-6 on mark iv

            pot80: Potentiometer::new(R_POT, DEFAULT_EQ80),
            l60: Inductor::new(1.0, sample_rate),
            // rl60: FoldedRL::new(470.0, 1.0, sample_rate),
            c60: Capacitor::new(3.3e-6, sample_rate),

            pot240: Potentiometer::new(R_POT, DEFAULT_EQ240),
            l61: Inductor::new(0.39, sample_rate),
            // rl61: FoldedRL::new(470.0, 0.39, sample_rate),
            c61: Capacitor::new(0.47e-6, sample_rate),

            pot750: Potentiometer::new(R_POT, DEFAULT_EQ750),
            l62: Inductor::new(0.22, sample_rate),
            // rl62: FoldedRL::new(470.0, 0.22, sample_rate),
            c62: Capacitor::new(0.22e-6, sample_rate),

            pot2200: Potentiometer::new(R_POT, DEFAULT_EQ2200),
            l63: Inductor::new(0.068, sample_rate),
            // rl63: FoldedRL::new(1e3, 0.068, sample_rate),
            c63: Capacitor::new(0.15e-6, sample_rate),

            pot6600: Potentiometer::new(R_POT, DEFAULT_EQ6600),
            l64: Inductor::new(0.033, sample_rate),
            // rl64: FoldedRL::new(1e3, 0.033, sample_rate),
            c64: Capacitor::new(0.033e-6, sample_rate),

            u1a: OpAmp::tl072(sample_rate),
            u2a: OpAmp::tl072(sample_rate),

            active: true,
        }
    }

    fn update_sample_rate(&mut self, new: f64, old: f64) {
        self.c41.update_sample_rate(new, old);
        self.c46.update_sample_rate(new, old);

        self.l60.update_sample_rate(new, old);
        self.l61.update_sample_rate(new, old);
        self.l62.update_sample_rate(new, old);
        self.l63.update_sample_rate(new, old);
        self.l64.update_sample_rate(new, old);

        self.c60.update_sample_rate(new, old);
        self.c61.update_sample_rate(new, old);
        self.c61.update_sample_rate(new, old);
        self.c61.update_sample_rate(new, old);
        self.c64.update_sample_rate(new, old);

        self.u1a.update_sample_rate(new);
        self.u2a.update_sample_rate(new);
    }

    #[inline]
    fn stamp_linear(&self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        mna.stamp_voltage_source_a_gnd(N042, 0);

        mna.stamp_opamp_vccs(N044, N046, N046, &self.u1a);
        mna.stamp_opamp_vccs(N047, N048, N049, &self.u2a);

        mna.stamp_switch_ideal_gnd(N066, SWITCHES, 0, self.active);

        mna.stamp_capacitor(N042, N044, &self.c41);
        mna.stamp_capacitor(N049, N050, &self.c46);

        mna.stamp_potentiometer(N048, N051, N047, &self.pot80);
        mna.stamp_potentiometer(N048, N054, N047, &self.pot240);
        mna.stamp_potentiometer(N048, N057, N047, &self.pot750);
        mna.stamp_potentiometer(N048, N060, N047, &self.pot2200);
        mna.stamp_potentiometer(N048, N063, N047, &self.pot6600);

        mna.stamp_inductor(N052, N053, &self.l60);
        mna.stamp_inductor(N055, N056, &self.l61);
        mna.stamp_inductor(N058, N059, &self.l62);
        mna.stamp_inductor(N061, N062, &self.l63);
        mna.stamp_inductor(N064, N065, &self.l64);

        mna.stamp_capacitor(N053, N066, &self.c60);
        mna.stamp_capacitor(N056, N066, &self.c61);
        mna.stamp_capacitor(N059, N066, &self.c62);
        mna.stamp_capacitor(N062, N066, &self.c63);
        mna.stamp_capacitor(N065, N066, &self.c64);
    }

    #[inline]
    fn stamp_dynamic(&self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) {
        mna.set_input(0, v_in);

        mna.stamp_capacitor_z_state(N042, N044, &self.c41);
        mna.stamp_capacitor_z_state(N049, N050, &self.c46);

        mna.stamp_inductor_z_state(N052, N053, &self.l60);
        mna.stamp_inductor_z_state(N055, N056, &self.l61);
        mna.stamp_inductor_z_state(N058, N059, &self.l62);
        mna.stamp_inductor_z_state(N061, N062, &self.l63);
        mna.stamp_inductor_z_state(N064, N065, &self.l64);

        mna.stamp_capacitor_z_state(N053, N066, &self.c60);
        mna.stamp_capacitor_z_state(N056, N066, &self.c61);
        mna.stamp_capacitor_z_state(N059, N066, &self.c62);
        mna.stamp_capacitor_z_state(N062, N066, &self.c63);
        mna.stamp_capacitor_z_state(N065, N066, &self.c64);
    }

    #[inline]
    fn stamp_non_linear(&self, _x: &VecF<ELEM>, _mna: &mut MnaState<NODES, ELEM, LEN>) {
        // const VCC: f64 = 12.0;
        // const VEE: f64 = -VCC;

        // let nodes = [N046, N049];
        // let devices = [&self.u1a, &self.u1b];

        // for n in 0..2 {
        //     let node = nodes[n];
        //     let v = _x[node];
        //     let (i, g) = devices[n].calc_i_g(v, VCC, VEE);
        //     let i_norton = i - g * v;

        //     _mna.stamp_current_source_gnd(node, i_norton);
        //     _mna.stamp_conductance_gnd(node, g);
        // }
        // _mna.stamp_opamp_vccs(N044, N046, N046, &self.u1a);
        // _mna.stamp_opamp_vccs(N047, N048, N049, &self.u1b);
    }

    #[inline]
    fn process(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) -> f64 {
        mna.solve_linear(self, v_in);
        // mna.solve(self, v_in, N044);

        // const VCC: f64 = 12.0;
        // const VEE: f64 = -VCC;
        // self.u1a.update_v_out(mna.x[N044], 0.0, VCC, VEE);
        // self.u1b.update_v_out(mna.x[N047], mna.x[N048], VCC, VEE);

        mna.update_capacitor_z_state(N042, N044, &mut self.c41);
        mna.update_capacitor_z_state(N049, N050, &mut self.c46);

        mna.update_inductor_z_state(N052, N053, &mut self.l60);
        mna.update_inductor_z_state(N055, N056, &mut self.l61);
        mna.update_inductor_z_state(N058, N059, &mut self.l62);
        mna.update_inductor_z_state(N061, N062, &mut self.l63);
        mna.update_inductor_z_state(N064, N065, &mut self.l64);

        mna.update_capacitor_z_state(N053, N066, &mut self.c60);
        mna.update_capacitor_z_state(N056, N066, &mut self.c61);
        mna.update_capacitor_z_state(N059, N066, &mut self.c62);
        mna.update_capacitor_z_state(N062, N066, &mut self.c63);
        mna.update_capacitor_z_state(N065, N066, &mut self.c64);

        mna.x[N050]
    }
}

#[cfg(test)]
mod peq2 {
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
        c.model.set_active(false);

        for _ in 0..NUM_SAMPLE {
            let out = c.process(1.0);
            println!("output: {out}");
        }
        #[cfg(feature = "stats")] c.mna.stats.print_stats("post-eq", NUM_SAMPLE as f64);
    }
}
