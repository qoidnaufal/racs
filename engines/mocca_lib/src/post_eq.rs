use math::vector::VecF;
use math::matrix::Matrix;
use mna::circuit::*;
use mna::state::*;
use components::opamp::*;
use components::linear::*;

const N042: usize = 0;
const N050: usize = 1;
const N051: usize = 2;
const N053: usize = 3;
const N054: usize = 4;
const N056: usize = 5;
const N057: usize = 6;
const N059: usize = 7;
const N060: usize = 8;
const N062: usize = 9;
const N063: usize = 10;
const N065: usize = 11;
const N066: usize = 12;

const N044: usize = 13;
const N046: usize = 14;
const N047: usize = 15;
const N048: usize = 16;
const N049: usize = 17;

const SWITCHES: usize = 1;
const NODES: usize = 18 + SWITCHES;
const VS: usize = 3;
const ELEM: usize = NODES + VS;
const LEN: usize = ELEM * ELEM;

mna::tonestack!(PostEq, GraphEq, NODES, VS);

pub struct GraphEq {
    pub c41: Capacitor,
    pub c46: Capacitor,

    pub pot80: Potentiometer,
    pub rl60: FoldedRL,
    pub c60: Capacitor,

    pub pot240: Potentiometer,
    pub rl61: FoldedRL,
    pub c61: Capacitor,

    pub pot750: Potentiometer,
    pub rl62: FoldedRL,
    pub c62: Capacitor,

    pub pot2200: Potentiometer,
    pub rl63: FoldedRL,
    pub c63: Capacitor,

    pub pot6600: Potentiometer,
    pub rl64: FoldedRL,
    pub c64: Capacitor,

    u1a: OpAmp,
    u1b: OpAmp,

    pub active: bool,
}

const R_POT: f64 = 50e3;

impl GraphEq {
    pub fn set_active(&mut self, active: bool) {
        self.active = active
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
            r43: 47e3   => (N066,),
            r45: 3.32e3 => (N049, N048),
            r46: 100e3  => (N050,),
        }
    );

    fn new(sample_rate: f64) -> Self {
        Self {
            c41: Capacitor::new(0.1e-6, sample_rate),
            c46: Capacitor::new(10e-6, sample_rate),

            pot80: Potentiometer::new(R_POT, DEFAULT_EQ80),
            rl60: FoldedRL::new(470.0, 1.0, sample_rate),
            c60: Capacitor::new(3.3e-6, sample_rate),

            pot240: Potentiometer::new(R_POT, DEFAULT_EQ240),
            rl61: FoldedRL::new(470.0, 0.39, sample_rate),
            c61: Capacitor::new(0.47e-6, sample_rate),

            pot750: Potentiometer::new(R_POT, DEFAULT_EQ750),
            rl62: FoldedRL::new(470.0, 0.22, sample_rate),
            c62: Capacitor::new(0.22e-6, sample_rate),

            pot2200: Potentiometer::new(R_POT, DEFAULT_EQ2200),
            rl63: FoldedRL::new(1e3, 0.068, sample_rate),
            c63: Capacitor::new(0.15e-6, sample_rate),

            pot6600: Potentiometer::new(R_POT, DEFAULT_EQ6600),
            rl64: FoldedRL::new(1e3, 0.033, sample_rate),
            c64: Capacitor::new(0.033e-6, sample_rate),

            u1a: OpAmp::opa2134(sample_rate),
            u1b: OpAmp::opa2134(sample_rate),
            active: true,
        }
    }

    fn update_sample_rate(&mut self, new: f64, old: f64) {
        self.c41.update_sample_rate(new, old);
        self.c46.update_sample_rate(new, old);

        self.c60.update_sample_rate(new, old);
        self.c61.update_sample_rate(new, old);
        self.c62.update_sample_rate(new, old);
        self.c63.update_sample_rate(new, old);
        self.c64.update_sample_rate(new, old);

        self.rl60.update_sample_rate(new, old);
        self.rl61.update_sample_rate(new, old);
        self.rl62.update_sample_rate(new, old);
        self.rl63.update_sample_rate(new, old);
        self.rl64.update_sample_rate(new, old);

        self.u1a.update_sample_rate(new);
        self.u1b.update_sample_rate(new);
    }

    fn stamp_linear(&self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        mna.stamp_voltage_source_a_gnd(N042, 0);

        mna.stamp_opamp_vcvs(N044, N046, N046, 1, &self.u1a);
        mna.stamp_opamp_vcvs(N047, N048, N049, 2, &self.u1b);

        mna.stamp_switch_ideal_gnd(N066, SWITCHES, 0, self.active);

        mna.stamp_capacitor(N042, N044, &self.c41);
        mna.stamp_capacitor(N049, N050, &self.c46);

        mna.stamp_potentiometer(N048, N051, N047, &self.pot80);
        mna.stamp_rl(N051, N053, &self.rl60);
        mna.stamp_capacitor(N053, N066, &self.c60);

        mna.stamp_potentiometer(N048, N054, N047, &self.pot240);
        mna.stamp_rl(N054, N056, &self.rl61);
        mna.stamp_capacitor(N056, N066, &self.c61);

        mna.stamp_potentiometer(N048, N057, N047, &self.pot750);
        mna.stamp_rl(N057, N059, &self.rl62);
        mna.stamp_capacitor(N059, N066, &self.c62);

        mna.stamp_potentiometer(N048, N060, N047, &self.pot2200);
        mna.stamp_rl(N060, N062, &self.rl63);
        mna.stamp_capacitor(N062, N066, &self.c63);

        mna.stamp_potentiometer(N048, N063, N047, &self.pot6600);
        mna.stamp_rl(N063, N065, &self.rl64);
        mna.stamp_capacitor(N065, N066, &self.c64);
    }

    fn stamp_dynamic(&self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) {
        mna.set_input(0, v_in);

        mna.stamp_capacitor_z_state(N042, N044, &self.c41);
        mna.stamp_capacitor_z_state(N049, N050, &self.c46);

        mna.stamp_capacitor_z_state(N053, N066, &self.c60);
        mna.stamp_capacitor_z_state(N056, N066, &self.c61);
        mna.stamp_capacitor_z_state(N059, N066, &self.c62);
        mna.stamp_capacitor_z_state(N062, N066, &self.c63);
        mna.stamp_capacitor_z_state(N065, N066, &self.c64);

        mna.stamp_rl_z_state(N051, N053, &self.rl60);
        mna.stamp_rl_z_state(N054, N056, &self.rl61);
        mna.stamp_rl_z_state(N057, N059, &self.rl62);
        mna.stamp_rl_z_state(N060, N062, &self.rl63);
        mna.stamp_rl_z_state(N063, N065, &self.rl64);
    }

    fn stamp_non_linear(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let nodes = [N046, N049];
        let devices = [&self.u1a, &self.u1b];

        for n in 0..2 {
            let node = nodes[n];
            let v = x[node];
            let (i, g) = devices[n].calc_i_g(v, 12.0, -12.0);
            let i_norton = i - g * v;

            mna.stamp_current_source_gnd(node, i_norton);
            mna.stamp_conductance_gnd(node, g);
        }
    }

    fn process(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) -> f64 {
        mna.solve_linear(self, v_in);
        // mna.x[N046] = self.u1a.update_v_out(mna.x[N044], mna.x[N046], 12.0, -12.0);
        // mna.x[N049] = self.u1b.update_v_out(mna.x[N047], mna.x[N048], 12.0, -12.0);
        // mna.solve(self, v_in, N044);

        // self.u1a.update_v_out(mna.x[N044], mna.x[N046], 12.0, -12.0);
        // self.u1b.update_v_out(mna.x[N047], mna.x[N048], 12.0, -12.0);

        mna.update_capacitor_z_state(N042, N044, &mut self.c41);
        mna.update_capacitor_z_state(N049, N050, &mut self.c46);

        mna.update_capacitor_z_state(N053, N066, &mut self.c60);
        mna.update_capacitor_z_state(N056, N066, &mut self.c61);
        mna.update_capacitor_z_state(N059, N066, &mut self.c62);
        mna.update_capacitor_z_state(N062, N066, &mut self.c63);
        mna.update_capacitor_z_state(N065, N066, &mut self.c64);

        mna.update_rl_z_state(N051, N053, &mut self.rl60);
        mna.update_rl_z_state(N054, N056, &mut self.rl61);
        mna.update_rl_z_state(N057, N059, &mut self.rl62);
        mna.update_rl_z_state(N060, N062, &mut self.rl63);
        mna.update_rl_z_state(N063, N065, &mut self.rl64);

        mna.x[N050]
    }
}

#[cfg(test)]
mod peq1 {
    use super::*;

    #[test]
    fn opamp() {
        let mut c = PostEq::new(48e3, 1.0);
        c.model.set_80_hz(DEFAULT_EQ80);
        c.model.set_240_hz(DEFAULT_EQ240);
        c.model.set_750_hz(DEFAULT_EQ750);
        c.model.set_2200_hz(DEFAULT_EQ2200);
        c.model.set_6600_hz(DEFAULT_EQ6600);
        // c.model.set_active(false);

        const NUM_SAMPLE: usize = 100;
        for _ in 0..NUM_SAMPLE {
            let output = c.process(1.0);
            println!("output: {output}");
        }
        #[cfg(feature = "stats")] c.mna.stats.print_stats("post-eq", NUM_SAMPLE as f64);
    }
}
