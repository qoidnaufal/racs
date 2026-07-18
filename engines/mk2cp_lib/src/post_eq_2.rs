use mna::state2::{NonLinearState2, MnaCircuit};
use mna::components::bjt::*;
use mna::components::linear::*;

use crate::VCC;

mna::build_nodes!(
    NodeId {
        // N042,
        N043,
        N051,
        N053,

        N054,
        N055,
        N056,
        N057,
        N058,
        N059,
        N060,
        N061,
        N062,
        N063,
        N064,
        N065,
        N066,
        N067,
        N068,
        N069,

        N044,
        N45B,
        N045,

        N046,
        N047,
        N048,

        N049,
        N050,
        N052,
    }
);

// mna::build_nodes!(
//     NodeId {
//         N000,
//         N001,
//         N002,
//         N003,
//         N004,
//         N005,
//         N006,
//         N007,
//         N008,
//         N009,
//         N010,
//         N011,
//         N012,
//         N013,
//         N014,
//         N015,
//         N016,
//         N017,
//         N018,
//         N019,
//         N020,
//         N021,
//         N022,
//         N023,
//         N024,
//         N025,
//         N026,

//         N051,
//         N052,
//         N053,
//         N054,
//         N055,
//         N056,
//         N057,
//         N058,
//         N059,
//         N060,
//         N061,
//         N062,
//         N063,
//         N064,
//         N065,
//         N066,
//     }
// );

const NUM_NL: usize = 5 * 2;
const SWITCHES: usize = 1;
const NODES: usize = NodeId::NODE_COUNT;
const VS: usize = 2;
const ELEM: usize = NODES + SWITCHES + VS;

pub struct GraphEq {
    capacitors: Capacitors,
    inductors: Inductors,

    pub pot80: Potentiometer,
    pub pot240: Potentiometer,
    pub pot750: Potentiometer,
    pub pot22k: Potentiometer,
    pub pot66k: Potentiometer,

    pub devices: BjtDevices<6>,
    bjt_params: EbersMollParams<6>,

    pub active: bool,
}

/// nb, nc, ne
const BJT_NODES: [NodeId; 15] = [
    N044, N050, N45B,
    N45B, N050, N045,
    N046, N049, N047,
    N048, N050, N047,
    N049, N052, N050,
];

#[inline]
fn get_voltage(next_x: &math::vector::VecF<ELEM>, offset: usize) -> [f64; 6] {
    [
        next_x[BJT_NODES[offset] as usize],
        next_x[BJT_NODES[offset + 3] as usize],
        next_x[BJT_NODES[offset + 6] as usize],
        next_x[BJT_NODES[offset + 9] as usize],
        next_x[BJT_NODES[offset + 12] as usize],
        0.0,
    ]
}

const CLAMP: f64 = 0.95;

impl GraphEq {
    pub fn set_active(&mut self, active: bool) {
        self.active = active
    }

    /// val between 0-1
    pub fn set_80_hz(&mut self, val: f64) {
        let val = val.clamp(0.0, CLAMP);
        self.pot80.update(R_POT, val);
    }

    /// val between 0-1
    pub fn set_240_hz(&mut self, val: f64) {
        let val = val.clamp(0.0, CLAMP);
        self.pot240.update(R_POT, val);
    }

    /// val between 0-1
    pub fn set_750_hz(&mut self, val: f64) {
        let val = val.clamp(0.0, CLAMP);
        self.pot750.update(R_POT, val);
    }

    /// val between 0-1
    pub fn set_2200_hz(&mut self, val: f64) {
        let val = val.clamp(0.0, CLAMP);
        self.pot22k.update(R_POT, val);
    }

    /// val between 0-1
    pub fn set_6600_hz(&mut self, val: f64) {
        let val = val.clamp(0.0, CLAMP);
        self.pot66k.update(R_POT, val);
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    pub fn stamp_nl_neon(&self, state: &mut <Self as MnaCircuit>::State) {
        let SimdEbersMoll {
            ic_eq,
            ib_eq,
            g_pi,
            g_mu,
            g_m,
            g_mr,
            det_inv,
        } = SimdEbersMoll::calc_x6(
            &self.devices,
            &self.bjt_params,
            get_voltage(&state.next_x, 0),
            get_voltage(&state.next_x, 1),
            get_voltage(&state.next_x, 2),
        );

        for i in 0..5 {
            let nb = BJT_NODES[i * 3] as usize;
            let nc = BJT_NODES[i * 3 + 1] as usize;
            let ne = BJT_NODES[i * 3 + 2] as usize;

            state.stamp_current_source(nb, ne, ib_eq[i]);
            state.stamp_current_source(nc, ne, ic_eq[i]);
            state.stamp_bjt_conductance(
                g_pi[i],
                g_mu[i],
                g_m[i],
                g_mr[i],
                det_inv[i],
                i
            );
        }
    }

    #[inline(always)]
    pub fn stamp_nl(&self, state: &mut <Self as MnaCircuit>::State) {
        for i in 0..5 {
            let nb = BJT_NODES[i * 3] as usize;
            let nc = BJT_NODES[i * 3 + 1] as usize;
            let ne = BJT_NODES[i * 3 + 2] as usize;

            let output = self.devices.ebers_moll(
                state.next_x[nb],
                state.next_x[nc],
                state.next_x[ne],
                i
            );

            state.stamp_current_source(nb, ne, output.ib_eq);
            state.stamp_current_source(nc, ne, output.ic_eq);
            state.stamp_bjt_conductance(
                output.g_pi,
                output.g_mu,
                output.g_m,
                output.g_mr,
                output.det_inv,
                i
            );
        }
    }

    pub const fn debug_node() -> usize {
        N043 as usize
    }
}

mna::build_capacitors2!(
    Capacitors, <GraphEq as MnaCircuit>::State, ELEM, NODES, {
        c1: 0.1e-6    => (N043, N044),
        c2: 10e-6     => (N051,),
        c3: 10e-12    => (N049, N052),
        c4: 10e-12    => (N048, N052),
        c5: 10e-6     => (N052, N053), // output cap -> 10e-6 or 0.22e-6

        c55: 3.3e-6   => (N056, N069),
        c56: 0.47e-6  => (N059, N069),
        c57: 0.22e-6  => (N062, N069),
        c58: 0.15e-6  => (N065, N069),
        c59: 0.033e-6 => (N068, N069),
    }
);

mna::build_inductors2!(
    Inductors, <GraphEq as MnaCircuit>::State, ELEM, NODES, {
        l55: 1.0   => (N055, N056),
        l56: 0.39  => (N058, N059),
        l57: 0.22  => (N061, N062),
        l58: 0.068 => (N064, N065),
        l59: 0.033 => (N067, N068),
    }
);

const R_POT: f64 = 50e3;

pub const DEFAULT_EQ80: f64 = 0.75;
pub const DEFAULT_EQ240: f64 = 0.7;
pub const DEFAULT_EQ750: f64 = 0.208;
pub const DEFAULT_EQ2200: f64 = 0.625;
pub const DEFAULT_EQ6600: f64 = 0.666;

impl MnaCircuit for GraphEq {
    type State = NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL>;

    fn new(sample_rate: f64) -> Self {
        let devices = BjtDevices::new([
            BjtModel::MPSA63A,
            BjtModel::MPSA63B,
            BjtModel::MPSA70,
            BjtModel::MPSA70,
            BjtModel::MPSA20,
            BjtModel::MPSA20, // dummy
        ]);
        let bjt_params = devices.ebers_moll_params();

        Self {
            capacitors: Capacitors::new(sample_rate),
            inductors: Inductors::new(sample_rate),

            pot80: Potentiometer::new(R_POT, 0.5),
            pot240: Potentiometer::new(R_POT, 0.5),
            pot750: Potentiometer::new(R_POT, 0.5),
            pot22k: Potentiometer::new(R_POT, 0.5),
            pot66k: Potentiometer::new(R_POT, 0.5),

            devices,
            bjt_params,

            active: true,
        }
    }

    fn stamp_linear_components(&self, state: &mut Self::State) {
        self.capacitors.stamp(state);
        self.inductors.stamp(state);
        mna::build_resistor!(
            ELEM, NODES, state, {
                // r_in_0: 470e3   => (N042, N043),
                // r_in_1: 22e3    => (N043,),
                r1: 1e6         => (N044,),

                // r2: 470e3       => (N044,),
                r3: 470e3       => (N044, N051),
                r4: 3.3e3       => (N050, N051),
                r5: 3.3e3       => (N045,),
                r6: 3.3e3       => (N045, N046),
                r7: 22e3        => (N047,),
                r8: 3.3e3       => (N048, N052),
                r9: 3.3e3       => (N052,),
                r_output: 10e3  => (N053,),
                r_active: 68e3  => (N069,),

                re: 1e6         => (N45B, N045),

                r55: 470.0      => (N054, N055),
                r56: 470.0      => (N057, N058),
                r57: 470.0      => (N060, N061),
                r58: 1e3        => (N063, N064),
                r59: 1e3        => (N066, N067),
            }
        );
    }

    fn update_sample_rate(&mut self, new: f64, old: f64, state: &mut Self::State) {
        self.capacitors.update_sample_rate(new, old, state);
        self.inductors.update_sample_rate(new, old, state);
    }

    fn register_constant_state(&self, state: &mut Self::State) {
        state.constant_state_builder()
            .set_input_signal(N043 as usize)
            .set_power_supply(N050 as usize, -VCC)
            .stamp_bjt_incident(N044 as usize, N050 as usize, N45B as usize)
            .stamp_bjt_incident(N45B as usize, N050 as usize, N045 as usize)
            .stamp_bjt_incident(N046 as usize, N049 as usize, N047 as usize)
            .stamp_bjt_incident(N048 as usize, N050 as usize, N047 as usize)
            .stamp_bjt_incident(N049 as usize, N052 as usize, N050 as usize)
            .stamp_switch_incident_gnd(N069 as usize)
            .finish();
    }

    fn stamp_variables(&self, state: &mut Self::State) {
        state.update_switch_gnd(N069 as usize, 0, self.active);
        state.stamp_potentiometer(N048 as usize, N054 as usize, N046 as usize, &self.pot80);
        state.stamp_potentiometer(N048 as usize, N057 as usize, N046 as usize, &self.pot240);
        state.stamp_potentiometer(N048 as usize, N060 as usize, N046 as usize, &self.pot750);
        state.stamp_potentiometer(N048 as usize, N063 as usize, N046 as usize, &self.pot22k);
        state.stamp_potentiometer(N048 as usize, N066 as usize, N046 as usize, &self.pot66k);
    }

    fn stamp_reactive_state(&self, state: &mut Self::State) {
        self.capacitors.stamp_z_state(state);
        self.inductors.stamp_z_state(state);
    }

    fn stamp_non_linear(&self, state: &mut Self::State) {
        #[cfg(target_feature = "neon")]
        self.stamp_nl_neon(state);
        #[cfg(not(target_feature = "neon"))]
        self.stamp_nl(state);
    }

    fn process(&mut self, state: &mut Self::State) -> f64 {
        state.solve(self);
        self.capacitors.update_z_state(state);
        self.inductors.update_z_state(state);
        state.x[N053 as usize] * crate::VCC_SCALE
    }
}

#[derive(Clone, Copy)]
pub struct BjtVoltage {
    v_b: [f64; 2],
    v_c: [f64; 2],
    v_e: [f64; 2],
}

impl mna::VoltageRecorder for BjtVoltage {
    fn new() -> Self {
        Self {
            // min, max
            v_b: [300.0, -300.0],
            v_c: [300.0, -300.0],
            v_e: [300.0, -300.0],
        }
    }

    fn record(&mut self, v: &[f64], idx: usize) {
        let v_b = v[BJT_NODES[idx * 3] as usize];
        let v_c = v[BJT_NODES[idx * 3 + 1] as usize];
        let v_e = v[BJT_NODES[idx * 3 + 2] as usize];

        if v_b < self.v_b[0] { self.v_b[0] = v_b }
        if v_b > self.v_b[1] { self.v_b[1] = v_b }
        if v_c < self.v_c[0] { self.v_c[0] = v_c }
        if v_c > self.v_c[1] { self.v_c[1] = v_c }
        if v_e < self.v_e[0] { self.v_e[0] = v_e }
        if v_e > self.v_e[1] { self.v_e[1] = v_e }
    }

    fn write(&self, f: &mut core::fmt::Formatter<'_>, idx: usize) -> core::fmt::Result {
        write!(f, "vb_{idx}_min: {:.2}, vb_{idx}_max: {:.2} ", self.v_b[0], self.v_b[1])?;
        write!(f, " | vc_{idx}_min: {:.2}, vc_{idx}_max: {:.2} ", self.v_c[0], self.v_c[1])?;
        write!(f, " | ve_{idx}_min: {:.2}, ve_{idx}_max: {:.2},", self.v_e[0], self.v_e[1])?;
        Ok(())
    }
}

#[cfg(test)]
mod peq2 {
    #![allow(unused)]
    use super::*;
    use mna::state2::Circuit2;

    const NUM_SAMPLE: usize = 400;

    fn sine_wave(amplitude: f64) -> Box<[f64]> {
        (0..NUM_SAMPLE).map(|n| {
            let t = n as f64 / 48e3;
            (2.0 * core::f64::consts::PI * 440.0 * t).sin() * amplitude
        })
        .collect()
    }

    #[test]
    fn bjt() {
        let mut c: Circuit2<GraphEq> = Circuit2::new(48e3);
        c.model.set_80_hz(DEFAULT_EQ80);
        c.model.set_240_hz(DEFAULT_EQ240);
        c.model.set_750_hz(DEFAULT_EQ750);
        c.model.set_2200_hz(DEFAULT_EQ2200);
        c.model.set_6600_hz(DEFAULT_EQ6600);
        // c.model.set_active(false);

        for _ in 0..48000 { c.process(0.0); }
        #[cfg(feature = "stats")] c.state.stats.reset_stats();

        let input = sine_wave(40.0);
        for i in 0..NUM_SAMPLE {
            // let v_in = 0.0;
            let v_in = input[i];
            let out = c.process(v_in);
            println!(
                "input: {v_in:.2e} | output: {out:.2e}
                | vb_q1: {:.2e} | vc_q1: {:.2e} | ve_q1: {:.2e}
                | vb_q2: {:.2e} | vc_q2: {:.2e} | ve_q2: {:.2e}
                | vb_q3: {:.2e} | vc_q3: {:.2e} | ve_q3: {:.2e}
                | vb_q4: {:.2e} | vc_q4: {:.2e} | ve_q4: {:.2e}",
                c.state.x[N044 as usize], c.state.x[N050 as usize], c.state.x[N045 as usize],
                c.state.x[N046 as usize], c.state.x[N049 as usize], c.state.x[N047 as usize],
                c.state.x[N048 as usize], c.state.x[N050 as usize], c.state.x[N047 as usize],
                c.state.x[N049 as usize], c.state.x[N052 as usize], c.state.x[N050 as usize],
            );
        }
        #[cfg(feature = "stats")] c.state.stats.print_stats("post-eq", NUM_SAMPLE as f64);
    }
}
