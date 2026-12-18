use mna::state2::{NonLinearState2, MnaCircuit};
use mna::components::bjt::gp::{BjtDevices, SimdGPOutput};
use mna::components::bjt::BjtModel;
use mna::components::linear::*;

mna::build_nodes!(
    NodeId {
        N042,

        N044, N045,
        N046, N047, N048,
        N049, N050,
        N051,

        N052,
        N053,

        N054, N055, N056,
        N057, N058, N059,
        N060, N061, N062,
        N063, N064, N065,
        N066, N067, N068,
        N069,
    }
);

const BJT_COUNT: usize = 4;
const NUM_NL: usize = BJT_COUNT * 3;
const SWITCHES: usize = 1;
const NODES: usize = NodeId::NODE_COUNT;
const VS: usize = 2;
const ELEM: usize = NODES + SWITCHES + VS;

pub struct GraphEq {
    capacitors: Capacitors,
    inductors: Inductors,

    pub pot80: Potentiometer3,
    pub pot240: Potentiometer3,
    pub pot750: Potentiometer3,
    pub pot22k: Potentiometer3,
    pub pot66k: Potentiometer3,

    pub devices: BjtDevices<BJT_COUNT>,

    pub active: bool,
}

/// nb, nc, ne
const BJT_NODES: [NodeId; 12] = [
    N044, N051, N045,
    N046, N049, N047,
    N048, N051, N047,
    N049, N050, N051,
];

#[inline]
#[cfg(target_feature = "neon")]
fn get_voltage(next_x: &math::vector::VecF<ELEM>, offset: usize) -> [f64; BJT_COUNT] {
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

    pub fn flat(&mut self) {
        self.pot80.update(R_POT, 0.5);
        self.pot240.update(R_POT, 0.5);
        self.pot750.update(R_POT, 0.5);
        self.pot22k.update(R_POT, 0.5);
        self.pot66k.update(R_POT, 0.5);
    }

    crate::impl_freq!(
        50e3;
        set_80_hz, pot80;
        set_240_hz, pot240;
        set_750_hz, pot750;
        set_2200_hz, pot22k;
        set_6600_hz, pot66k;
    );

    pub fn set_presence(&mut self, scale: f64) {
        // should not be implemented here
        let _ = scale;
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    pub fn stamp_nl_neon(&self, state: &mut <Self as MnaCircuit>::State) {
        let SimdGPOutput {
            i_be_eq,
            i_bc_eq,
            i_ce_eq,
            gpi,
            gmu,
            go,
            gm,
        } = &self.devices.calc_x4(
            get_voltage(&state.next_x, 0),
            get_voltage(&state.next_x, 1),
            get_voltage(&state.next_x, 2),
        );

        for i in 0..BJT_COUNT {
            let nb = BJT_NODES[i * 3] as usize;
            let nc = BJT_NODES[i * 3 + 1] as usize;
            let ne = BJT_NODES[i * 3 + 2] as usize;

            state.stamp_current_source(nb, ne, i_be_eq[i]);
            state.stamp_current_source(nc, ne, i_ce_eq[i]);
            state.stamp_current_source(nb, nc, i_bc_eq[i]);
            state.stamp_bjt_gp_conductance(
                gpi[i],
                gmu[i],
                go[i],
                gm[i],
            );
        }
    }

    #[inline(always)]
    pub fn stamp_nl(&self, state: &mut <Self as MnaCircuit>::State) {
        for i in 0..BJT_COUNT {
            let nb = BJT_NODES[i * 3] as usize;
            let nc = BJT_NODES[i * 3 + 1] as usize;
            let ne = BJT_NODES[i * 3 + 2] as usize;

            let output = self.devices.calc(
                state.next_x[nb],
                state.next_x[nc],
                state.next_x[ne],
                i
            );

            state.stamp_current_source(nb, ne, output.i_be_eq);
            state.stamp_current_source(nc, ne, output.i_ce_eq);
            state.stamp_current_source(nb, nc, output.i_bc_eq);
            state.stamp_bjt_gp_conductance(
                output.gpi,
                output.gmu,
                output.go,
                output.gm,
            );
        }
    }
}

mna::build_capacitors2!(
    Capacitors, <GraphEq as MnaCircuit>::State, ELEM, NODES, {
        c1: 0.1e-6        => (N042, N044),
        c2: 3.3e-6        => (N052,),
        c3: 47e-12        => (N049, N050),
        c4: 47e-12        => (N048, N050),
        #[doc = "use 10u or 0.22u"]
        c_output: 10e-6   => (N050, N053),

        c55: 3.3e-6       => (N056, N069),
        c56: 0.47e-6      => (N059, N069),
        c57: 0.22e-6      => (N062, N069),
        c58: 0.15e-6      => (N065, N069),
        c59: 0.033e-6     => (N068, N069),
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

impl MnaCircuit for GraphEq {
    type State = NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL>;

    fn new(sample_rate: f64) -> Self {
        let devices = BjtDevices::new([
            BjtModel::MPSA20,
            BjtModel::MPSA20,
            BjtModel::MPSA20,
            BjtModel::ECG159,
        ]);

        Self {
            capacitors: Capacitors::new(sample_rate),
            inductors: Inductors::new(sample_rate),

            pot80: Potentiometer3::new(R_POT, 0.78),
            pot240: Potentiometer3::new(R_POT, 0.63),
            pot750: Potentiometer3::new(R_POT, 0.06),
            pot22k: Potentiometer3::new(R_POT, 0.5),
            pot66k: Potentiometer3::new(R_POT, 0.7),

            devices,
            active: true,
        }
    }

    fn stamp_linear_components(&self, state: &mut Self::State) {
        self.capacitors.stamp(state);
        self.inductors.stamp(state);
        mna::build_resistor!(
            ELEM, NODES, state, {
                r1: 1e6          => (N042,),
                r2: 470e3        => (N044,),
                r3: 470e3        => (N044, N052),
                r4: 22e3         => (N051, N052),
                r5: 3.3e3        => (N045,),
                r6: 3.3e3        => (N045, N046),
                r7: 22e3         => (N047,),
                r8: 3.3e3        => (N048, N050),
                r9: 3.3e3        => (N050,),
                r_leak: 470.0    => (N049, N050),
                r_output: 10e3   => (N053,),      // use 10e3 or 100e3
                r_active: 1e6    => (N069,),

                r55: 470.0       => (N054, N055),
                r56: 470.0       => (N057, N058),
                r57: 470.0       => (N060, N061),
                r58: 1e3         => (N063, N064),
                r59: 1e3         => (N066, N067),
            }
        );
    }

    fn update_sample_rate(&mut self, new: f64, old: f64, state: &mut Self::State) {
        self.capacitors.update_sample_rate(new, old, state);
        self.inductors.update_sample_rate(new, old, state);
    }

    fn register_constant_state(&self, state: &mut Self::State) {
        let mut builder = state.constant_state_builder();
        builder
            .set_input_signal(N042 as usize)
            .set_power_supply(N051 as usize, crate::VCC)
            .stamp_bjt_gp_incident(N044 as usize, N051 as usize, N045 as usize)
            .stamp_bjt_gp_incident(N046 as usize, N049 as usize, N047 as usize)
            .stamp_bjt_gp_incident(N048 as usize, N051 as usize, N047 as usize)
            .stamp_bjt_gp_incident(N049 as usize, N050 as usize, N051 as usize);
        builder.finish();
    }

    fn stamp_potentiometers(&self, state: &mut Self::State) {
        state.stamp_potentiometer3(N048 as usize, N054 as usize, N046 as usize, &self.pot80);
        state.stamp_potentiometer3(N048 as usize, N057 as usize, N046 as usize, &self.pot240);
        state.stamp_potentiometer3(N048 as usize, N060 as usize, N046 as usize, &self.pot750);
        state.stamp_potentiometer3(N048 as usize, N063 as usize, N046 as usize, &self.pot22k);
        state.stamp_potentiometer3(N048 as usize, N066 as usize, N046 as usize, &self.pot66k);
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

#[derive(Clone, Copy)]
pub struct JunctionVoltage {
    v_be: [f64; 2],
    v_bc: [f64; 2],
    v_ce: [f64; 2],
}

impl mna::VoltageRecorder for JunctionVoltage {
    fn new() -> Self {
        Self {
            // min, max
            v_be: [300.0, -300.0],
            v_bc: [300.0, -300.0],
            v_ce: [300.0, -300.0],
        }
    }

    fn variable_counts() -> usize {
        3
    }

    fn record(&mut self, v: &[f64], idx: usize) {
        let v_b = v[BJT_NODES[idx * 3] as usize];
        let v_c = v[BJT_NODES[idx * 3 + 1] as usize];
        let v_e = v[BJT_NODES[idx * 3 + 2] as usize];

        let v_be = v_b - v_e;
        let v_ce = v_c - v_e;
        let v_bc = v_be - v_ce;

        if v_be < self.v_be[0] { self.v_be[0] = v_be }
        if v_be > self.v_be[1] { self.v_be[1] = v_be }
        if v_bc < self.v_bc[0] { self.v_bc[0] = v_bc }
        if v_bc > self.v_bc[1] { self.v_bc[1] = v_bc }
        if v_ce < self.v_ce[0] { self.v_ce[0] = v_ce }
        if v_ce > self.v_ce[1] { self.v_ce[1] = v_ce }
    }

    fn fmt_width(&self, widths: &mut [usize]) {
        let v_be = self.v_be.iter().fold(0usize, |dv, v| dv.max(self.fmt_space(*v)));
        let v_bc = self.v_bc.iter().fold(0usize, |dv, v| dv.max(self.fmt_space(*v)));
        let v_ce = self.v_ce.iter().fold(0usize, |dv, v| dv.max(self.fmt_space(*v)));
        widths[0] = widths[0].max(v_be);
        widths[1] = widths[1].max(v_bc);
        widths[2] = widths[2].max(v_ce);
    }

    fn write(&self, f: &mut core::fmt::Formatter<'_>, widths: &[usize], idx: usize) -> core::fmt::Result {
        let v_be = self.fmt_string(self.v_be[0], self.v_be[1], widths[0], "vbe", idx);
        let v_bc = self.fmt_string(self.v_bc[0], self.v_bc[1], widths[1], "vbc", idx);
        let v_ce = self.fmt_string(self.v_ce[0], self.v_ce[1], widths[1], "vce", idx);

        write!(f, "{v_be}, {v_bc}, {v_ce},")
    }
}

#[cfg(test)]
mod geq_test {
    #![allow(unused)]
    use super::*;
    use mna::{DeviceVoltages, state2::{Circuit2, MnaState2}};

    #[test]
    fn bjt() {
        let mut c: Circuit2<GraphEq> = Circuit2::new(48e3);

        for _ in 0..48000 { c.process(0.0); }
        #[cfg(feature = "stats")] c.state.stats.reset_stats();

        let mut device_voltage = DeviceVoltages::<4, JunctionVoltage>::new("BjtVoltages2");

        let mut out_min = 1f64;
        let mut out_max = -1f64;

        const NUM_SAMPLE: usize = 48000;
        const FREQ: f64 = 2.0 * core::f64::consts::PI * 440.0;
        // const NUM_SAMPLE: usize = 2;

        for i in 0..NUM_SAMPLE {
            // let v_in = 0.0;
            let t = i as f64 / 48e3;
            let v_in = (FREQ * t).sin() * 50.0;
            let out = c.process(v_in);
            // println!("v_in: {v_in}");
            // println!("{:?}", c.state.a.c_inv.to_dense::<math::stack::matrix::Matrix<144, 12, 12>>());
            device_voltage.record(c.state.voltages());
            // println!("{device_voltage:?}");
            if out > out_max { out_max = out }
            if out < out_min { out_min = out }
        }
        #[cfg(feature = "stats")] c.state.stats.print_stats("post-eq", NUM_SAMPLE as f64);
        println!("> out_min: {out_min:.2e}, out_max: {out_max:.2e}");
        println!("{device_voltage:?}");
    }
}
