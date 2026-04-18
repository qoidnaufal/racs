use math::vector::VecF;
use math::vecf;
use mna::block::*;
use mna::state::*;

use crate::Sample;

const V_N014 : usize = 0;
const NODE_02: usize = 1;
const NODE_03: usize = 2;
const NODE_04: usize = 3;
const NODE_05: usize = 4;
const NODE_06: usize = 5;
const NODE_07: usize = 6;
const NODE_08: usize = 7;
const NODE_09: usize = 8;
const NODE_10: usize = 9;
const NODE_11: usize = 10;
const NODE_12: usize = 11;
const NODE_13: usize = 12;
const NODE_14: usize = 13;
const NODE_15: usize = 14;
const NODE_16: usize = 15;
const NODE_17: usize = 16;
const NODE_18: usize = 17;
const NODE_19: usize = 18;
const NODE_20: usize = 19;
const NODE_21: usize = 20;
const NODE_22: usize = 21;
const NODE_23: usize = 22;

// Voltage Sources Index
const ID_V_IN   : usize = 0; // Input Signal
const ID_OP_A   : usize = 1; // U1A Output Current
const ID_OP_B   : usize = 2; // U1B Output Current

const NS: usize = 23;
const VS: usize = 3; // pre-amp output + 2 op-amps
const M: usize = NS + VS;
const LEN: usize = M * M;

const R_BAND_80  : Sample = 50e3;
const R_BAND_240 : Sample = 50e3;
const R_BAND_750 : Sample = 50e3;
const R_BAND_2200: Sample = 50e3;
const R_BAND_6600: Sample = 50e3;

math::create_vec!(VecF7 => [Sample; 7]);
math::create_vec!(VecF5 => [Sample; 5]);
mna::tonestack!(PostEq, GraphEq, NS, VS);

pub struct GraphEq {
    // --- resitors from op-amp section ---
    pub r41: Sample,
    pub r42: Sample,
    pub r43: Sample,
    pub r44: Sample,
    pub r45: Sample,
    pub r46: Sample,

    // --- resitors from eq section ---
    pub r50: Sample,
    pub r51: Sample,
    pub r52: Sample,
    pub r53: Sample,
    pub r54: Sample,

    pub rtop_80hz: Sample,
    pub rbot_80hz: Sample,

    pub rtop_240hz: Sample,
    pub rbot_240hz: Sample,

    pub rtop_750hz: Sample,
    pub rbot_750hz: Sample,

    pub rtop_2200hz: Sample,
    pub rbot_2200hz: Sample,

    pub rtop_6600hz: Sample,
    pub rbot_6600hz: Sample,

    // --- capacitors from op-amp section ---
    pub c41: Sample,
    pub c42: Sample,

    // --- capacitors from eq section ---
    pub c50: Sample,
    pub c51: Sample,
    pub c52: Sample,
    pub c53: Sample,
    pub c54: Sample,

    // --- inductors from eq section --- 
    pub l50: Sample,
    pub l51: Sample,
    pub l52: Sample,
    pub l53: Sample,
    pub l54: Sample,

    // --- z-state ---
    pub cap_z_state: VecF7,
    pub ind_z_state: VecF5,
}

impl GraphEq {
    /// val between 0-1
    #[inline(always)]
    pub fn set_80_hz(&mut self, val: Sample) {
        self.rtop_80hz = (R_BAND_80 * (1.0 - val)).max(1e-3);
        self.rbot_80hz = (R_BAND_80 * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_240_hz(&mut self, val: Sample) {
        self.rtop_240hz = (R_BAND_240 * (1.0 - val)).max(1e-3);
        self.rbot_240hz = (R_BAND_240 * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_750_hz(&mut self, val: Sample) {
        self.rtop_750hz = (R_BAND_750 * (1.0 - val)).max(1e-3);
        self.rbot_750hz = (R_BAND_750 * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_2200_hz(&mut self, val: Sample) {
        self.rtop_2200hz = (R_BAND_2200 * (1.0 - val)).max(1e-3);
        self.rbot_2200hz = (R_BAND_2200 * val).max(1e-3);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_6600_hz(&mut self, val: Sample) {
        self.rtop_6600hz = (R_BAND_6600 * (1.0 - val)).max(1e-3);
        self.rbot_6600hz = (R_BAND_6600 * val).max(1e-3);
    }
}

pub const DEFAULT_EQ80: Sample = 0.5 * (1.0 + 6.0 / 12.0);
pub const DEFAULT_EQ240: Sample = 0.5 * (1.0 + 5.0 / 12.0);
pub const DEFAULT_EQ750: Sample = 0.5 * (1.0 - 7.0 / 12.0);
pub const DEFAULT_EQ2200: Sample = 0.5 * (1.0 + 3.0 / 12.0);
pub const DEFAULT_EQ6600: Sample = 0.5 * (1.0 + 4.0 / 12.0);

impl Circuit<NS, VS, M, LEN> for GraphEq {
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
        rtop_80hz: R_BAND_80 * (1.0 - DEFAULT_EQ80),
        rbot_80hz: R_BAND_80 * DEFAULT_EQ80,
        rtop_240hz: R_BAND_240 * (1.0 - DEFAULT_EQ240),
        rbot_240hz: R_BAND_240 * DEFAULT_EQ240,
        rtop_750hz: R_BAND_750 * (1.0 - DEFAULT_EQ750),
        rbot_750hz: R_BAND_750 * DEFAULT_EQ750,
        rtop_2200hz: R_BAND_2200 * (1.0 - DEFAULT_EQ2200),
        rbot_2200hz: R_BAND_2200 * DEFAULT_EQ2200,
        rtop_6600hz: R_BAND_6600 * (1.0 - DEFAULT_EQ6600),
        rbot_6600hz: R_BAND_6600 * DEFAULT_EQ6600,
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
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
        mna.stamp_voltage_source_a(V_N014, GND, ID_V_IN); // input signal

        mna.stamp_opamp_ideal(NODE_02, NODE_03, NODE_04, ID_OP_A);
        mna.stamp_opamp_ideal(NODE_06, NODE_05, NODE_07, ID_OP_B);

        // --- resistors from op-amp sections ---
        mna.stamp_resistor_linear(NODE_02, GND,     self.r41);
        mna.stamp_resistor_linear(NODE_03, NODE_04, self.r42);
        mna.stamp_resistor_linear(NODE_04, NODE_05, self.r43);
        mna.stamp_resistor_linear(NODE_06, GND,     self.r44);
        mna.stamp_resistor_linear(NODE_08, GND,     self.r45);
        mna.stamp_resistor_linear(NODE_05, NODE_07, self.r46);

        // --- capacitors from op-amp sections ---
        mna.stamp_capacitor_a(V_N014,  NODE_02, self.c41);
        mna.stamp_capacitor_a(NODE_07, NODE_08, self.c42);

        // --- potentiometers: rtop ---
        mna.stamp_resistor_linear(NODE_09, NODE_04, self.rtop_80hz);
        mna.stamp_resistor_linear(NODE_12, NODE_04, self.rtop_240hz);
        mna.stamp_resistor_linear(NODE_15, NODE_04, self.rtop_750hz);
        mna.stamp_resistor_linear(NODE_18, NODE_04, self.rtop_2200hz);
        mna.stamp_resistor_linear(NODE_21, NODE_04, self.rtop_6600hz);

        // --- potentiometers: rbot ---
        mna.stamp_resistor_linear(NODE_09, NODE_07, self.rbot_80hz);
        mna.stamp_resistor_linear(NODE_12, NODE_07, self.rbot_240hz);
        mna.stamp_resistor_linear(NODE_15, NODE_07, self.rbot_750hz);
        mna.stamp_resistor_linear(NODE_18, NODE_07, self.rbot_2200hz);
        mna.stamp_resistor_linear(NODE_21, NODE_07, self.rbot_6600hz);

        // --- resistors from eq-sections ---
        mna.stamp_resistor_linear(NODE_09, NODE_10, self.r50);
        mna.stamp_resistor_linear(NODE_12, NODE_13, self.r51);
        mna.stamp_resistor_linear(NODE_15, NODE_16, self.r52);
        mna.stamp_resistor_linear(NODE_18, NODE_19, self.r53);
        mna.stamp_resistor_linear(NODE_21, NODE_22, self.r54);

        // --- capacitors from eq-sections ---
        mna.stamp_capacitor_a(NODE_11, NODE_05, self.c50);
        mna.stamp_capacitor_a(NODE_14, NODE_05, self.c51);
        mna.stamp_capacitor_a(NODE_17, NODE_05, self.c52);
        mna.stamp_capacitor_a(NODE_20, NODE_05, self.c53);
        mna.stamp_capacitor_a(NODE_23, NODE_05, self.c54);

        // --- inductors from eq-sections ---
        mna.stamp_inductor_a(NODE_10, NODE_11, self.l50);
        mna.stamp_inductor_a(NODE_13, NODE_14, self.l51);
        mna.stamp_inductor_a(NODE_16, NODE_17, self.l52);
        mna.stamp_inductor_a(NODE_19, NODE_20, self.l53);
        mna.stamp_inductor_a(NODE_22, NODE_23, self.l54);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: Sample) {
        // input signal
        mna.stamp_voltage_source_b(ID_V_IN, v_in);

        // --- stamp the dynamic history Current of the capacitors ---
        mna.stamp_capacitor_b(V_N014,  NODE_02, self.cap_z_state[0]); // C41
        mna.stamp_capacitor_b(NODE_07, NODE_08, self.cap_z_state[1]); // C42

        mna.stamp_capacitor_b(NODE_11, NODE_05, self.cap_z_state[2]); // C50
        mna.stamp_capacitor_b(NODE_14, NODE_05, self.cap_z_state[3]); // C51
        mna.stamp_capacitor_b(NODE_17, NODE_05, self.cap_z_state[4]); // C52
        mna.stamp_capacitor_b(NODE_20, NODE_05, self.cap_z_state[5]); // C53
        mna.stamp_capacitor_b(NODE_23, NODE_05, self.cap_z_state[6]); // C54

        // --- stamp the dynamic history Current of the inductors ---
        mna.stamp_inductor_b(NODE_10, NODE_11, self.ind_z_state[0]); // L50
        mna.stamp_inductor_b(NODE_13, NODE_14, self.ind_z_state[1]); // L51
        mna.stamp_inductor_b(NODE_16, NODE_17, self.ind_z_state[2]); // L52
        mna.stamp_inductor_b(NODE_19, NODE_20, self.ind_z_state[3]); // L53
        mna.stamp_inductor_b(NODE_22, NODE_23, self.ind_z_state[4]); // L54
    }

    #[inline(always)]
    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
        let opamp_outputs = [NODE_04, NODE_07];
    
        for &node in &opamp_outputs {
            let v = x[node];
        
            let limit = 13.5; 
        
            if v.abs() > limit {
                let overshoot = v - (limit * v.signum());
                let g_clamp = 0.5;

                mna.stamp_current_source(node, GND, overshoot * g_clamp);

                if matches!(mode, StampMode::AB) {
                    mna.stamp_conductance(node, GND, g_clamp);
                }
            }
        }
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: Sample) -> Sample {
        mna.solve(self, v_in);

        mna.update_capacitor_state(mna.x[V_N014],  mna.x[NODE_02], self.c41, &mut self.cap_z_state[0]);
        mna.update_capacitor_state(mna.x[NODE_07], mna.x[NODE_08], self.c42, &mut self.cap_z_state[1]);

        mna.update_capacitor_state(mna.x[NODE_11], mna.x[NODE_05], self.c50, &mut self.cap_z_state[2]);
        mna.update_capacitor_state(mna.x[NODE_14], mna.x[NODE_05], self.c51, &mut self.cap_z_state[3]);
        mna.update_capacitor_state(mna.x[NODE_17], mna.x[NODE_05], self.c52, &mut self.cap_z_state[4]);
        mna.update_capacitor_state(mna.x[NODE_20], mna.x[NODE_05], self.c53, &mut self.cap_z_state[5]);
        mna.update_capacitor_state(mna.x[NODE_23], mna.x[NODE_05], self.c54, &mut self.cap_z_state[6]);

        mna.update_inductor_state(mna.x[NODE_10], mna.x[NODE_11], self.l50, &mut self.ind_z_state[0]);
        mna.update_inductor_state(mna.x[NODE_13], mna.x[NODE_14], self.l51, &mut self.ind_z_state[1]);
        mna.update_inductor_state(mna.x[NODE_16], mna.x[NODE_17], self.l52, &mut self.ind_z_state[2]);
        mna.update_inductor_state(mna.x[NODE_19], mna.x[NODE_20], self.l53, &mut self.ind_z_state[3]);
        mna.update_inductor_state(mna.x[NODE_22], mna.x[NODE_23], self.l54, &mut self.ind_z_state[4]);

        mna.x[NODE_08]
    }
}
