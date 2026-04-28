use math::vector::VecF;
use math::vecf;
use mna::circuit::*;
use mna::state::*;
use mna::solver::StampMode;
use components::opamp::*;

const N052: usize = 0;
const N053: usize = 1;
const N054: usize = 2;
const N055: usize = 3;
const N056: usize = 4;
const N057: usize = 5;
const N058: usize = 6;
const N059: usize = 7;
const N060: usize = 8;
const N061: usize = 9;
const N062: usize = 10;
const N063: usize = 11;
const N064: usize = 12;

const N065: usize = 13;
const N066: usize = 14;
const N067: usize = 15;
const N068: usize = 16;
const N069: usize = 17;
const N070: usize = 18;

const NODES: usize = 19;
const VS: usize = 1;
const ELEM: usize = NODES + VS;
const LEN: usize = ELEM * ELEM;

math::create_vec!(CapZState => [f64; 7]);
math::create_vec!(IndZState => [f64; 5]);
mna::tonestack!(PostEq, GraphEq, NODES, VS);

pub struct GraphEq {
    pub r41: f64,
    pub r42: f64,
    pub r43: f64,
    pub r44: f64,
    pub r45: f64,
    pub r46: f64,
    pub r47: f64,

    pub c41: f64,
    pub c46: f64,

    pub rtop_80hz: f64,
    pub rbot_80hz: f64,
    pub r50: f64,
    pub c50: f64,
    pub l50: f64,

    pub rtop_240hz: f64,
    pub rbot_240hz: f64,
    pub r51: f64,
    pub l51: f64,
    pub c51: f64,

    pub rtop_750hz: f64,
    pub rbot_750hz: f64,
    pub r52: f64,
    pub l52: f64,
    pub c52: f64,

    pub rtop_2200hz: f64,
    pub rbot_2200hz: f64,
    pub r53: f64,
    pub l53: f64,
    pub c53: f64,

    pub rtop_6600hz: f64,
    pub rbot_6600hz: f64,
    pub r54: f64,
    pub l54: f64,
    pub c54: f64,

    pub cap_z_state: CapZState,
    pub ind_z_state: IndZState,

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
    pub fn set_80_hz(&mut self, val: f64) {
        // let val = val * val;
        // let val = val.min(0.9);
        self.rtop_80hz = (R_POT * (1.0 - val)).max(1e-3);
        self.rbot_80hz = (R_POT * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_240_hz(&mut self, val: f64) {
        // let val = val * val;
        // let val = val.min(0.9);
        self.rtop_240hz = (R_POT * (1.0 - val)).max(1e-3);
        self.rbot_240hz = (R_POT * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_750_hz(&mut self, val: f64) {
        // let val = val * val;
        // let val = val.min(0.9);
        self.rtop_750hz = (R_POT * (1.0 - val)).max(1e-3);
        self.rbot_750hz = (R_POT * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_2200_hz(&mut self, val: f64) {
        // let val = val * val;
        // let val = val.min(0.9);
        self.rtop_2200hz = (R_POT * (1.0 - val)).max(1e-3);
        self.rbot_2200hz = (R_POT * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_6600_hz(&mut self, val: f64) {
        // let val = val * val;
        // let val = val.min(0.9);
        self.rtop_6600hz = (R_POT * (1.0 - val)).max(1e-3);
        self.rbot_6600hz = (R_POT * val).max(1e-3);
    }
}

pub const DEFAULT_EQ80: f64 = 0.7;
pub const DEFAULT_EQ240: f64 = 0.5;
pub const DEFAULT_EQ750: f64 = 0.208;
pub const DEFAULT_EQ2200: f64 = 0.605;
pub const DEFAULT_EQ6600: f64 = 0.666;

impl Circuit<NODES, ELEM, LEN> for GraphEq {
    const INIT: Self = Self {
        r41: 1e6,
        r42: 3.32e3,
        r43: 47e3,
        r44: 100e3,
        r45: 10e3,
        r46: 100e3,
        r47: 4.7e3,

        c41: 0.1e-6,
        c46: 10e-6,

        rtop_80hz: R_POT * (1.0 - DEFAULT_EQ80),
        rbot_80hz: R_POT * DEFAULT_EQ80,
        r50: 470.0,
        l50: 1.0,
        c50: 3.3e-6,

        rtop_240hz: R_POT * (1.0 - DEFAULT_EQ240),
        rbot_240hz: R_POT * DEFAULT_EQ240,
        r51: 470.0,
        l51: 0.39,
        c51: 0.47e-6,

        rtop_750hz: R_POT * (1.0 - DEFAULT_EQ750),
        rbot_750hz: R_POT * DEFAULT_EQ750,
        r52: 470.0,
        l52: 0.22,
        c52: 0.22e-6,

        rtop_2200hz: R_POT * (1.0 - DEFAULT_EQ2200),
        rbot_2200hz: R_POT * DEFAULT_EQ2200,
        r53: 1e3,
        l53: 0.068,
        c53: 0.15e-6,

        rtop_6600hz: R_POT * (1.0 - DEFAULT_EQ6600),
        rbot_6600hz: R_POT * DEFAULT_EQ6600,
        r54: 1e3,
        l54: 0.033,
        c54: 0.033e-6,

        cap_z_state: vecf!(),
        ind_z_state: vecf!(),

        u1a: OpAmp::OPA2134,
        u1b: OpAmp::OPA2134,
        active: true,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        mna.stamp_voltage_source_a_gnd(N052, 0);

        // mna.stamp_opamp_non_ideal(N065, N066, N067, 1, self.u1a.a_ol, self.u1a.r_out);
        // mna.stamp_opamp_non_ideal(N068, N069, N070, 2, self.u1b.a_ol, self.u1b.r_out);

        mna.stamp_opamp_vccs(N065, N066, N067, self.u1a.a_ol, self.u1a.r_out);
        mna.stamp_opamp_vccs(N068, N069, N070, self.u1b.a_ol, self.u1b.r_out);
        mna.stamp_resistor(N065, N066, self.u1a.r_in);
        mna.stamp_resistor(N068, N069, self.u1b.r_in);

        mna.stamp_switch_gnd(N063, self.active);

        mna.stamp_resistor_gnd(N065, self.r41);
        mna.stamp_resistor(N067, N066, self.r42);
        mna.stamp_resistor_gnd(N063, self.r43);
        mna.stamp_resistor_gnd(N068, self.r44);
        mna.stamp_resistor(N070, N069, self.r45);
        mna.stamp_resistor_gnd(N064, self.r46);
        mna.stamp_resistor(N067, N069, self.r47);

        mna.stamp_capacitor(N052, N065, self.c41);
        mna.stamp_capacitor(N070, N064, self.c46);

        mna.stamp_resistor(N053, N069, self.rtop_80hz);
        mna.stamp_resistor(N070, N053, self.rbot_80hz);
        mna.stamp_rl(N053, N054, self.r50, self.l50);
        mna.stamp_capacitor(N054, N063, self.c50);

        mna.stamp_resistor(N055, N069, self.rtop_240hz);
        mna.stamp_resistor(N070, N055, self.rbot_240hz);
        mna.stamp_rl(N055, N056, self.r51, self.l51);
        mna.stamp_capacitor(N056, N063, self.c51);

        mna.stamp_resistor(N057, N069, self.rtop_750hz);
        mna.stamp_resistor(N070, N057, self.rbot_750hz);
        mna.stamp_rl(N057, N058, self.r52, self.l52);
        mna.stamp_capacitor(N058, N063, self.c52);

        mna.stamp_resistor(N059, N069, self.rtop_2200hz);
        mna.stamp_resistor(N070, N059, self.rbot_2200hz);
        mna.stamp_rl(N059, N060, self.r53, self.l53);
        mna.stamp_capacitor(N060, N063, self.c53);

        mna.stamp_resistor(N061, N069, self.rtop_6600hz);
        mna.stamp_resistor(N070, N061, self.rbot_6600hz);
        mna.stamp_rl(N061, N062, self.r54, self.l54);
        mna.stamp_capacitor(N062, N063, self.c54);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);

        mna.stamp_capacitor_z_state(N052, N065, self.cap_z_state[0]); // C41
        mna.stamp_capacitor_z_state(N070, N064, self.cap_z_state[1]); // C46

        mna.stamp_capacitor_z_state(N054, N063, self.cap_z_state[2]); // C50
        mna.stamp_capacitor_z_state(N056, N063, self.cap_z_state[3]); // C51
        mna.stamp_capacitor_z_state(N058, N063, self.cap_z_state[4]); // C52
        mna.stamp_capacitor_z_state(N060, N063, self.cap_z_state[5]); // C53
        mna.stamp_capacitor_z_state(N062, N063, self.cap_z_state[6]); // C54

        mna.stamp_inductor_z_state(N053, N054, self.ind_z_state[0]); // RL50
        mna.stamp_inductor_z_state(N055, N056, self.ind_z_state[1]); // RL51
        mna.stamp_inductor_z_state(N057, N058, self.ind_z_state[2]); // RL52
        mna.stamp_inductor_z_state(N059, N060, self.ind_z_state[3]); // RL53
        mna.stamp_inductor_z_state(N061, N062, self.ind_z_state[4]); // RL54
    }

    #[inline(always)]
    fn stamp_non_linear(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>, mode: StampMode) {
        let out_nodes = [N067, N070];

        let v_max = 12.0; 
        let v_min = -12.0;
        let g_clamp = 0.007;

        for &node in &out_nodes {
            let v = x[node];
            let i = soft_clamp_i(v, v_min, v_max, g_clamp);
            let g = soft_clamp_g(v, v_min, v_max, g_clamp);
            let i_norton = i - g * v;

            mna.stamp_current_source_gnd(node, i_norton);
            if let StampMode::AB(update) = mode {
                mna.stamp_conductance_gnd(node, g, update);
            }
        }
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) -> f64 {
        mna.solve(self, v_in, N064);

        mna.update_capacitor_z_state(mna.x[N052], mna.x[N065], self.c41, &mut self.cap_z_state[0]);
        mna.update_capacitor_z_state(mna.x[N070], mna.x[N064], self.c46, &mut self.cap_z_state[1]);

        mna.update_capacitor_z_state(mna.x[N054], mna.x[N063], self.c50, &mut self.cap_z_state[2]);
        mna.update_capacitor_z_state(mna.x[N056], mna.x[N063], self.c51, &mut self.cap_z_state[3]);
        mna.update_capacitor_z_state(mna.x[N058], mna.x[N063], self.c52, &mut self.cap_z_state[4]);
        mna.update_capacitor_z_state(mna.x[N060], mna.x[N063], self.c53, &mut self.cap_z_state[5]);
        mna.update_capacitor_z_state(mna.x[N062], mna.x[N063], self.c54, &mut self.cap_z_state[6]);

        mna.update_r_inductor_z_state(mna.x[N053], mna.x[N054], self.r50, self.l50, &mut self.ind_z_state[0]);
        mna.update_r_inductor_z_state(mna.x[N055], mna.x[N056], self.r51, self.l51, &mut self.ind_z_state[1]);
        mna.update_r_inductor_z_state(mna.x[N057], mna.x[N058], self.r52, self.l52, &mut self.ind_z_state[2]);
        mna.update_r_inductor_z_state(mna.x[N059], mna.x[N060], self.r53, self.l53, &mut self.ind_z_state[3]);
        mna.update_r_inductor_z_state(mna.x[N061], mna.x[N062], self.r54, self.l54, &mut self.ind_z_state[4]);

        mna.x[N064]
    }
}

const K_KNEE: f64 = 0.5;
const LIMIT: f64 = 20.0;

#[inline(always)]
fn soft_clamp_i(v: f64, v_min: f64, v_max: f64, g_clamp: f64) -> f64 {
    let hi_arg = softplus((v - v_max) / K_KNEE);
    let lo_arg = softplus(-(v - v_min) / K_KNEE);
    let i_hi = K_KNEE * hi_arg;
    let i_lo = K_KNEE * lo_arg;
    (i_hi - i_lo) * g_clamp
}

#[inline(always)]
fn soft_clamp_g(v: f64, v_min: f64, v_max: f64, g_clamp: f64) -> f64 {
    let g_hi = 1.0 / (1.0 + (-(v - v_max) / K_KNEE).exp());
    let g_lo = 1.0 / (1.0 + ((v - v_min) / K_KNEE).exp());
    (g_hi + g_lo) * g_clamp
}

#[inline(always)]
fn softplus(x: f64) -> f64 {
    if x > LIMIT {
        x
    } else if x < -LIMIT {
        0.0
    } else {
        x.exp().ln_1p()
    }
}

#[cfg(test)]
mod post_eq2_test {
    use super::*;

    #[test]
    fn opamp() {
        let mut c = PostEq::new();
        // c.circuit.set_80_hz(0.5);
        // c.circuit.set_240_hz(0.5);
        // c.circuit.set_750_hz(0.5);
        // c.circuit.set_2200_hz(0.5);
        // c.circuit.set_6600_hz(0.5);
        // c.circuit.set_active(false);

        let inputs = [-1.0, 0.0, 1.0];
        let mut outputs = [0.0, 0.0, 0.0];
        for i in 0..3 {
            outputs[i] = c.process(inputs[i]);
        }
        #[cfg(feature = "stats")] c.mna.print_stats("post-eq", 3.0);
        println!("{inputs:?} => {outputs:?}");
    }
}
