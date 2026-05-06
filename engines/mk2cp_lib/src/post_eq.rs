use math::vector::VecF;
use math::vecf;
use mna::circuit::*;
use mna::state::*;
use components::opamp::*;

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
const N067: usize = 13;
const N068: usize = 14;

const N044: usize = 15;
const N045: usize = 16;
const N046: usize = 17;
const N047: usize = 18;
const N048: usize = 19;
const N049: usize = 20;

const SWITCHES: usize = 2;
const NODES: usize = 21 + SWITCHES;
const VS: usize = 3;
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
    // pub r45: f64,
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
    cached_x: [VecF<ELEM>; 2],
    cache_index: Option<usize>,
}

const R_POT: f64 = 50e3;

impl GraphEq {
    pub fn set_active(&mut self, active: bool) {
        if active != self.active {
            self.cache_index = Some(self.active as usize);
            self.active = active
        }
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_80_hz(&mut self, val: f64) {
        self.rtop_80hz = (R_POT * (1.0 - val)).max(1e-2);
        self.rbot_80hz = (R_POT * val).max(1e-2);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_240_hz(&mut self, val: f64) {
        self.rtop_240hz = (R_POT * (1.0 - val)).max(1e-2);
        self.rbot_240hz = (R_POT * val).max(1e-2);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_750_hz(&mut self, val: f64) {
        self.rtop_750hz = (R_POT * (1.0 - val)).max(1e-2);
        self.rbot_750hz = (R_POT * val).max(1e-2);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_2200_hz(&mut self, val: f64) {
        self.rtop_2200hz = (R_POT * (1.0 - val)).max(1e-2);
        self.rbot_2200hz = (R_POT * val).max(1e-2);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_6600_hz(&mut self, val: f64) {
        self.rtop_6600hz = (R_POT * (1.0 - val)).max(1e-2);
        self.rbot_6600hz = (R_POT * val).max(1e-2);
    }

    #[inline(always)]
    fn swap_state_if_necessary(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        if let Some(idx) = self.cache_index.take() {
            let stored = &mut self.cached_x[idx];
            *stored = mna.x;
            mna.x = self.cached_x[1 - idx];
        }
    }
}

// pub const DEFAULT_EQ80: f64 = 0.5;
// pub const DEFAULT_EQ240: f64 = 0.5;
// pub const DEFAULT_EQ750: f64 = 0.5;
// pub const DEFAULT_EQ2200: f64 = 0.5;
// pub const DEFAULT_EQ6600: f64 = 0.5;

pub const DEFAULT_EQ80: f64 = 0.75;
pub const DEFAULT_EQ240: f64 = 0.7;
pub const DEFAULT_EQ750: f64 = 0.208;
pub const DEFAULT_EQ2200: f64 = 0.625;
pub const DEFAULT_EQ6600: f64 = 0.666;

impl Circuit<NODES, ELEM, LEN> for GraphEq {
    const INIT: Self = Self {
        r41: 1e6,
        r42: 3.3e3,
        r43: 3.3e3,
        r44: 100e3,
        // r45: 100e3,
        r46: 3.3e3,
        r47: 3.3e3,

        c41: 0.1e-6,
        c46: 10e-6,

        rtop_80hz: R_POT * 0.5,
        rbot_80hz: R_POT * 0.5,
        r50: 470.0,
        l50: 1.0,
        c50: 3.3e-6,

        rtop_240hz: R_POT * 0.5,
        rbot_240hz: R_POT * 0.5,
        r51: 470.0,
        l51: 0.39,
        c51: 0.47e-6,

        rtop_750hz: R_POT * 0.5,
        rbot_750hz: R_POT * 0.5,
        r52: 470.0,
        l52: 0.22,
        c52: 0.22e-6,

        rtop_2200hz: R_POT * 0.5,
        rbot_2200hz: R_POT * 0.5,
        r53: 1e3,
        l53: 0.068,
        c53: 0.15e-6,

        rtop_6600hz: R_POT * 0.5,
        rbot_6600hz: R_POT * 0.5,
        r54: 1e3,
        l54: 0.033,
        c54: 0.033e-6,

        cap_z_state: vecf!(),
        ind_z_state: vecf!(),
        u1a: OpAmp::OPA2134,
        u1b: OpAmp::OPA2134,
        active: true,

        cached_x: [vecf!(); 2],
        cache_index: None,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        mna.stamp_voltage_source_a_gnd(N042, 0);

        mna.stamp_opamp_non_ideal(N044, N045, N046, 1, self.u1a.a_ol, self.u1a.r_out);
        mna.stamp_opamp_non_ideal(N048, N047, N049, 2, self.u1b.a_ol, self.u1b.r_out);

        mna.stamp_switch_ideal(N046, N068, SWITCHES, 0, self.active);
        mna.stamp_switch_ideal(N067, N049, SWITCHES, 1, self.active);

        mna.stamp_resistor_gnd(N044, self.r41);
        mna.stamp_resistor(N045, N046, self.r42);
        mna.stamp_resistor(N046, N047, self.r43);
        mna.stamp_resistor_gnd(N048, self.r44);
        // mna.stamp_resistor_gnd(N050, self.r45);
        mna.stamp_resistor(N047, N049, self.r46);
        mna.stamp_resistor(N068, N066, self.r47);

        mna.stamp_capacitor(N042, N044, self.c41);
        mna.stamp_capacitor(N049, N050, self.c46);

        mna.stamp_resistor(N066, N051, self.rtop_80hz);
        mna.stamp_resistor(N051, N067, self.rbot_80hz);
        mna.stamp_rl(N051, N053, self.r50, self.l50);
        mna.stamp_capacitor(N053, N047, self.c50);
        // mna.stamp_capacitor(N053, N047, self.c50);

        mna.stamp_resistor(N066, N054, self.rtop_240hz);
        mna.stamp_resistor(N054, N067, self.rbot_240hz);
        mna.stamp_rl(N054, N056, self.r51, self.l51);
        mna.stamp_capacitor(N056, N047, self.c51);

        mna.stamp_resistor(N066, N057, self.rtop_750hz);
        mna.stamp_resistor(N057, N067, self.rbot_750hz);
        mna.stamp_rl(N057, N059, self.r52, self.l52);
        mna.stamp_capacitor(N059, N047, self.c52);

        mna.stamp_resistor(N066, N060, self.rtop_2200hz);
        mna.stamp_resistor(N060, N067, self.rbot_2200hz);
        mna.stamp_rl(N060, N062, self.r53, self.l53);
        mna.stamp_capacitor(N062, N047, self.c53);

        mna.stamp_resistor(N066, N063, self.rtop_6600hz);
        mna.stamp_resistor(N063, N067, self.rbot_6600hz);
        mna.stamp_rl(N063, N065, self.r54, self.l54);
        mna.stamp_capacitor(N065, N047, self.c54);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);

        mna.stamp_capacitor_z_state(N042, N044, self.cap_z_state[0]); // C41
        mna.stamp_capacitor_z_state(N049, N050, self.cap_z_state[1]); // C46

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
    fn stamp_non_linear_b(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let out_nodes = [N046, N049];

        let v_max = 12.0; 
        let v_min = -12.0;
        let g_clamp = 0.007;

        for &node in &out_nodes {
            let v = x[node];
            let i = soft_clamp_i(v, v_min, v_max, g_clamp);
            let g = soft_clamp_g(v, v_min, v_max, g_clamp);
            let i_norton = i - g * v;

            mna.stamp_current_source_gnd(node, i_norton);
        }
    }

    #[inline(always)]
    fn stamp_non_linear_ab(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let out_nodes = [N046, N049];

        let v_max = 12.0; 
        let v_min = -12.0;
        let g_clamp = 0.007;

        for &node in &out_nodes {
            let v = x[node];
            let i = soft_clamp_i(v, v_min, v_max, g_clamp);
            let g = soft_clamp_g(v, v_min, v_max, g_clamp);
            let i_norton = i - g * v;

            mna.stamp_current_source_gnd(node, i_norton);
            mna.stamp_conductance_gnd(node, g);
        }
    }

    #[inline(always)]
    fn stamp_non_linear_with_lu(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let out_nodes = [N046, N049];

        let v_max = 12.0; 
        let v_min = -12.0;
        let g_clamp = 0.007;

        for &node in &out_nodes {
            let v = x[node];
            let i = soft_clamp_i(v, v_min, v_max, g_clamp);
            let g = soft_clamp_g(v, v_min, v_max, g_clamp);
            let i_norton = i - g * v;

            mna.stamp_current_source_gnd(node, i_norton);
            mna.stamp_conductance_with_lu_gnd(node, g);
        }
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) -> f64 {
        self.swap_state_if_necessary(mna);

        mna.solve(self, v_in, N044);

        mna.update_capacitor_z_state(mna.x[N042], mna.x[N044], self.c41, &mut self.cap_z_state[0]);
        mna.update_capacitor_z_state(mna.x[N049], mna.x[N050], self.c46, &mut self.cap_z_state[1]);

        if self.active {
            mna.update_capacitor_z_state(mna.x[N053], mna.x[N047], self.c50, &mut self.cap_z_state[2]);
            mna.update_capacitor_z_state(mna.x[N056], mna.x[N047], self.c51, &mut self.cap_z_state[3]);
            mna.update_capacitor_z_state(mna.x[N059], mna.x[N047], self.c52, &mut self.cap_z_state[4]);
            mna.update_capacitor_z_state(mna.x[N062], mna.x[N047], self.c53, &mut self.cap_z_state[5]);
            mna.update_capacitor_z_state(mna.x[N065], mna.x[N047], self.c54, &mut self.cap_z_state[6]);

            mna.update_r_inductor_z_state(mna.x[N051], mna.x[N053], self.r50, self.l50, &mut self.ind_z_state[0]);
            mna.update_r_inductor_z_state(mna.x[N054], mna.x[N056], self.r51, self.l51, &mut self.ind_z_state[1]);
            mna.update_r_inductor_z_state(mna.x[N057], mna.x[N059], self.r52, self.l52, &mut self.ind_z_state[2]);
            mna.update_r_inductor_z_state(mna.x[N060], mna.x[N062], self.r53, self.l53, &mut self.ind_z_state[3]);
            mna.update_r_inductor_z_state(mna.x[N063], mna.x[N065], self.r54, self.l54, &mut self.ind_z_state[4]);
        }

        mna.x[N050]
    }
}

#[cfg(test)]
mod post_eq_test {
    use super::*;

    #[test]
    fn opamp() {
        let mut c = PostEq::new();
        c.circuit.set_80_hz(DEFAULT_EQ80);
        c.circuit.set_240_hz(DEFAULT_EQ240);
        c.circuit.set_750_hz(DEFAULT_EQ750);
        c.circuit.set_2200_hz(DEFAULT_EQ2200);
        c.circuit.set_6600_hz(DEFAULT_EQ6600);
        // c.circuit.set_active(false);

        let inputs = [-100.0, 0.0, 100.0];
        let mut outputs = [0.0, 0.0, 0.0];
        for i in 0..3 {
            outputs[i] = c.process(inputs[i]);
        }
        #[cfg(feature = "stats")] c.mna.print_stats("post-eq", 3.0);
        println!("{inputs:?} => {outputs:?}");
        println!("N046: {:.2}", c.mna.x[N046]);
        println!("N066: {:.2}", c.mna.x[N066]);
        println!("N067: {:.2}", c.mna.x[N067]);
        println!("N049: {:.2}", c.mna.x[N049]);
    }
}
