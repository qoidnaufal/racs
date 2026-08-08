use mna::state2::*;
use mna::components::triode::*;
use mna::components::linear::{Potentiometer, VariResistor};

const VA: f64 = 339.0;
const VB: f64 = 347.0;
const VC: f64 = 366.0;
// const VD: f64 = 478.0;
// const VE: f64 = 480.0;

mna::build_nodes!(
    NodeId {
        G01B, G01A, G02A, G02B,
        P01B, P01A, P02A, P02B,
        K01B, K01A, K02A, K02B,

        G03B, G03A, G04B, G04A,
        P03A,
        K03B, K03A, K04B, K04A,

        N000,
        N004, N005, N006, N007,
        N011, N012, N016, N017,
        N018, N019, N020, N024,
        N025,
        N031, N036, N037, N038, N039,
        N040, N041, N042, N043, N044,
        N045,
    }
);

const NUM_NL: usize = 8 * 2;
const NODES: usize = NodeId::NODE_COUNT;
const SWITCHES: usize = 7;
const VS: usize = 4;
const ELEM: usize = NODES + SWITCHES + VS;

pub struct Preamp {
    capacitors: Box<Capacitors>,
    pub channel_tubes: TubeDevices<4>,
    pub buffer_tubes: TubeDevices<4>,

    gain1: Potentiometer,
    gain2: Potentiometer,
    treble: Potentiometer,
    bass: VariResistor,
    mid: Potentiometer,
    master1: Potentiometer,
    master2: Potentiometer,

    pub od: bool,
    pub crunch: bool,
    // pub clean: bool,
    pub bright: bool,
}

const TRIODE_NODES: [NodeId; 24] = [
    G01B, P01B, K01B, // v1b
    G01A, P01A, K01A, // v1a
    G02A, P02A, K02A, // v2a
    G02B, P02B, K02B, // v2b
    G03B, G03A, K03B, // v3b
    G03A, P03A, K03A, // v3a
    G04B, G04A, K04B, // v4b
    G04A, P03A, K04A, // v4a
];

#[inline]
fn v_p2<const N: usize>(x: &math::vector::VecF<N>) -> [f64; 4] {
    [x[G03A as usize], x[P03A as usize], x[G04A as usize], x[P03A as usize]]
}

impl Preamp {
    pub fn set_gain1(&mut self, scale: f64) {
        self.gain1.update(GAIN, scale);
    }

    pub fn set_gain2(&mut self, scale: f64) {
        self.gain2.update(GAIN, scale);
    }

    pub fn set_bass(&mut self, scale: f64) {
        self.bass.update(BASS, scale);
    }

    pub fn set_mid(&mut self, scale: f64) {
        self.mid.update(MID, scale);
    }

    pub fn set_treble(&mut self, scale: f64) {
        self.treble.update(TREBLE, scale);
    }

    pub fn set_master1(&mut self, scale: f64) {
        self.master1.update(MASTER, scale);
    }

    pub fn set_master2(&mut self, scale: f64) {
        self.master2.update(MASTER, scale);
    }

    pub fn set_presence(&mut self, scale: f64) {
        let _ = scale;
    }

    pub fn toggle_od(&mut self, active: bool) {
        self.od = active;
    }

    pub fn toggle_crunch(&mut self, active: bool) {
        self.crunch = active;
    }

    pub fn toggle_bright(&mut self, active: bool) {
        self.bright = active;
    }

    pub fn set_tube(&mut self, model: TriodeModel, idx: usize) {
        match idx {
            0..4 => self.channel_tubes.update(model, idx),
            4..8 => self.buffer_tubes.update(model, idx - 4),
            _ => {}
        }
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
            } = TriodeSimdOutput::calc_x4_ptr(
                &self.channel_tubes,
                state.next_x.ptr(G01B as usize),
                state.next_x.ptr(P01B as usize),
                state.next_x.ptr(K01B as usize),
            );
            for i in 0..4 {
                let ng = i;
                let np = i + 4;
                let nk = i + 8;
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
        {
            let TriodeSimdOutput {
                ig_eq,
                ip_eq,
                g_grid,
                g_m,
                g_plate,
                det_inv,
            } = TriodeSimdOutput::calc_x4_ptr(
                &self.buffer_tubes,
                state.next_x.ptr(G03B as usize),
                v_p2(&state.next_x).as_ptr(),
                state.next_x.ptr(K03B as usize),
            );
            for i in 0..4 {
                let ng = i + 12;
                let np = TRIODE_NODES[(i + 4) * 3 + 1] as usize;
                let nk = i + 17;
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
        for i in 0..4 {
            let ng = i;
            let np = i + 4;
            let nk = i + 8;

            let output = self.channel_tubes.calc(state.next_x[ng], state.next_x[np], state.next_x[nk], i);

            state.stamp_current_source(ng, nk, output.ig_eq);
            state.stamp_current_source(np, nk, output.ip_eq);
            state.stamp_triode_conductance(
                output.g_grid,
                output.g_m,
                output.g_plate,
                output.det_inv,
            );
        }
        for i in 0..4 {
            let ng = i + 12;
            let np = TRIODE_NODES[(i + 4) * 3 + 1] as usize;
            let nk = i + 17;

            let output = self.buffer_tubes.calc(state.next_x[ng], state.next_x[np], state.next_x[nk], i);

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
        c1: 1e-6           => (K01B,),
        c2: 0.022e-6       => (P01B, N005),
        c3: 2.2e-9         => (N005, N006),
        c_gain2: 1e-9      => (N006, N007),
        c4: 1e-6           => (K02A,),
        c5: 470e-12        => (N018, N019),
        c6: 0.022e-6       => (P02A, N012),
        c7: 0.022e-6       => (P01A, N024),
        c8: 120e-12        => (N024, N025),
        c9: 1e-9           => (N011, P02B),
        c10: 0.022e-6      => (P02B, N016),
        c11: 1e-6          => (K03B,),
        c12: 1e-6          => (N031, G04B),
        #[doc = "use 25e-6 or 1e-6"]
        c13: 1e-6          => (K04B,),
        c14: 470e-12       => (K04A, N036),
        c15: 0.022e-6      => (N038, N041), // 0.02e-6
        c16: 0.022e-6      => (N040, N041), // 0.02e-6
        c17: 0.022e-6      => (N044, N045),

        v1b_cag: CAG       => (P01B, G01B),
        v1b_cak: CAK       => (P01B, K01B),
        v1b_cgk: CGK       => (G01B, K01B),

        v1a_cag: CAG       => (P01A, G01A),
        v1a_cak: CAK       => (P01A, K01A),
        v1a_cgk: CGK       => (G01A, K01A),

        v2a_cag: CAG       => (P02A, G02A),
        v2a_cak: CAK       => (P02A, K02A),
        v2a_cgk: CGK       => (G02A, K02A),

        v2b_cag: CAG       => (P02B, G02B),
        v2b_cak: CAK       => (P02B, K02B),
        v2b_cgk: CGK       => (G02B, K02B),

        v3b_cag: CAG       => (G03A, G03B),
        v3b_cak: CAK       => (G03A, K03B),
        v3b_cgk: CGK       => (G03B, K03B),

        v3a_cag: CAG       => (P03A, G03A),
        v3a_cak: CAK       => (P03A, K03A),
        v3a_cgk: CGK       => (G03A, K03A),

        v4b_cag: CAG       => (G04A, G04B),
        v4b_cak: CAK       => (G04A, K04B),
        v4b_cgk: CGK       => (G04B, K04B),

        v4a_cag: CAG       => (P03A, G04A),
        v4a_cak: CAK       => (P03A, K04A),
        v4a_cgk: CGK       => (G04A, K04A),
    }
);

const GAIN: f64 = 500e3;
const TREBLE: f64 = 250e3;
const BASS: f64 = 1e6;
const MID: f64 = 25e3;
const MASTER: f64 = 1e6;

impl MnaCircuit for Preamp {
    type State = NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL>;

    fn new(sample_rate: f64) -> Self {
        Self {
            capacitors: Box::new(Capacitors::new(sample_rate)),
            channel_tubes: TubeDevices::new([TriodeModel::Rsd1; 4]),
            buffer_tubes: TubeDevices::new([TriodeModel::Rsd1; 4]),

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
                r2: 68e3    => (N000, G01B),
                r3: 1.8e3   => (K01B,),
                r4: 220e3   => (P01B, N004),
                r5: 470e3   => (N005, N006),
                r6: 470e3   => (N005, N017),
                r7: 39e3    => (N020,),
                r8: 470e3   => (N007, G02A),
                r9: 1.8e3   => (K02A,),
                r10: 470e3  => (N017, N019),
                r11: 100e3  => (P02A, N011),
                r12: 470e3  => (N012, G02B),
                r13: 1e6    => (G02B,),
                r14: 39e3   => (K02B,),      // JCM800 uses 10k instead of 39k
                r15: 100e3  => (N004, P01A),
                r16: 2.2e3  => (K01A,),
                r17: 2.2e6  => (N024, N025),
                r18: 330e3  => (N025,),      // on some schematic, this doesn't exist?
                r19: 100e3  => (N011, P02B),
                r20: 2.2e6  => (N016,),
                r21: 220e3  => (N025, G03B),
                r22: 220e3  => (G03A, P03A),
                r23: 1.8e3  => (K03B,),
                r24: 1e3    => (N031,),      // 2.2e3 or 1e3 or 680.0
                r25: 100e3  => (K03A, N031),
                r26: 1e6    => (G04B,),
                r27: 2.2e3  => (K04B,),
                r28: 220e3  => (P03A, G04A),
                r29: 100e3  => (K04A,),
                r30: 47e3   => (K04A, N041),
            }
        );
    }

    fn register_constant_state(&self, state: &mut Self::State) {
        let mut builder = state.constant_state_builder();
        // state.constant_state_builder()
        builder.set_input_signal(N000 as usize)
            .set_power_supply(N004 as usize, VA)
            .set_power_supply(N011 as usize, VB)
            .set_power_supply(P03A as usize, VC)
            .stamp_triode_incident(G01B as usize, P01B as usize, K01B as usize) // v1b
            .stamp_triode_incident(G01A as usize, P01A as usize, K01A as usize) // v1a
            .stamp_triode_incident(G02A as usize, P02A as usize, K02A as usize) // v2a
            .stamp_triode_incident(G02B as usize, P02B as usize, K02B as usize) // v2b
            .stamp_triode_incident(G03B as usize, G03A as usize, K03B as usize) // v3b
            .stamp_triode_incident(G03A as usize, P03A as usize, K03A as usize) // v3a
            .stamp_triode_incident(G04B as usize, G04A as usize, K04B as usize) // v4b
            .stamp_triode_incident(G04A as usize, P03A as usize, K04A as usize) // v4a
            .stamp_switch_incident(N005 as usize, N017 as usize) // crunch
            .stamp_switch_incident(N017 as usize, N018 as usize) // bright
            .stamp_switch_incident(N019 as usize, N020 as usize) // clean
            .stamp_switch_incident_gnd(G02B as usize)            // clean
            .stamp_switch_incident(N016 as usize, N025 as usize) // od
            .stamp_switch_incident(N043 as usize, N044 as usize) // master normal
            .stamp_switch_incident(N042 as usize, N044 as usize); // master od
        builder.finish();
    }

    fn stamp_potentiometers(&self, state: &mut Self::State) {
        state.stamp_potentiometer_gnd(N019 as usize, G01A as usize, &self.gain1);
        state.stamp_potentiometer_gnd(N006 as usize, N007 as usize, &self.gain2);
        state.stamp_potentiometer(N036 as usize, N037 as usize, N038 as usize, &self.treble);
        state.stamp_vari_resistor(N038 as usize, N039 as usize, &self.bass);
        state.stamp_potentiometer_gnd(N039 as usize, N040 as usize, &self.mid);
        state.stamp_potentiometer_gnd(N037 as usize, N043 as usize, &self.master1);
        state.stamp_potentiometer_gnd(N037 as usize, N042 as usize, &self.master2);
    }

    fn update_switches(&self, state: &mut Self::State) {
        state.update_switch(N005 as usize, N017 as usize, 0, self.crunch & !self.od);
        state.update_switch(N017 as usize, N018 as usize, 1, self.bright & !self.od);
        state.update_switch(N019 as usize, N020 as usize, 2, (!self.crunch ^ self.od) | self.od);
        state.update_switch_gnd(G02B as usize, 3, !self.od);
        state.update_switch(N016 as usize, N025 as usize, 4, self.od);
        state.update_switch(N043 as usize, N044 as usize, 5, !self.od);
        state.update_switch(N042 as usize, N044 as usize, 6, self.od);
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
        state.get_voltage(N045 as usize)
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
        let v_g = v[TRIODE_NODES[idx * 3] as usize];
        let v_p = v[TRIODE_NODES[idx * 3 + 1] as usize];
        let v_k = v[TRIODE_NODES[idx * 3 + 2] as usize];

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
            6 => "4b",
            7 => "4a",
            _ => "00",
        };

        let v_g = self.fmt_string(self.v_g[0], self.v_g[1], widths[0], "vg", suffix);
        let v_p = self.fmt_string(self.v_p[0], self.v_p[1], widths[1], "vp", suffix);
        let v_k = self.fmt_string(self.v_k[0], self.v_k[1], widths[2], "vk", suffix);

        write!(f, "{v_g}, {v_p}, {v_k},")
    }
}
