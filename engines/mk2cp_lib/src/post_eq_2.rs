use math::vector::VecF;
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

// math::create_vec!(CapZState => [f64; 7]);
// math::create_vec!(IndZState => [f64; 5]);
mna::tonestack!(PostEq, GraphEq, NODES, VS);

pub struct GraphEq {
    pub r41: Resistor,
    pub r42: Resistor,
    pub r43: Resistor,
    pub r45: Resistor,
    pub r46: Resistor,

    pub c41: Capacitor,
    pub c46: Capacitor,

    // pub rtop_80hz: Resistor,
    // pub rbot_80hz: Resistor,
    // pub r60: Resistor,
    // pub l60: Inductor,
    pub pot80: Potentiometer2,
    pub rl60: RInductor,
    pub c60: Capacitor,

    // pub rtop_240hz: Resistor,
    // pub rbot_240hz: Resistor,
    // pub r61: f64,
    // pub l61: f64,
    pub pot240: Potentiometer2,
    pub rl61: RInductor,
    pub c61: Capacitor,

    // pub rtop_750hz: Resistor,
    // pub rbot_750hz: Resistor,
    // pub r62: f64,
    // pub l62: f64,
    pub pot750: Potentiometer2,
    pub rl62: RInductor,
    pub c62: Capacitor,

    // pub rtop_2200hz: Resistor,
    // pub rbot_2200hz: Resistor,
    // pub r63: f64,
    // pub l63: f64,
    pub pot2200: Potentiometer2,
    pub rl63: RInductor,
    pub c63: Capacitor,

    // pub rtop_6600hz: Resistor,
    // pub rbot_6600hz: Resistor,
    // pub r64: f64,
    // pub l64: f64,
    pub pot6600: Potentiometer2,
    pub rl64: RInductor,
    pub c64: Capacitor,

    // pub cap_z_state: CapZState,
    // pub ind_z_state: IndZState,

    u1a: OpAmp,
    u1b: OpAmp,

    pub active: bool,
}

const R_POT: f64 = 50e3;

impl GraphEq {
    #[inline(always)]
    pub fn set_active(&mut self, active: bool) {
        if self.active != active {
            self.active = active
        }
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_80_hz(&mut self, scale: f64) {
        self.pot80.update(R_POT, scale);
        // self.rtop_80hz = (R_POT * (1.0 - val)).max(1e-3);
        // self.rbot_80hz = (R_POT * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_240_hz(&mut self, scale: f64) {
        self.pot240.update(R_POT, scale);
        // self.rtop_240hz = (R_POT * (1.0 - val)).max(1e-3);
        // self.rbot_240hz = (R_POT * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_750_hz(&mut self, scale: f64) {
        self.pot750.update(R_POT, scale);
        // self.rtop_750hz = (R_POT * (1.0 - val)).max(1e-3);
        // self.rbot_750hz = (R_POT * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_2200_hz(&mut self, scale: f64) {
        self.pot2200.update(R_POT, scale);
        // self.rtop_2200hz = (R_POT * (1.0 - val)).max(1e-3);
        // self.rbot_2200hz = (R_POT * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_6600_hz(&mut self, scale: f64) {
        self.pot6600.update(R_POT, scale);
        // self.rtop_6600hz = (R_POT * (1.0 - val)).max(1e-3);
        // self.rbot_6600hz = (R_POT * val).max(1e-3);
    }
}

pub const DEFAULT_EQ80: f64 = 0.7;
pub const DEFAULT_EQ240: f64 = 0.5;
pub const DEFAULT_EQ750: f64 = 0.208;
pub const DEFAULT_EQ2200: f64 = 0.605;
pub const DEFAULT_EQ6600: f64 = 0.666;

impl Circuit<NODES, ELEM, LEN> for GraphEq {
    const INIT: Self = Self {
        r41: Resistor::new(1e6),
        r42: Resistor::new(3.32e3),
        r43: Resistor::new(47e3),
        r45: Resistor::new(3.32e3),
        r46: Resistor::new(100e3),

        c41: Capacitor::new(0.1e-6),
        c46: Capacitor::new(10e-6),

        // rtop_80hz: R_POT * (1.0 - DEFAULT_EQ80),
        // rbot_80hz: R_POT * DEFAULT_EQ80,
        pot80: Potentiometer2::new(R_POT, DEFAULT_EQ80),
        rl60: RInductor::new(470.0, 1.0),
        // r60: 470.0,
        // l60: 1.0,
        c60: Capacitor::new(3.3e-6),

        // rtop_240hz: R_POT * (1.0 - DEFAULT_EQ240),
        // rbot_240hz: R_POT * DEFAULT_EQ240,
        pot240: Potentiometer2::new(R_POT, DEFAULT_EQ240),
        rl61: RInductor::new(470.0, 0.39),
        // r61: 470.0,
        // l61: 0.39,
        c61: Capacitor::new(0.47e-6),

        // rtop_750hz: R_POT * (1.0 - DEFAULT_EQ750),
        // rbot_750hz: R_POT * DEFAULT_EQ750,
        pot750: Potentiometer2::new(R_POT, DEFAULT_EQ750),
        rl62: RInductor::new(470.0, 0.22),
        // r62: 470.0,
        // l62: 0.22,
        c62: Capacitor::new(0.22e-6),

        // rtop_2200hz: R_POT * (1.0 - DEFAULT_EQ2200),
        // rbot_2200hz: R_POT * DEFAULT_EQ2200,
        pot2200: Potentiometer2::new(R_POT, DEFAULT_EQ2200),
        rl63: RInductor::new(1e3, 0.068),
        // r63: 1e3,
        // l63: 0.068,
        c63: Capacitor::new(0.15e-6),

        // rtop_6600hz: R_POT * (1.0 - DEFAULT_EQ6600),
        // rbot_6600hz: R_POT * DEFAULT_EQ6600,
        pot6600: Potentiometer2::new(R_POT, DEFAULT_EQ6600),
        rl64: RInductor::new(1e3, 0.033),
        // r64: 1e3,
        // l64: 0.033,
        c64: Capacitor::new(0.033e-6),

        // cap_z_state: vecf!(),
        // ind_z_state: vecf!(),

        u1a: OpAmp::OPA2134,
        u1b: OpAmp::OPA2134,
        active: true,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        mna.stamp_voltage_source_a_gnd(N042, 0);

        mna.stamp_opamp_non_ideal(N044, N046, N046, 1, self.u1a.a_ol, self.u1a.r_out);
        mna.stamp_opamp_non_ideal(N047, N048, N049, 2, self.u1b.a_ol, self.u1b.r_out);

        mna.stamp_switch_ideal_gnd(N066, SWITCHES, 0, self.active);

        mna.stamp_resistor_gnd(N044, &self.r41);
        mna.stamp_resistor(N046, N047, &self.r42);
        mna.stamp_resistor_gnd(N066, &self.r43);
        mna.stamp_resistor(N049, N048, &self.r45);
        mna.stamp_resistor_gnd(N050, &self.r46);

        mna.stamp_capacitor(N042, N044, &self.c41);
        mna.stamp_capacitor(N049, N050, &self.c46);

        // mna.stamp_resistor(N048, N051, self.rtop_80hz);
        // mna.stamp_resistor(N051, N047, self.rbot_80hz);
        mna.stamp_potentiometer2(N048, N051, N047, &self.pot80);
        mna.stamp_rl(N051, N053, &self.rl60);
        mna.stamp_capacitor(N053, N066, &self.c60);

        // mna.stamp_resistor(N048, N054, self.rtop_240hz);
        // mna.stamp_resistor(N054, N047, self.rbot_240hz);
        mna.stamp_potentiometer2(N048, N054, N047, &self.pot240);
        mna.stamp_rl(N054, N056, &self.rl61);
        mna.stamp_capacitor(N056, N066, &self.c61);

        // mna.stamp_resistor(N048, N057, self.rtop_750hz);
        // mna.stamp_resistor(N057, N047, self.rbot_750hz);
        mna.stamp_potentiometer2(N048, N057, N047, &self.pot750);
        mna.stamp_rl(N057, N059, &self.rl62);
        mna.stamp_capacitor(N059, N066, &self.c62);

        // mna.stamp_resistor(N048, N060, self.rtop_2200hz);
        // mna.stamp_resistor(N060, N047, self.rbot_2200hz);
        mna.stamp_potentiometer2(N048, N060, N047, &self.pot2200);
        mna.stamp_rl(N060, N062, &self.rl63);
        mna.stamp_capacitor(N062, N066, &self.c63);

        // mna.stamp_resistor(N048, N063, self.rtop_6600hz);
        // mna.stamp_resistor(N063, N047, self.rbot_6600hz);
        mna.stamp_potentiometer2(N048, N063, N047, &self.pot6600);
        mna.stamp_rl(N063, N065, &self.rl64);
        mna.stamp_capacitor(N065, N066, &self.c64);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);

        mna.stamp_capacitor_z_state(N042, N044, &self.c41); // C41
        mna.stamp_capacitor_z_state(N049, N050, &self.c46); // C46

        mna.stamp_capacitor_z_state(N053, N066, &self.c60); // C60
        mna.stamp_capacitor_z_state(N056, N066, &self.c61); // C61
        mna.stamp_capacitor_z_state(N059, N066, &self.c62); // C62
        mna.stamp_capacitor_z_state(N062, N066, &self.c63); // C63
        mna.stamp_capacitor_z_state(N065, N066, &self.c64); // C64

        mna.stamp_rl_z_state(N051, N053, &self.rl60); // RL60
        mna.stamp_rl_z_state(N054, N056, &self.rl61); // RL61
        mna.stamp_rl_z_state(N057, N059, &self.rl62); // RL62
        mna.stamp_rl_z_state(N060, N062, &self.rl63); // RL63
        mna.stamp_rl_z_state(N063, N065, &self.rl64); // RL64
    }

    #[inline(always)]
    fn stamp_non_linear(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let out_nodes = [N046, N049];

        for &node in &out_nodes {
            let v = x[node];
            let (i, g) = calc_i_g(v);
            let i_norton = i - g * v;

            mna.stamp_current_source_gnd(node, i_norton);
            mna.stamp_conductance_gnd(node, g);
        }
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) -> f64 {
        mna.solve(self, v_in, N044);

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
mod post_eq2_test {
    use super::*;

    #[test]
    fn opamp() {
        let mut c = PostEq::new();
        c.circuit.set_active(false);

        let inputs = [-1.0, 0.0, 1.0];
        let mut outputs = [0.0, 0.0, 0.0];
        for i in 0..3 {
            outputs[i] = c.process(inputs[i]);
        }
        #[cfg(feature = "stats")] c.mna.print_stats("post-eq", 3.0);
        println!("{inputs:?} => {outputs:?}");
        println!("N046: {:.2}", c.mna.x[N046]);
        println!("N066: {:.2}", c.mna.x[N066]);
        println!("N047: {:.2}", c.mna.x[N047]);
        println!("N048: {:.2}", c.mna.x[N048]);
        println!("{:?}", c.mna.a.matrix);
    }
}
