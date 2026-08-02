use mna::state2::*;
use mna::components::triode::*;
use mna::components::linear::{Potentiometer, VariResistor};

mna::build_nodes!(
    NodeId {
        N000, N001, N002, N003, N004,
        N005, N006, N007, N008, N009,
        N010, N011, N012, N013, N014,
        N015, N016, N017, N018, N019,
        N020, N021, N022, N023, N024,
        N025, N026, N027, N028, N029,
        N030, N031, N032, N033, N034,
        N035, N036, N037, N038, N039,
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
    pub bright: bool,
}

const TRIODE_NODES: [NodeId; 24] = [
    N001, N002, N003, // v1b
    N021, N022, N023, // v1a
    N008, N009, N010, // v2a
    N013, N014, N015, // v2b
    N026, N027, N028, // v3b
    N027, N029, N030, // v3a
    N032, N033, N034, // v4b
    N033, N029, N035, // v4a
];

#[inline]
fn v_g1<const N: usize>(x: &math::vector::VecF<N>) -> [f64; 4] {
    [x[N001 as usize], x[N021 as usize], x[N008 as usize], x[N013 as usize]]
}

#[inline]
fn v_g2<const N: usize>(x: &math::vector::VecF<N>) -> [f64; 4] {
    [x[N026 as usize], x[N027 as usize], x[N032 as usize], x[N033 as usize]]
}

#[inline]
fn v_p1<const N: usize>(x: &math::vector::VecF<N>) -> [f64; 4] {
    [x[N002 as usize], x[N022 as usize], x[N009 as usize], x[N014 as usize]]
}

#[inline]
fn v_p2<const N: usize>(x: &math::vector::VecF<N>) -> [f64; 4] {
    [x[N027 as usize], x[N029 as usize], x[N033 as usize], x[N029 as usize]]
}

#[inline]
fn v_k1<const N: usize>(x: &math::vector::VecF<N>) -> [f64; 4] {
    [x[N003 as usize], x[N023 as usize], x[N010 as usize], x[N015 as usize]]
}

#[inline]
fn v_k2<const N: usize>(x: &math::vector::VecF<N>) -> [f64; 4] {
    [x[N028 as usize], x[N030 as usize], x[N034 as usize], x[N035 as usize]]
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
            channel if (0..4).contains(&channel) => self.channel_tubes.update(model, channel),
            buffer if (4..8).contains(&buffer) => self.buffer_tubes.update(model, buffer - 4),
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
            } = TriodeSimdOutput::calc_x4(
                &self.channel_tubes,
                v_g1(&state.x),
                v_p1(&state.x),
                v_k1(&state.x),
            );
            for i in 0..4 {
                let offset = i * 3;
                let ng = TRIODE_NODES[offset] as usize;
                let np = TRIODE_NODES[offset + 1] as usize;
                let nk = TRIODE_NODES[offset + 2] as usize;
                state.stamp_current_source(ng, nk, ig_eq[i]);
                state.stamp_current_source(np, nk, ip_eq[i]);
                state.stamp_triode_conductance(
                    g_grid[i],
                    g_m[i],
                    g_plate[i],
                    det_inv[i],
                    i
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
            } = TriodeSimdOutput::calc_x4(
                &self.buffer_tubes,
                v_g2(&state.x),
                v_p2(&state.x),
                v_k2(&state.x),
            );
            for i in 0..4 {
                let offset = (i + 4) * 3;
                let ng = TRIODE_NODES[offset] as usize;
                let np = TRIODE_NODES[offset + 1] as usize;
                let nk = TRIODE_NODES[offset + 2] as usize;
                state.stamp_current_source(ng, nk, ig_eq[i]);
                state.stamp_current_source(np, nk, ip_eq[i]);
                state.stamp_triode_conductance(
                    g_grid[i],
                    g_m[i],
                    g_plate[i],
                    det_inv[i],
                    i + 4
                );
            }
        }
    }

    #[inline(always)]
    pub fn stamp_nl(&self, state: &mut <Self as MnaCircuit>::State) {
        for i in 0..4 {
            let offset = i * 3;
            let ng = TRIODE_NODES[offset] as usize;
            let np = TRIODE_NODES[offset + 1] as usize;
            let nk = TRIODE_NODES[offset + 2] as usize;

            let output = self.channel_tubes.calc(state.next_x[ng], state.next_x[np], state.next_x[nk], i);

            state.stamp_current_source(ng, nk, output.ig_eq);
            state.stamp_current_source(np, nk, output.ip_eq);
            state.stamp_triode_conductance(
                output.g_grid,
                output.g_m,
                output.g_plate,
                output.det_inv,
                i
            );
        }
        for i in 0..4 {
            let offset = (i + 4) * 3;
            let ng = TRIODE_NODES[offset] as usize;
            let np = TRIODE_NODES[offset + 1] as usize;
            let nk = TRIODE_NODES[offset + 2] as usize;

            let output = self.buffer_tubes.calc(state.next_x[ng], state.next_x[np], state.next_x[nk], i);

            state.stamp_current_source(ng, nk, output.ig_eq);
            state.stamp_current_source(np, nk, output.ip_eq);
            state.stamp_triode_conductance(
                output.g_grid,
                output.g_m,
                output.g_plate,
                output.det_inv,
                i + 4
            );
        }
    }
}

mna::build_capacitors2!(
    Capacitors, <Preamp as MnaCircuit>::State, ELEM, NODES, {
        c1: 1e-6           => (N003,),
        c2: 0.02e-6        => (N002, N005),
        c3: 0.002e-6       => (N005, N006),
        c_bright: 0.001e-6 => (N006, N007),
        c4: 1e-6           => (N010,),
        c5: 470e-12        => (N018, N019),
        c6: 0.02e-6        => (N009, N012),
        c7: 0.02e-6        => (N022, N024),
        c8: 120e-12        => (N024, N025),
        c9: 0.001e-6       => (N011, N014),
        c10: 0.02e-6       => (N014, N016),
        c11: 1e-6          => (N028,),
        c12: 1e-6          => (N031, N032),
        c13: 25e-6         => (N034,),
        c14: 470e-12       => (N035, N036),
        c15: 0.02e-6       => (N038, N041), // 0.02e-6
        c16: 0.02e-6       => (N040, N041), // 0.02e-6
        c17: 0.02e-6       => (N044, N045),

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

        v4b_cag: CAG       => (N033, N032),
        v4b_cak: CAK       => (N033, N034),
        v4b_cgk: CGK       => (N032, N034),

        v4a_cag: CAG       => (N029, N033),
        v4a_cak: CAK       => (N029, N035),
        v4a_cgk: CGK       => (N033, N035),

        // c36: 40e-6         => (N029,),
        // c37: 10e-6         => (N004,),
        // c38: 10e-6         => (N011,),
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
                r14: 39e3   => (N015,),
                r15: 100e3  => (N004, N022),
                r16: 2.2e3  => (N023,),
                r17: 2.2e6  => (N024, N025),
                r18: 330e3  => (N025,),
                r19: 100e3  => (N011, N014),
                r20: 2.2e6  => (N016,),
                r21: 220e3  => (N025, N026),
                r22: 220e3  => (N027, N029),
                r23: 1.8e3  => (N028,),
                r24: 2.2e3  => (N031,),
                r25: 100e3  => (N030, N031),
                r26: 1e6    => (N032,),
                r27: 2.2e3  => (N034,),
                r28: 220e3  => (N029, N033),
                r29: 100e3  => (N035,),
                r30: 47e3   => (N035, N041),
            }
        );
    }

    fn register_constant_state(&self, state: &mut Self::State) {
        state.constant_state_builder()
            .set_input_signal(N000 as usize)
            .set_power_supply(N004 as usize, 359.0)
            .set_power_supply(N011 as usize, 350.0)
            .set_power_supply(N029 as usize, 378.0)
            .stamp_triode_incident(N001 as usize, N002 as usize, N003 as usize) // v1b
            .stamp_triode_incident(N021 as usize, N022 as usize, N023 as usize) // v1a
            .stamp_triode_incident(N008 as usize, N009 as usize, N010 as usize) // v2a
            .stamp_triode_incident(N013 as usize, N014 as usize, N015 as usize) // v2b
            .stamp_triode_incident(N026 as usize, N027 as usize, N028 as usize) // v3b
            .stamp_triode_incident(N027 as usize, N029 as usize, N030 as usize) // v3a
            .stamp_triode_incident(N032 as usize, N033 as usize, N034 as usize) // v4b
            .stamp_triode_incident(N033 as usize, N029 as usize, N035 as usize) // v4a
            .stamp_switch_incident(N005 as usize, N017 as usize) // crunch
            .stamp_switch_incident(N017 as usize, N018 as usize) // bright
            .stamp_switch_incident(N019 as usize, N020 as usize) // clean
            .stamp_switch_incident_gnd(N013 as usize)            // clean
            .stamp_switch_incident(N016 as usize, N025 as usize) // od
            .stamp_switch_incident(N043 as usize, N044 as usize) // master normal
            .stamp_switch_incident(N042 as usize, N044 as usize) // master od
            .finish();
    }

    fn stamp_potentiometers(&self, state: &mut Self::State) {
        state.stamp_potentiometer_gnd(N019 as usize, N021 as usize, &self.gain1);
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
        state.update_switch(N019 as usize, N020 as usize, 2, !self.od);
        state.update_switch_gnd(N013 as usize, 3, !self.od);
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

    fn write(&self, f: &mut core::fmt::Formatter<'_>, idx: usize) -> core::fmt::Result {
        let idx = match idx {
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

        write!(f, "vg_{idx}_min: {:.2}, vg_{idx}_max: {:.2} ", self.v_g[0], self.v_g[1])?;
        write!(f, " | vp_{idx}_min: {:.2}, vp_{idx}_max: {:.2} ", self.v_p[0], self.v_p[1])?;
        write!(f, " | vk_{idx}_min: {:.2}, vk_{idx}_max: {:.2},", self.v_k[0], self.v_k[1])?;
        Ok(())
    }
}
