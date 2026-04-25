use math::vector::VecF;
use math::vecf;
use mna::circuit::*;
use mna::state::*;
use components::opamp::*;

const NO42: usize = 0;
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

const N044: usize = 12;
const N045: usize = 13;
const N046: usize = 14;
const N047: usize = 15;
const N048: usize = 16;
const N049: usize = 17;

const NODES: usize = 18;
const VS: usize = 3;
const ELEM: usize = NODES + VS;
const LEN: usize = ELEM * ELEM;

math::create_vec!(CapZState => [f64; 7]);
math::create_vec!(IndZState => [f64; 5]);
mna::tonestack!(PostEq, GraphEq, NODES, VS);

pub struct GraphEq {
    // --- resitors from op-amp section ---
    pub r41: f64,
    pub r42: f64,
    pub r43: f64,
    pub r44: f64,
    pub r45: f64,
    pub r46: f64,

    // --- resitors from eq section ---
    pub r50: f64,
    pub r51: f64,
    pub r52: f64,
    pub r53: f64,
    pub r54: f64,

    pub rtop_80hz: f64,
    pub rbot_80hz: f64,

    pub rtop_240hz: f64,
    pub rbot_240hz: f64,

    pub rtop_750hz: f64,
    pub rbot_750hz: f64,

    pub rtop_2200hz: f64,
    pub rbot_2200hz: f64,

    pub rtop_6600hz: f64,
    pub rbot_6600hz: f64,

    // --- capacitors from op-amp section ---
    pub c41: f64,
    pub c42: f64,

    // --- capacitors from eq section ---
    pub c50: f64,
    pub c51: f64,
    pub c52: f64,
    pub c53: f64,
    pub c54: f64,

    // --- inductors from eq section --- 
    pub l50: f64,
    pub l51: f64,
    pub l52: f64,
    pub l53: f64,
    pub l54: f64,

    // --- z-state ---
    pub cap_z_state: CapZState,
    pub ind_z_state: IndZState,

    u1a: OpAmpModel,
    u1b: OpAmpModel,

    pub active: bool,

    // v_int_u1a_prev: f64,
    // v_int_u1b_prev: f64,
}

const R_POT: f64 = 50e3;

impl GraphEq {
    pub fn set_active(&mut self, active: bool) {
        self.active = active
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_80_hz(&mut self, val: f64) {
        let val = val * val;
        let val = val.min(0.9);
        self.rtop_80hz = (R_POT * (1.0 - val)).max(1e-3);
        self.rbot_80hz = (R_POT * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_240_hz(&mut self, val: f64) {
        let val = val * val;
        let val = val.min(0.9);
        self.rtop_240hz = (R_POT * (1.0 - val)).max(1e-3);
        self.rbot_240hz = (R_POT * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_750_hz(&mut self, val: f64) {
        let val = val * val;
        let val = val.min(0.9);
        self.rtop_750hz = (R_POT * (1.0 - val)).max(1e-3);
        self.rbot_750hz = (R_POT * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_2200_hz(&mut self, val: f64) {
        let val = val * val;
        let val = val.min(0.9);
        self.rtop_2200hz = (R_POT * (1.0 - val)).max(1e-3);
        self.rbot_2200hz = (R_POT * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_6600_hz(&mut self, val: f64) {
        let val = val * val;
        let val = val.min(0.9);
        self.rtop_6600hz = (R_POT * (1.0 - val)).max(1e-3);
        self.rbot_6600hz = (R_POT * val).max(1e-3);
    }
}

pub const DEFAULT_EQ80: f64 = 0.75;
pub const DEFAULT_EQ240: f64 = 0.7;
pub const DEFAULT_EQ750: f64 = 0.208;
pub const DEFAULT_EQ2200: f64 = 0.625;
pub const DEFAULT_EQ6600: f64 = 0.666;

impl Circuit<NODES, ELEM, LEN> for GraphEq {
    const INIT: Self = Self {
        r41: 1e6,
        r42: 3.32e3,
        r43: 3.32e3,
        r44: 100e3,
        r45: 100e3,
        r46: 3.32e3,
        r50: 470.0,
        r51: 470.0,
        r52: 470.0,
        r53: 1e3,
        r54: 1e3,
        rtop_80hz: R_POT * (1.0 - (DEFAULT_EQ80 * DEFAULT_EQ80)),
        rbot_80hz: R_POT * (DEFAULT_EQ80 * DEFAULT_EQ80),
        rtop_240hz: R_POT * (1.0 - (DEFAULT_EQ240 * DEFAULT_EQ240)),
        rbot_240hz: R_POT * (DEFAULT_EQ240 * DEFAULT_EQ240),
        rtop_750hz: R_POT * (1.0 - (DEFAULT_EQ750 * DEFAULT_EQ750)),
        rbot_750hz: R_POT * (DEFAULT_EQ750 * DEFAULT_EQ750),
        rtop_2200hz: R_POT * (1.0 - (DEFAULT_EQ2200 * DEFAULT_EQ2200)),
        rbot_2200hz: R_POT * (DEFAULT_EQ2200 * DEFAULT_EQ2200),
        rtop_6600hz: R_POT * (1.0 - (DEFAULT_EQ6600 * DEFAULT_EQ6600)),
        rbot_6600hz: R_POT * (DEFAULT_EQ6600 * DEFAULT_EQ6600),
        c41: 1e-6,
        c42: 10e-6,
        c50: 3.3e-6,
        c51: 0.47e-6,
        c52: 0.22e-6,
        c53: 0.15e-6,
        c54: 0.033e-6,
        l50: 1.0,
        l51: 0.39,
        l52: 0.22,
        l53: 0.068,
        l54: 0.033,
        cap_z_state: vecf!(),
        ind_z_state: vecf!(),
        u1a: OpAmpModel::OPA2134,
        u1b: OpAmpModel::OPA2134,
        active: true,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        mna.stamp_voltage_source_a(NO42, GND, 0);

        let u1a = self.u1a.params();
        let u1b = self.u1b.params();
        mna.stamp_opamp_non_ideal(N044, N045, N046, 1, u1a.open_loop_gain, u1a.r_out);
        mna.stamp_opamp_non_ideal(N048, N047, N049, 2, u1b.open_loop_gain, u1b.r_out);

        // --- resistors from op-amp sections ---
        mna.stamp_resistor(N044, GND,  self.r41);
        mna.stamp_resistor(N045, N046, self.r42);
        mna.stamp_resistor(N046, N047, self.r43);
        mna.stamp_resistor(N048, GND,  self.r44);
        mna.stamp_resistor(N050, GND,  self.r45);
        mna.stamp_resistor(N047, N049, self.r46);

        // --- capacitors from op-amp sections ---
        mna.stamp_capacitor(NO42, N044, self.c41);
        mna.stamp_capacitor(N049, N050, self.c42);

        // --- potentiometers: rtop ---
        mna.stamp_resistor(N051, N046, self.rtop_80hz);
        mna.stamp_resistor(N054, N046, self.rtop_240hz);
        mna.stamp_resistor(N057, N046, self.rtop_750hz);
        mna.stamp_resistor(N060, N046, self.rtop_2200hz);
        mna.stamp_resistor(N063, N046, self.rtop_6600hz);

        // --- potentiometers: rbot ---
        mna.stamp_resistor(N051, N049, self.rbot_80hz);
        mna.stamp_resistor(N054, N049, self.rbot_240hz);
        mna.stamp_resistor(N057, N049, self.rbot_750hz);
        mna.stamp_resistor(N060, N049, self.rbot_2200hz);
        mna.stamp_resistor(N063, N049, self.rbot_6600hz);

        // --- capacitors from eq-sections ---
        mna.stamp_capacitor(N053, N047, self.c50);
        mna.stamp_capacitor(N056, N047, self.c51);
        mna.stamp_capacitor(N059, N047, self.c52);
        mna.stamp_capacitor(N062, N047, self.c53);
        mna.stamp_capacitor(N065, N047, self.c54);

        mna.stamp_lossy_inductor(N051, N053, self.r50, self.l50);
        mna.stamp_lossy_inductor(N054, N056, self.r51, self.l51);
        mna.stamp_lossy_inductor(N057, N059, self.r52, self.l52);
        mna.stamp_lossy_inductor(N060, N062, self.r53, self.l53);
        mna.stamp_lossy_inductor(N063, N065, self.r54, self.l54);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);

        mna.stamp_capacitor_z_state(NO42, N044, self.cap_z_state[0]); // C41
        mna.stamp_capacitor_z_state(N049, N050, self.cap_z_state[1]); // C42

        mna.stamp_capacitor_z_state(N053, N047, self.cap_z_state[2]); // C50
        mna.stamp_capacitor_z_state(N056, N047, self.cap_z_state[3]); // C51
        mna.stamp_capacitor_z_state(N059, N047, self.cap_z_state[4]); // C52
        mna.stamp_capacitor_z_state(N062, N047, self.cap_z_state[5]); // C53
        mna.stamp_capacitor_z_state(N065, N047, self.cap_z_state[6]); // C54

        mna.stamp_inductor_z_state(N051, N053, self.ind_z_state[0]); // RL50
        mna.stamp_inductor_z_state(N054, N056, self.ind_z_state[1]); // RL51
        mna.stamp_inductor_z_state(N057, N059, self.ind_z_state[2]); // RL52
        mna.stamp_inductor_z_state(N060, N062, self.ind_z_state[3]); // RL53
        mna.stamp_inductor_z_state(N063, N065, self.ind_z_state[4]); // RL54
    }

    #[inline(always)]
    fn stamp_non_linear(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>, mode: StampMode) {
        let opamp_outputs = [N046, N049];

        let v_max = 22.5; 
        let v_min = 1.5;
        let g_clamp = 0.007;

        for &node in &opamp_outputs {
            let v = x[node];
            let i = soft_clamp_i(v, v_min, v_max, g_clamp);
            let g = soft_clamp_g(v, v_min, v_max, g_clamp);
            let i_norton = i - g * v;

            mna.stamp_current_source(node, GND, i_norton);
            if let StampMode::AB(update) = mode {
                mna.stamp_conductance(
                    node,
                    GND,
                    g,
                    update
                );
            }
        }
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) -> f64 {
        if !self.active { return v_in }

        mna.solve(self, v_in, N065);

        mna.update_capacitor_z_state(mna.x[NO42], mna.x[N044], self.c41, &mut self.cap_z_state[0]);
        mna.update_capacitor_z_state(mna.x[N049], mna.x[N050], self.c42, &mut self.cap_z_state[1]);

        mna.update_capacitor_z_state(mna.x[N053], mna.x[N047], self.c50, &mut self.cap_z_state[2]);
        mna.update_capacitor_z_state(mna.x[N056], mna.x[N047], self.c51, &mut self.cap_z_state[3]);
        mna.update_capacitor_z_state(mna.x[N059], mna.x[N047], self.c52, &mut self.cap_z_state[4]);
        mna.update_capacitor_z_state(mna.x[N062], mna.x[N047], self.c53, &mut self.cap_z_state[5]);
        mna.update_capacitor_z_state(mna.x[N065], mna.x[N047], self.c54, &mut self.cap_z_state[6]);

        mna.update_lossy_inductor_z_state(mna.x[N051], mna.x[N053], self.r50, self.l50, &mut self.ind_z_state[0]);
        mna.update_lossy_inductor_z_state(mna.x[N054], mna.x[N056], self.r51, self.l51, &mut self.ind_z_state[1]);
        mna.update_lossy_inductor_z_state(mna.x[N057], mna.x[N059], self.r52, self.l52, &mut self.ind_z_state[2]);
        mna.update_lossy_inductor_z_state(mna.x[N060], mna.x[N062], self.r53, self.l53, &mut self.ind_z_state[3]);
        mna.update_lossy_inductor_z_state(mna.x[N063], mna.x[N065], self.r54, self.l54, &mut self.ind_z_state[4]);

        mna.x[N050]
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
mod post_eq_test {
    use super::*;

    #[test]
    fn opamp() {
        let mut c = PostEq::new();
        let inputs = [-1.0, 0.0, 1.0];
        let mut outputs = [0.0, 0.0, 0.0];
        for i in 0..3 {
            outputs[i] = c.process(inputs[i]);
        }
        #[cfg(feature = "stats")] c.mna.print_stats("post-eq", 3.0);
        println!("{inputs:?} => {outputs:?}");
    }
}
