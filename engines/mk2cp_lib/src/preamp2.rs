use mna::state2::*;
use mna::components::triode::*;
use mna::components::linear::{Potentiometer, VariResistor};

mna::build_nodes!(
    NodeId {
        // 1a   1b    3b    4a    2a    2b
        N000, N013, N019, N023, N030, N037, // grids
        N001, N014, N020, N024, N031, N038, // anodes
        N002, N015, N021, N025, N032, N039, // cathodes

        N003, N004, N005,
        N006, N007, N008,
        N009, N011,

        N010, // ve
        N027, // vc
        N043, // preamp output

        N016, N017, N018,
        N022, N026, N028,
        N029, N033, N034,
        N035, N036, N040,
        // N042, // drop the output voltage
    }
);

const NUM_NL: usize = 6 * 2;
const NODES: usize = NodeId::NODE_COUNT;
const SWITCHES: usize = 8;
const VS: usize = 3;
const ELEM: usize = NODES + SWITCHES + VS;

pub struct Preamp {
    capacitors: Box<Capacitors>,

    vol: Potentiometer,
    treble: Potentiometer,
    bass: VariResistor,
    mid: VariResistor,
    lead_drive: Potentiometer,
    lead_master: VariResistor,
    master: VariResistor,

    pub bass_shift: bool,
    pub treble_shift: bool,
    pub bright: bool,
    pub lead: bool,
    pub bright_lead: bool,
    pub deep: bool,

    pub tubes: TubeDevices<6>,
}

impl Preamp {
    /// val between 0-1
    pub fn set_volume1(&mut self, scale: f64) {
        self.vol.update(R_VOL1, scale);
    }

    /// val between 0-1
    pub fn set_treble(&mut self, scale: f64) {
        self.treble.update(R_TREBLE, scale);
    }

    /// val between 0-1
    pub fn set_bass(&mut self, scale: f64) {
        self.bass.update(R_BASS, scale);
    }

    /// val between 0-1
    pub fn set_middle(&mut self, scale: f64) {
        self.mid.update(R_MID, scale);
    }

    pub fn set_lead_drive(&mut self, val: f64) {
        self.lead_drive.update(R_GAIN, val);
    }

    pub fn set_master(&mut self, val: f64) {
        self.master.update(R_MASTER, val);
    }

    pub fn set_lead_master(&mut self, val: f64) {
        self.lead_master.update(R_LEAD_MASTER, val);
    }

    pub fn bass_shift(&mut self, active: bool) {
        self.bass_shift = active
    }

    pub fn treble_shift(&mut self, active: bool) {
        self.treble_shift = active
    }

    pub fn rhythm_bright(&mut self, active: bool) {
        self.bright = active
    }

    pub fn lead_channel(&mut self, active: bool) {
        self.lead = active;
    }

    pub fn lead_bright(&mut self, active: bool) {
        self.bright_lead = active;
    }

    pub fn deep(&mut self, active: bool) {
        self.deep = active
    }

    pub fn set_tube(&mut self, model: TriodeModel, idx: usize) {
        self.tubes.update(model, idx);
    }

    pub fn set_v1a(&mut self, model: TriodeModel) {
        self.tubes.update(model, 0);
    }

    pub fn set_v1b(&mut self, model: TriodeModel) {
        self.tubes.update(model, 1);
    }

    pub fn set_v3b(&mut self, model: TriodeModel) {
        self.tubes.update(model, 2);
    }

    pub fn set_v4a(&mut self, model: TriodeModel) {
        self.tubes.update(model, 3);
    }

    pub fn set_v2b(&mut self, model: TriodeModel) {
        self.tubes.update(model, 4);
    }

    pub fn set_v2a(&mut self, model: TriodeModel) {
        self.tubes.update(model, 5);
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    pub fn stamp_nl_neon(&self, state: &mut <Self as MnaCircuit>::State) {
        let TriodeSimdOutput {
            ig_eq,
            ip_eq,
            g_grid,
            g_m,
            g_plate,
            det_inv,
        } = TriodeSimdOutput::calc_x6_ptr(
            &self.tubes,
            state.next_x.ptr(N000 as usize),
            state.next_x.ptr(N001 as usize),
            state.next_x.ptr(N002 as usize),
        );
        for i in 0..6 {
            let ng = i;
            let np = ng + 6;
            let nk = ng + 12;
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

    #[inline(always)]
    pub fn stamp_nl(&self, state: &mut <Self as MnaCircuit>::State) {
        for i in 0..6 {
            let ng = i;
            let np = ng + 6;
            let nk = ng + 12;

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
    #[doc = "Feedback capacitors on v4a (c20b) & v2b (c30) would make the sounds darker,
        since they would roll off high end.
        Bypass capacitors for v1a (c3), v1b (c9), and v2b (c31) should use 22e-6.
        15e-6 capacitors would make the sound too thin"
    ]
    Capacitors, <Preamp as MnaCircuit>::State, ELEM, NODES, {
        c2: 0.47e-6       => (N002,),
        #[doc = "use 15e-6 or 22e-6"]
        c3: 22e-6         => (N002, N003),
        c4: 0.047e-6      => (N004, N009),
        c5: 0.1e-6        => (N004, N008),
        c6: 250e-12       => (N001, N006),
        c7: 750e-12       => (N001, N005),
        #[doc = "use 15e-6 or 22e-6. On mark V, 15e-6 is used and in parallel with 0.47e-6"]
        c9: 22e-6         => (N015,),
        // c9b: 0.47e-6      => (N015,),
        c_bright: 120e-12 => (N011, N013),

        v1a_cag: CAG      => (N001, N000),
        v1a_cak: CAK      => (N001, N002),
        v1a_cgk: CGK      => (N000, N002),

        v1b_cag: CAG      => (N014, N013),
        v1b_cak: CAK      => (N014, N015),
        v1b_cgk: CGK      => (N013, N015),

        c10: 0.047e-6     => (N014, N016),
        c11: 20e-12       => (N016, N030),
        c12: 47e-12       => (N030,),

        #[doc = "v3b feedback cap"]
        c14: 120e-12      => (N021, N019),
        c15: 2.2e-6       => (N021,),
        c17: 0.022e-6     => (N020, N022),
        c8: 1000e-12     => (N023,),
        // c19: 1000e-12     => (N010, N024), // delete on simulclass (?)
        // c19: 1000e-12     => (N027, N024), // delete on simulclass (?)
        #[doc = "Lead Bright capacitor"]
        c20: 0.22e-6      => (N025, N026),
        // /// v4a feedback cap (exist on mark v)
        // c20b: 120e-12     => (N023, N025),
        c21: 0.047e-6     => (N024, N028),
        c22: 250e-12      => (N028, N029),
        c23: 500e-12      => (N029,),

        v3b_cag: CAG      => (N020, N019),
        v3b_cak: CAK      => (N020, N021),
        v3b_cgk: CGK      => (N019, N021),

        v4a_cag: CAG      => (N024, N023),
        v4a_cak: CAK      => (N024, N025),
        v4a_cgk: CGK      => (N023, N025),

        // /// ADDITIONAL bypass cap for v2a (15e-6 / 2.2e-6)
        // c24: 15e-6        => (N032,),
        c26: 0.047e-6     => (N031, N033),
        // /// v2b feedback cap
        // c30: 120e-12      => (N037, N039),
        #[doc = "Pull Deep capacitor. Use 15e-6 or 22e-6"]
        c31: 22e-6        => (N039, N040),
        c32: 0.47e-6      => (N039,),
        #[doc = "output capacitor"]
        c33: 0.047e-6     => (N038, N043),
        // c33: 0.047e-6     => (N038, N042),

        v2a_cag: CAG      => (N031, N030),
        v2a_cak: CAK      => (N031, N032),
        v2a_cgk: CGK      => (N030, N032),

        v2b_cag: CAG      => (N038, N037),
        v2b_cak: CAK      => (N038, N039),
        v2b_cgk: CGK      => (N037, N039),
    }
);

const R_VOL1: f64 = 1e6;
const R_BASS: f64 = 250e3;
const R_MID: f64 = 10e3;
const R_TREBLE: f64 = 250e3;
const R_GAIN: f64 = 1e6;
const R_MASTER: f64 = 100e3;
const R_LEAD_MASTER: f64 = 100e3;

impl MnaCircuit for Preamp {
    type State = NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL>;

    fn new(sample_rate: f64) -> Self {
        Self {
            capacitors: Box::new(Capacitors::new(sample_rate)),
            vol: Potentiometer::new(R_VOL1, 0.702),
            treble: Potentiometer::new(R_TREBLE, 0.743),
            bass: VariResistor::new(R_BASS, 0.197),
            mid: VariResistor::new(R_MID, 0.331),
            master: VariResistor::new(R_MASTER, 0.318),
            lead_drive: Potentiometer::new(R_GAIN, 0.63),
            lead_master: VariResistor::new(R_LEAD_MASTER, 0.291),
            bass_shift: false,
            treble_shift: true,
            bright: true,
            lead: true,
            bright_lead: true,
            deep: true,
            tubes: TubeDevices::new([TriodeModel::Rsd1; 6]),
        }
    }

    fn update_sample_rate(&mut self, new: f64, old: f64, state: &mut Self::State) {
        self.capacitors.update_sample_rate(new, old, state);
    }

    fn stamp_linear_components(&self, state: &mut Self::State) {
        self.capacitors.stamp(state);
        mna::build_resistor!(
            ELEM, NODES, state, {
                r1: 1e6    => (N000,),
                r2: 1.5e3  => (N002,),
                r3: 15e3   => (N003,),
                r4: 150e3  => (N010, N001),
                r5: 100e3  => (N001, N004),
                r6: 10e6   => (N005, N006),
                r8: 100e3  => (N010, N014),
                r9: 1.5e3  => (N015,),

                r10: 100e3 => (N016,),
                r11: 3.3e6 => (N016, N030),
                r12: 680e3 => (N030,),

                r13: 680e3 => (N017, N018),
                r14: 475e3 => (N019,),
                r15: 1.5e3 => (N021,),
                r16: 82e3  => (N010, N020),
                // r16: 82e3  => (N027, N020),
                r17: 270e3 => (N022, N023),
                r18: 68e3  => (N023,),
                r19: 274e3 => (N010, N024),
                // r19: 270e3 => (N027, N024),
                r20: 15e3  => (N026,),       // 15e3 / 6.8e3 / (22e3) mark iv
                r21: 3.3e3 => (N025,),
                r22: 220e3 => (N028, N029),
                r23: 100e3 => (N029,),

                r24: 1.5e3 => (N032,),      // v2a cathode
                r25: 100e3 => (N027, N031),
                r26: 47e3  => (N033, N034),
                r27: 150e3 => (N034, N036),
                r28: 3.3e3 => (N036, N037), // 2.2k or 3.3k
                r29: 4.7e3 => (N036,),
                r30: 47e3  => (N037,),
                r31: 15e3  => (N040,),      // r_deep -> 68k or 15k
                r32: 1e3   => (N039,),      // v2b cathode -> 1k or 680
                r33: 120e3 => (N027, N038),

                // r34: 15e3  => (N042, N043), // drop the output voltage
            }
        );
    }

    fn register_constant_state(&self, state: &mut Self::State) {
        let mut builder = state.constant_state_builder();
        builder.set_input_signal(N000 as usize)
            .stamp_triode_incident(N000 as usize, N001 as usize, N002 as usize)
            .stamp_triode_incident(N013 as usize, N014 as usize, N015 as usize)
            .stamp_triode_incident(N019 as usize, N020 as usize, N021 as usize)
            .stamp_triode_incident(N023 as usize, N024 as usize, N025 as usize)
            .stamp_triode_incident(N030 as usize, N031 as usize, N032 as usize)
            .stamp_triode_incident(N037 as usize, N038 as usize, N039 as usize)
            .set_power_supply(N010 as usize, crate::VE)
            .set_power_supply(N027 as usize, crate::VC)
            .stamp_switch_incident(N007 as usize, N011 as usize)
            .stamp_switch_incident_gnd(N003 as usize)
            .stamp_switch_incident(N005 as usize, N006 as usize)
            .stamp_switch_incident(N016 as usize, N017 as usize)
            .stamp_switch_incident(N029 as usize, N030 as usize)
            .stamp_switch_incident_gnd(N035 as usize)
            .stamp_switch_incident_gnd(N026 as usize)
            .stamp_switch_incident_gnd(N040 as usize);
        builder.finish();
    }

    fn stamp_potentiometers(&self, state: &mut Self::State) {
        state.stamp_potentiometer(N006 as usize, N007 as usize, N008 as usize, &self.treble);
        state.stamp_vari_resistor(N008 as usize, N009 as usize, &self.bass);
        state.stamp_vari_resistor_gnd(N009 as usize, &self.mid);
        state.stamp_potentiometer_gnd(N007 as usize, N013 as usize, &self.vol);
        state.stamp_potentiometer_gnd(N018 as usize, N019 as usize, &self.lead_drive);
        state.stamp_vari_resistor(N034 as usize, N035 as usize, &self.lead_master);
        state.stamp_vari_resistor_gnd(N043 as usize, &self.master);
    }

    fn update_switches(&self, state: &mut Self::State) {
        state.update_switch(N007 as usize, N011 as usize, 0, self.bright);
        state.update_switch_gnd(N003 as usize, 1, self.bass_shift);
        state.update_switch(N005 as usize, N006 as usize, 2, self.treble_shift);
        state.update_switch(N016 as usize, N017 as usize, 3, self.lead);
        state.update_switch(N029 as usize, N030 as usize, 4, self.lead);
        state.update_switch_gnd(N035 as usize, 5, self.lead);
        state.update_switch_gnd(N026 as usize, 6, self.bright_lead);
        state.update_switch_gnd(N040 as usize, 7, self.deep);
    }

    fn stamp_reactive_state(&self, state: &mut Self::State) {
        self.capacitors.stamp_z_state(state);
    }

    fn stamp_non_linear(&self, state: &mut Self::State) {
        #[cfg(target_feature = "neon")]
        self.stamp_nl_neon(state);

        #[cfg(not(target_feature = "neon"))]
        self.stamp_nl(state)
    }

    fn process(&mut self, state: &mut Self::State) -> f64 {
        state.solve(self);
        self.capacitors.update_z_state(state);
        state.get_voltage(N043 as usize)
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
        debug_assert!(idx < 6);

        let v_g = v[idx];
        let v_p = v[idx + 6];
        let v_k = v[idx + 12];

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
            0 => "1a",
            1 => "1b",
            2 => "4a",
            3 => "3b",
            4 => "2b",
            5 => "2a",
            _ => "00",
        };

        let v_g = self.fmt_string(self.v_g[0], self.v_g[1], widths[0], "vg", suffix);
        let v_p = self.fmt_string(self.v_p[0], self.v_p[1], widths[1], "vp", suffix);
        let v_k = self.fmt_string(self.v_k[0], self.v_k[1], widths[2], "vk", suffix);

        write!(f, "{v_g}, {v_p}, {v_k},")
    }
}
