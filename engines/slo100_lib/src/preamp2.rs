use mna::state2::*;
use mna::components::triode::*;
use mna::components::linear::{Potentiometer, VariResistor};

use crate::consts::*;

mna::build_nodes!(
    NodeId {
        N001, N021, N008, N013, N026, N027,
        N002, N022, N009, N014,       N029,
        N003, N023, N010, N015, N028, N030,

        N000,
        N004, N005, N006, N007,
        N011, N012, N016, N017,
        N018, N019, N020, N024,
        N025,
        N031, N032, N033, N034,
        N035, N036, N037,

        N038, N039, N040,
    }
);

const NUM_NL: usize = 6 * 2;
const NODES: usize = NodeId::NODE_COUNT;
const SWITCHES: usize = 7;
const VS: usize = 4;
const ELEM: usize = NODES + SWITCHES + VS;

pub struct Preamp {
    capacitors: Box<Capacitors>,
    pub tubes: TubeDevices<6>,

    pub(crate) gain1: Potentiometer,
    pub(crate) gain2: Potentiometer,
    pub(crate) treble: Potentiometer,
    pub(crate) bass: VariResistor,
    pub(crate) mid: Potentiometer,
    pub(crate) master1: Potentiometer,
    pub(crate) master2: Potentiometer,

    pub od: bool,
    pub crunch: bool,
    pub bright: bool,
}

const PLATE_NODES: [NodeId; 6] = [
    N002, N022, N009, N014, N027, N029,
];

#[inline(always)]
fn v_p<const N: usize>(x: &math::vector::VecF<N>) -> [f64; 6] {
    [
        x[N002 as usize],
        x[N022 as usize],
        x[N009 as usize],
        x[N014 as usize],
        x[N027 as usize],
        x[N029 as usize]
    ]
}

impl Preamp {
    pub fn set_tube(&mut self, model: TriodeModel, idx: usize) {
        self.tubes.update(model, idx);
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    pub fn stamp_nl_neon(&self, state: &mut <Self as MnaCircuit>::State) {
        {
            let TriodeSimdOutput {
                ig_eq,
                ip_eq,
                g_grid,
                g_m,
                g_plate,
                det_inv,
            } = TriodeSimdOutput::calc_x6_ptr(
                &self.tubes,
                state.next_x.ptr(N001 as usize),
                v_p(&state.next_x).as_ptr(),
                state.next_x.ptr(N003 as usize),
            );
            for i in 0..6 {
                let ng = i;
                let np = PLATE_NODES[i] as usize;
                let nk = i + 11;
                state.stamp_current_source(ng, nk, ig_eq[i]);
                state.stamp_current_source(np, nk, ip_eq[i]);
                state.stamp_triode_conductance(
                    g_grid[i],
                    g_m[i],
                    g_plate[i],
                    det_inv[i],
                );
            }
        }
    }

    #[inline(always)]
    pub fn stamp_nl(&self, state: &mut <Self as MnaCircuit>::State) {
        for i in 0..6 {
            let ng = i;
            let np = PLATE_NODES[i] as usize;
            let nk = i + 11;

            let output = self.tubes.calc(state.next_x[ng], state.next_x[np], state.next_x[nk], i);

            state.stamp_current_source(ng, nk, output.ig_eq);
            state.stamp_current_source(np, nk, output.ip_eq);
            state.stamp_triode_conductance(
                output.g_grid,
                output.g_m,
                output.g_plate,
                output.det_inv,
            );
        }
    }
}

mna::build_capacitors2!(
    #[doc = "On some schematics [`c13`](Self::c13) is omitted, or use 1e-6"]
    Capacitors, <Preamp as MnaCircuit>::State, ELEM, NODES, {
        c1: 1e-6           => (N003,),
        c2: 0.022e-6       => (N002, N005),
        c3: 2.2e-9         => (N005, N006),
        c_gain2: 1e-9      => (N006, N007),
        c4: 1e-6           => (N010,),
        c5: 470e-12        => (N018, N019),
        c6: 0.022e-6       => (N009, N012),
        c7: 0.022e-6       => (N022, N024),
        c8: 120e-12        => (N024, N025),
        c9: 1e-9           => (N011, N014),
        c10: 0.022e-6      => (N014, N016),
        c11: 1e-6          => (N028,),
        c14: 470e-12       => (N031, N032),
        c15: 0.022e-6      => (N034, N037),
        c16: 0.022e-6      => (N036, N037),
        // c17: 0.022e-6      => (N040, N041),

        v1b_cag: CAG       => (N002, N001),
        v1b_cak: CAK       => (N002, N003),
        v1b_cgk: CGK       => (N001, N003),

        v1a_cag: CAG       => (N022, N021),
        v1a_cak: CAK       => (N022, N023),
        v1a_cgk: CGK       => (N021, N023),

        v2a_cag: CAG       => (N009, N008),
        v2a_cak: CAK       => (N009, N010),
        v2a_cgk: CGK       => (N008, N010),

        v2b_cag: CAG       => (N014, N013),
        v2b_cak: CAK       => (N014, N015),
        v2b_cgk: CGK       => (N013, N015),

        v3b_cag: CAG       => (N027, N026),
        v3b_cak: CAK       => (N027, N028),
        v3b_cgk: CGK       => (N026, N028),

        v3a_cag: CAG       => (N029, N027),
        v3a_cak: CAK       => (N029, N030),
        v3a_cgk: CGK       => (N027, N030),
    }
);

impl MnaCircuit for Preamp {
    type State = NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL>;

    fn new(sample_rate: f64) -> Self {
        Self {
            capacitors: Box::new(Capacitors::new(sample_rate)),
            tubes: TubeDevices::new([TriodeModel::Rsd1; 6]),

            gain1: Potentiometer::new(GAIN, 0.65),
            gain2: Potentiometer::new(GAIN, 0.7),
            treble: Potentiometer::new(TREBLE, 0.7),
            bass: VariResistor::new(BASS, 0.5),
            mid: Potentiometer::new(MID, 0.4),
            master1: Potentiometer::new(MASTER, 0.5),
            master2: Potentiometer::new(MASTER, 0.5),
            od: true,
            crunch: true,
            bright: true,
        }
    }

    fn update_sample_rate(&mut self, new: f64, old: f64, state: &mut Self::State) {
        self.capacitors.update_sample_rate(new, old, state);
    }

    fn stamp_linear_components(&self, state: &mut Self::State) {
        self.capacitors.stamp(state);
        mna::build_resistor!(
            ELEM, NODES, state, {
                r1: 1e6     => (N000,),
                r2: 68e3    => (N000, N001),
                r3: 1.8e3   => (N003,),
                r4: 220e3   => (N002, N004),
                r5: 470e3   => (N005, N006),
                r6: 470e3   => (N005, N017),
                r7: 39e3    => (N020,),
                r8: 470e3   => (N007, N008),
                r9: 1.8e3   => (N010,),
                r10: 470e3  => (N017, N019),
                r11: 100e3  => (N009, N011),
                r12: 470e3  => (N012, N013),
                r13: 1e6    => (N013,),
                r14: 39e3   => (N015,),      // JCM800 uses 10k instead of 39k
                r15: 100e3  => (N004, N022),
                r16: 2.2e3  => (N023,),
                r17: 2.2e6  => (N024, N025),
                r18: 330e3  => (N025,),
                r19: 100e3  => (N011, N014),
                r20: 2.2e6  => (N016,),
                r21: 220e3  => (N025, N026),
                r22: 220e3  => (N027, N029),
                r23: 1.8e3  => (N028,),
                r24: 22e3   => (N030, N031),
                r25: 82e3   => (N031,),
                r30: 47e3   => (N031, N037),
            }
        );
    }

    fn register_constant_state(&self, state: &mut Self::State) {
        let mut builder = state.constant_state_builder();
        // state.constant_state_builder()
        builder.set_input_signal(N000 as usize)
            .set_power_supply(N004 as usize, VA)
            .set_power_supply(N011 as usize, VB)
            .set_power_supply(N029 as usize, VC)
            .stamp_triode_incident(N001 as usize, N002 as usize, N003 as usize) // v1b
            .stamp_triode_incident(N021 as usize, N022 as usize, N023 as usize) // v1a
            .stamp_triode_incident(N008 as usize, N009 as usize, N010 as usize) // v2a
            .stamp_triode_incident(N013 as usize, N014 as usize, N015 as usize) // v2b
            .stamp_triode_incident(N026 as usize, N027 as usize, N028 as usize) // v3b
            .stamp_triode_incident(N027 as usize, N029 as usize, N030 as usize) // v3a
            .stamp_switch_incident(N005 as usize, N017 as usize)  // crunch
            .stamp_switch_incident(N017 as usize, N018 as usize)  // bright
            .stamp_switch_incident(N019 as usize, N020 as usize)  // clean
            .stamp_switch_incident_gnd(N013 as usize)             // clean
            .stamp_switch_incident(N016 as usize, N025 as usize)  // od
            .stamp_switch_incident(N039 as usize, N040 as usize)  // master normal
            .stamp_switch_incident(N038 as usize, N040 as usize); // master od
        builder.finish();
    }

    fn stamp_potentiometers(&self, state: &mut Self::State) {
        state.stamp_potentiometer_gnd(N019 as usize, N021 as usize, &self.gain1);
        state.stamp_potentiometer_gnd(N006 as usize, N007 as usize, &self.gain2);
        state.stamp_potentiometer(N032 as usize, N033 as usize, N034 as usize, &self.treble);
        state.stamp_vari_resistor(N034 as usize, N035 as usize, &self.bass);
        state.stamp_potentiometer_gnd(N035 as usize, N036 as usize, &self.mid);
        state.stamp_potentiometer_gnd(N033 as usize, N039 as usize, &self.master1);
        state.stamp_potentiometer_gnd(N033 as usize, N038 as usize, &self.master2);
    }

    fn update_switches(&self, state: &mut Self::State) {
        state.update_switch(N005 as usize, N017 as usize, 0, self.crunch & !self.od);
        state.update_switch(N017 as usize, N018 as usize, 1, self.bright & !self.od);
        state.update_switch(N019 as usize, N020 as usize, 2, (!self.crunch ^ self.od) | self.od);
        state.update_switch_gnd(N013 as usize, 3, !self.od);
        state.update_switch(N016 as usize, N025 as usize, 4, self.od);
        state.update_switch(N039 as usize, N040 as usize, 5, !self.od);
        state.update_switch(N038 as usize, N040 as usize, 6, self.od);
    }

    fn stamp_reactive_state(&self, state: &mut Self::State) {
        self.capacitors.stamp_z_state(state);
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
        state.get_voltage(N040 as usize)
    }
}

#[derive(Clone, Copy)]
pub struct TubeVoltage {
    v_g: [f64; 2],
    v_p: [f64; 2],
    v_k: [f64; 2],
}

impl mna::VoltageRecorder for TubeVoltage {
    fn new() -> Self {
        Self {
            // min, max
            v_g: [300.0, -300.0],
            v_p: [300.0, -300.0],
            v_k: [300.0, -300.0],
        }
    }

    fn variable_counts() -> usize {
        3
    }

    fn record(&mut self, v: &[f64], idx: usize) {
        let v_g = v[idx];
        let v_p = v[PLATE_NODES[idx] as usize];
        let v_k = v[idx + 11];

        if v_g < self.v_g[0] { self.v_g[0] = v_g }
        if v_g > self.v_g[1] { self.v_g[1] = v_g }
        if v_p < self.v_p[0] { self.v_p[0] = v_p }
        if v_p > self.v_p[1] { self.v_p[1] = v_p }
        if v_k < self.v_k[0] { self.v_k[0] = v_k }
        if v_k > self.v_k[1] { self.v_k[1] = v_k }
    }

    fn fmt_width(&self, widths: &mut [usize]) {
        let v_g = self.v_g.iter().fold(0usize, |dv, v| dv.max(self.fmt_space(*v)));
        let v_p = self.v_p.iter().fold(0usize, |dv, v| dv.max(self.fmt_space(*v)));
        let v_k = self.v_k.iter().fold(0usize, |dv, v| dv.max(self.fmt_space(*v)));
        widths[0] = widths[0].max(v_g);
        widths[1] = widths[1].max(v_p);
        widths[2] = widths[2].max(v_k);
    }

    fn write(&self, f: &mut core::fmt::Formatter<'_>, widths: &[usize], idx: usize) -> core::fmt::Result {
        let suffix = match idx {
            0 => "1b",
            1 => "1a",
            2 => "2a",
            3 => "2b",
            4 => "3b",
            5 => "3a",
            _ => "00",
        };

        let v_g = self.fmt_string(self.v_g[0], self.v_g[1], widths[0], "vg", suffix);
        let v_p = self.fmt_string(self.v_p[0], self.v_p[1], widths[1], "vp", suffix);
        let v_k = self.fmt_string(self.v_k[0], self.v_k[1], widths[2], "vk", suffix);

        write!(f, "{v_g}, {v_p}, {v_k},")
    }
}
