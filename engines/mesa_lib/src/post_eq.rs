use mna::state2::{NonLinearState2, MnaCircuit};
use mna::components::bjt::*;
use mna::components::linear::*;

mna::build_nodes!(
    NodeId {
        N043,

        N044,
        N045,
        N45B,
        N046,
        N047,
        N048,
        N049,
        N050,
        N051,
        N052,

        N054, N055, N056,
        N057, N058, N059,
        N060, N061, N062,
        N063, N064, N065,
        N066, N067, N068,
        N069,

        N053,
    }
);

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

    pub devices: BjtDevices<4>,
    q4: BjtDevices<1>,

    pub active: bool,
}

/// nb, nc, ne
const BJT_NODES: [NodeId; 15] = [
    N044, N051, N45B,
    N45B, N051, N045,
    N046, N049, N047,
    N048, N051, N047,
    N049, N050, N051,
];

#[inline]
fn get_voltage(next_x: &math::vector::VecF<ELEM>, offset: usize) -> [f64; 4] {
    [
        next_x[BJT_NODES[offset] as usize],
        next_x[BJT_NODES[offset + 3] as usize],
        next_x[BJT_NODES[offset + 6] as usize],
        next_x[BJT_NODES[offset + 9] as usize],
    ]
}

impl GraphEq {
    pub fn set_active(&mut self, active: bool) {
        self.active = active
    }

    crate::impl_freq!(
        set_80_hz, pot80;
        set_240_hz, pot240;
        set_750_hz, pot750;
        set_2200_hz, pot22k;
        set_6600_hz, pot66k;
    );

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    pub fn stamp_nl_neon(&self, state: &mut <Self as MnaCircuit>::State) {
        let SimdEbersMoll {
            ic_eq,
            ib_eq,
            dib_dvbe,
            dib_dvbc,
            dic_dvbe,
            dic_dvbc,
            det_inv,
        } = &SimdEbersMoll::calc_x4(
            &self.devices,
            get_voltage(&state.next_x, 0),
            get_voltage(&state.next_x, 1),
            get_voltage(&state.next_x, 2),
        );

        for i in 0..4 {
            let nb = BJT_NODES[i * 3] as usize;
            let nc = BJT_NODES[i * 3 + 1] as usize;
            let ne = BJT_NODES[i * 3 + 2] as usize;

            state.stamp_current_source(nb, ne, ib_eq[i]);
            state.stamp_current_source(nc, ne, ic_eq[i]);
            state.stamp_bjt_conductance(
                dib_dvbe[i],
                dib_dvbc[i],
                dic_dvbe[i],
                dic_dvbc[i],
                det_inv[i],
            );
        }

        let q4_out = self.q4.ebers_moll(
            state.next_x[N049 as usize],
            state.next_x[N050 as usize],
            state.next_x[N051 as usize],
            0
        );

        state.stamp_current_source(N049 as usize, N051 as usize, q4_out.ib_eq);
        state.stamp_current_source(N050 as usize, N051 as usize, q4_out.ic_eq);
        state.stamp_bjt_conductance(
            q4_out.dib_dvbe,
            q4_out.dib_dvbc,
            q4_out.dic_dvbe,
            q4_out.dic_dvbc,
            q4_out.det_inv,
        );
    }

    #[inline(always)]
    pub fn stamp_nl(&self, state: &mut <Self as MnaCircuit>::State) {
        for i in 0..4 {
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
                output.dib_dvbe,
                output.dib_dvbc,
                output.dic_dvbe,
                output.dic_dvbc,
                output.det_inv,
            );
        }

        let q4_out = self.q4.ebers_moll(
            state.next_x[N049 as usize],
            state.next_x[N050 as usize],
            state.next_x[N051 as usize],
            0
        );

        state.stamp_current_source(N049 as usize, N051 as usize, q4_out.ib_eq);
        state.stamp_current_source(N050 as usize, N051 as usize, q4_out.ic_eq);
        state.stamp_bjt_conductance(
            q4_out.dib_dvbe,
            q4_out.dib_dvbc,
            q4_out.dic_dvbe,
            q4_out.dic_dvbc,
            q4_out.det_inv,
        );
    }
}

mna::build_capacitors2!(
    Capacitors, <GraphEq as MnaCircuit>::State, ELEM, NODES, {
        c1: 0.1e-6    => (N043, N044),
        c2: 10e-6     => (N052,),
        c3: 10e-12    => (N049, N050),
        c4: 10e-12    => (N048, N050),
        #[doc = "use 10u or 0.22u"]
        c5: 10e-6     => (N050, N053),

        c55: 3.3e-6   => (N056, N069),
        c56: 0.47e-6  => (N059, N069),
        c57: 0.22e-6  => (N062, N069),
        c58: 0.15e-6  => (N065, N069),
        c59: 0.033e-6 => (N068, N069),

        q1a_cjc: 6.96e-12 * 0.1 => (N044, N051),
        q1a_cje: 132e-12 * 0.1  => (N044, N45B),
        q1b_cjc: 6.96e-12       => (N45B, N051),
        q1b_cje: 132e-12        => (N45B, N045),

        q2_cjc: 8.7e-12         => (N046, N049),
        q2_cje: 11.8e-12        => (N046, N047),
        q3_cjc: 8.7e-12         => (N048, N051),
        q3_cje: 11.8e-12        => (N048, N047),

        q4_cjc: 4.1e-12         => (N049, N050),
        q4_cje: 13.05e-12       => (N049, N051),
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
        ]);

        let q4 = BjtDevices::new([BjtModel::MPSA20]);

        Self {
            capacitors: Capacitors::new(sample_rate),
            inductors: Inductors::new(sample_rate),

            pot80: Potentiometer::new(R_POT, 0.5),
            pot240: Potentiometer::new(R_POT, 0.5),
            pot750: Potentiometer::new(R_POT, 0.5),
            pot22k: Potentiometer::new(R_POT, 0.5),
            pot66k: Potentiometer::new(R_POT, 0.5),

            devices,
            q4,

            active: true,
        }
    }

    fn stamp_linear_components(&self, state: &mut Self::State) {
        self.capacitors.stamp(state);
        self.inductors.stamp(state);
        mna::build_resistor!(
            ELEM, NODES, state, {
                r1: 1e6         => (N043,),
                r2: 470e3       => (N044,),
                r3: 470e3       => (N044, N052),
                r4: 3.3e3       => (N051, N052),
                r5: 3.3e3       => (N045,),
                r6: 3.3e3       => (N045, N046),
                r7: 22e3        => (N047,),
                r8: 3.3e3       => (N048, N050),
                r9: 3.3e3       => (N050,),
                r_output: 10e3  => (N053,),
                r_active: 68e3  => (N069,),

                // r_d0: 8e3       => (N044, N45B),
                // r_d1: 100e3     => (N45B, N045),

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
        const VCC: f64 = -40.0;
        let mut builder = state.constant_state_builder();
        builder.set_input_signal(N043 as usize)
            .set_power_supply(N051 as usize, VCC)
            .stamp_bjt_incident(N044 as usize, N051 as usize, N45B as usize)
            .stamp_bjt_incident(N45B as usize, N051 as usize, N045 as usize)
            .stamp_bjt_incident(N046 as usize, N049 as usize, N047 as usize)
            .stamp_bjt_incident(N048 as usize, N051 as usize, N047 as usize)
            .stamp_bjt_incident(N049 as usize, N050 as usize, N051 as usize);
        builder.finish();
    }

    fn stamp_potentiometers(&self, state: &mut Self::State) {
        state.stamp_potentiometer(N048 as usize, N054 as usize, N046 as usize, &self.pot80);
        state.stamp_potentiometer(N048 as usize, N057 as usize, N046 as usize, &self.pot240);
        state.stamp_potentiometer(N048 as usize, N060 as usize, N046 as usize, &self.pot750);
        state.stamp_potentiometer(N048 as usize, N063 as usize, N046 as usize, &self.pot22k);
        state.stamp_potentiometer(N048 as usize, N066 as usize, N046 as usize, &self.pot66k);
    }

    fn update_switches(&self, state: &mut Self::State) {
        state.update_switch_gnd(N069 as usize, 0, self.active);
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
        // const SCALE: f64 = 1.0 / 15.0;
        state.solve(self);
        self.capacitors.update_z_state(state);
        self.inductors.update_z_state(state);
        state.get_voltage(N053 as usize)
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

    fn variable_counts() -> usize {
        3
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

    fn fmt_width(&self, widths: &mut [usize]) {
        let v_b = self.v_b.iter().fold(0usize, |dv, v| dv.max(self.fmt_space(*v)));
        let v_c = self.v_c.iter().fold(0usize, |dv, v| dv.max(self.fmt_space(*v)));
        let v_e = self.v_e.iter().fold(0usize, |dv, v| dv.max(self.fmt_space(*v)));
        widths[0] = widths[0].max(v_b);
        widths[1] = widths[1].max(v_c);
        widths[2] = widths[2].max(v_e);
    }

    fn write(&self, f: &mut core::fmt::Formatter<'_>, widths: &[usize], idx: usize) -> core::fmt::Result {
        let v_b = self.fmt_string(self.v_b[0], self.v_b[1], widths[0], "vb", idx);
        let v_c = self.fmt_string(self.v_c[0], self.v_c[1], widths[1], "vc", idx);
        let v_e = self.fmt_string(self.v_e[0], self.v_e[1], widths[2], "ve", idx);

        write!(f, "{v_b}, {v_c}, {v_e},")
    }
}

#[cfg(test)]
mod peq1 {
    use super::*;
    use mna::{DeviceVoltages, state2::{Circuit2, MnaState2}};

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

        let mut device_voltage = DeviceVoltages::<5, BjtVoltage>::new("bjt1");

        let mut out_min = 1f64;
        let mut out_max = -1f64;

        const NUM_SAMPLE: usize = 48000;

        for _ in 0..NUM_SAMPLE {
            // let t = i as f64 / 48e3;
            // let v_in = (2.0 * core::f64::consts::PI * 440.0 * t).sin() * 10.0;
            let v_in = 0.0;
            let out = c.process(v_in);
            device_voltage.record(c.state.voltages());
            if out > out_max { out_max = out }
            if out < out_min { out_min = out }
            // println!(
            //     "input: {v_in:.2e} | output: {out:.2e}
            //     | vb_q1: {:.2e} | vc_q1: {:.2e} | ve_q1: {:.2e}
            //     | vb_q2: {:.2e} | vc_q2: {:.2e} | ve_q2: {:.2e}
            //     | vb_q3: {:.2e} | vc_q3: {:.2e} | ve_q3: {:.2e}
            //     | vb_q4: {:.2e} | vc_q4: {:.2e} | ve_q4: {:.2e}",
            //     c.state.get_voltage(N044 as usize), c.state.get_voltage(N051 as usize), c.state.get_voltage(N045 as usize),
            //     c.state.get_voltage(N046 as usize), c.state.get_voltage(N049 as usize), c.state.get_voltage(N047 as usize),
            //     c.state.get_voltage(N048 as usize), c.state.get_voltage(N051 as usize), c.state.get_voltage(N047 as usize),
            //     c.state.get_voltage(N049 as usize), c.state.get_voltage(N050 as usize), c.state.get_voltage(N051 as usize),
            // );
        }
        #[cfg(feature = "stats")] c.state.stats.print_stats("post-eq", NUM_SAMPLE as f64);
        println!("> out_min: {out_min:.2}, out_max: {out_max:.2}");
        println!("{device_voltage:?}");
    }
}
