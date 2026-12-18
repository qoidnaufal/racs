use mna::state2::*;
use mna::components::triode::*;
use mna::components::linear::{Potentiometer3, Potentiometer2};

mna::build_nodes!(
    NodeId {
        // 1a   1b    3b    4a    2b    2a
        N000, N013, N019, N023, N030, N037, // grids
        N001, N014, N020, N024, N031, N038, // anodes
        N002, N015, N021, N025, N032, N039, // cathodes

        N003, N004, N005,
        N006, N007, N008,
        N009, N011,

        N010, // ve
        N027, // vd

        N016, N017,
        N018,
        N022, N026, N028,
        N029, N033, N034,
        N035, N036, N040,

        N041,
        N042,
        N043, // preamp output
    }
);

const NUM_NL: usize = 6 * 2;
const NODES: usize = NodeId::NODE_COUNT;
const SWITCHES: usize = 9;
const VS: usize = 3;
const ELEM: usize = NODES + SWITCHES + VS;

pub struct Preamp {
    capacitors: Box<Capacitors>,

    vol: Potentiometer3,
    treble: Potentiometer3,
    bass: Potentiometer2,
    mid: Potentiometer2,
    lead_drive: Potentiometer3,
    lead_master: Potentiometer2,
    master: Potentiometer2,

    pub bass_shift: bool,
    pub treble_shift: bool,
    pub bright: bool,
    pub lead: bool,
    pub lead_bright: bool,
    pub boost: bool,
    pub deep: bool,

    /// v1a, v1b, v3b, v4a, v2b, v2a
    pub tubes: TubeDevices<6>,
}

impl Preamp {
    crate::impl_preamp!(
        set_volume1, vol, VOL1;
        set_treble, treble, TREBLE;
        set_bass, bass, BASS;
        set_middle, mid, MID;
        set_master, master, MASTER;
        set_lead_drive, lead_drive, LEAD_DRIVE;
        set_lead_master, lead_master, LEAD_MASTER;
    );

    crate::impl_preamp!(
        bool => toggle_bright, bright;
        bool => toggle_treble_shift, treble_shift;
        bool => toggle_bass_shift, bass_shift;
        bool => toggle_deep, deep;
        bool => toggle_lead, lead;
        bool => toggle_lead_bright, lead_bright;
        bool => toggle_boost, boost;
    );

    pub fn set_tube(&mut self, model: TriodeModel, idx: usize) {
        self.tubes.update(model, idx);
    }

    pub fn set_all_tube(&mut self, model: TriodeModel) {
        self.tubes.update_all(model);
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
        } = &TriodeSimdOutput::calc_x6_ptr(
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
    #[doc = "maybe provide a way to change some capacitor connection?"]
    Capacitors, <Preamp as MnaCircuit>::State, ELEM, NODES, {
        c1: 470e-9        => (N002,),
        #[doc = "use 15e-6 or 22e-6"]
        c2: 15e-6         => (N002, N003),
        c3: 47e-9         => (N004, N009),
        c4: 0.1e-6        => (N004, N008),
        c5: 250e-12       => (N001, N006),
        c6: 750e-12       => (N001, N005),
        c7: 120e-12       => (N011, N013),
        #[doc = "use 15e-6 or 22e-6. On mkv, 15e-6 is used and in parallel with 0.47e-6"]
        c8: 15e-6         => (N015,),
        c8b: 470e-9       => (N015,),

        v1a_cag: CAG      => (N001, N000),
        v1a_cak: CAK      => (N001, N002),
        v1a_cgk: CGK      => (N000, N002),

        v1b_cag: CAG      => (N014, N013),
        v1b_cak: CAK      => (N014, N015),
        v1b_cgk: CGK      => (N013, N015),

        c9: 47e-9         => (N014, N016),
        c10: 20e-12       => (N016, N030),
        c11: 47e-12       => (N030,),

        #[doc = "v3b feedback cap"]
        c14: 120e-12      => (N021, N019),
        c15: 2.2e-6       => (N021,),
        c17: 22e-9        => (N020, N022),
        c18: 1e-9         => (N023,),
        #[doc = "Feedback cap on v4a to roll-off some top end"]
        c19: 120e-12      => (N023, N025),
        #[doc = "Lead Bright capacitor"]
        c20: 220e-9       => (N025, N026),
        c21: 47e-9        => (N024, N028),
        c22: 250e-12      => (N028, N029),
        c23: 500e-12      => (N029,),

        v3b_cag: CAG      => (N020, N019),
        v3b_cak: CAK      => (N020, N021),
        v3b_cgk: CGK      => (N019, N021),

        v4a_cag: CAG      => (N024, N023),
        v4a_cak: CAK      => (N024, N025),
        v4a_cgk: CGK      => (N023, N025),

        #[doc = "gain boost on v2a cathode"]
        c24: 15e-6        => (N032, N041),
        c26: 47e-9        => (N031, N033),
        #[doc = "Pull Deep capacitor. Use 15e-6 or 22e-6"]
        c31: 15e-6        => (N039, N040),
        c32: 470e-9       => (N039,),
        #[doc = "output dc blocker"]
        c33: 47e-9        => (N038, N042),

        v2a_cag: CAG      => (N031, N030),
        v2a_cak: CAK      => (N031, N032),
        v2a_cgk: CGK      => (N030, N032),

        v2b_cag: CAG      => (N038, N037),
        v2b_cak: CAK      => (N038, N039),
        v2b_cgk: CGK      => (N037, N039),

        // ===================================================
        // mods
        // ===================================================

        // #[doc = "high-pass filter to the lead-channel"]
        // c12: 0.022e-6     => (N017, N17B),
        // #[doc =
        //     "Roll off high-end. Combined with c20, this makes v4a acts like a mid-boost stage.
        //     Removed on simulclass."
        // ]
        // c19: 1e-9         => (N010, N024),
        // #[doc = "Feedback cap on v2a, found on mkv"]
        // c30: 120e-12      => (N037, N039),
    }
);

const VOL1: f64 = 1e6;
const TREBLE: f64 = 250e3;
const BASS: f64 = 250e3;
const MID: f64 = 10e3;
const MASTER: f64 = 100e3;
const LEAD_MASTER: f64 = 100e3;
const LEAD_DRIVE: f64 = 1e6;

impl MnaCircuit for Preamp {
    type State = NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL>;

    fn new(sample_rate: f64) -> Self {
        Self {
            capacitors: Box::new(Capacitors::new(sample_rate)),
            vol: Potentiometer3::new(VOL1, 0.702),
            treble: Potentiometer3::new(TREBLE, 0.743),
            bass: Potentiometer2::new(BASS, 0.197),
            mid: Potentiometer2::new(MID, 0.331),
            master: Potentiometer2::new(MASTER, 0.318),
            lead_drive: Potentiometer3::new(LEAD_DRIVE, 0.63),
            lead_master: Potentiometer2::new(LEAD_MASTER, 0.291),
            bass_shift: false,
            treble_shift: true,
            bright: true,
            lead: true,
            lead_bright: true,
            boost: false,
            deep: true,
            tubes: TubeDevices::new([TriodeModel::Ehx; 6]),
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
                r2: 1.5e3  => (N002,),       // v1a cathode
                r3: 15e3   => (N003,),
                r4: 150e3  => (N010, N001),  // v1a plate
                r5: 100e3  => (N001, N004),
                r6: 10e6   => (N005, N006),
                r8: 100e3  => (N010, N014),  // v1b plate
                r9: 1.5e3  => (N015,),       // v1b cathode

                r10: 100e3 => (N016,),
                r11: 3.3e6 => (N016, N030),
                r12: 680e3 => (N030,),

                r13: 680e3 => (N017, N018),
                r14: 470e3 => (N019,),
                r15: 1.5e3 => (N021,),       // v3b cathode
                r16: 82e3  => (N010, N020),  // v3b plate
                r17: 270e3 => (N022, N023),
                r18: 68e3  => (N023,),
                r19: 270e3 => (N010, N024),  // v4a plate
                r20: 15e3  => (N026,),
                r21: 3.3e3 => (N025,),       // v4a cathode
                r22: 220e3 => (N028, N029),
                r23: 100e3 => (N029,),

                r24: 1.5e3 => (N032,),       // v2b cathode
                r25: 100e3 => (N027, N031),  // v2b plate
                r26: 47e3  => (N033, N034),
                r27: 150e3 => (N034, N036),
                r28: 3.3e3 => (N036, N037),  // 2.2k or 3.3k
                r29: 4.7e3 => (N036,),
                r30: 47e3  => (N037,),
                r31: 15e3  => (N040,),
                r32: 1.5e3 => (N039,),       // v2a cathode -> 1.5k or 1k or 680
                r33: 120e3 => (N027, N038),  // v2a plate
                r34: 22e3  => (N042, N043),
            }
        );
    }

    fn register_constant_state(&self, state: &mut Self::State) {
        let mut builder = state.constant_state_builder();
        builder
            .set_input_signal(N000 as usize)
            .stamp_triode_incident(N000 as usize, N001 as usize, N002 as usize)
            .stamp_triode_incident(N013 as usize, N014 as usize, N015 as usize)
            .stamp_triode_incident(N019 as usize, N020 as usize, N021 as usize)
            .stamp_triode_incident(N023 as usize, N024 as usize, N025 as usize)
            .stamp_triode_incident(N030 as usize, N031 as usize, N032 as usize)
            .stamp_triode_incident(N037 as usize, N038 as usize, N039 as usize)
            .set_power_supply(N010 as usize, crate::VE)
            .set_power_supply(N027 as usize, crate::VD);
        builder.finish();
    }

    fn stamp_potentiometers(&self, state: &mut Self::State) {
        state.stamp_potentiometer3(N006 as usize, N007 as usize, N008 as usize, &self.treble);
        state.stamp_potentiometer2(N008 as usize, N009 as usize, &self.bass);
        state.stamp_potentiometer2_gnd(N009 as usize, &self.mid);
        state.stamp_potentiometer3_gnd(N007 as usize, N013 as usize, &self.vol);
        state.stamp_potentiometer3_gnd(N018 as usize, N019 as usize, &self.lead_drive);
        state.stamp_potentiometer2(N034 as usize, N035 as usize, &self.lead_master);
        state.stamp_potentiometer2_gnd(N043 as usize, &self.master);
    }

    fn update_switches(&self, state: &mut Self::State) {
        state.update_switch(N007 as usize, N011 as usize, 0, self.bright);
        state.update_switch_gnd(N003 as usize, 1, self.bass_shift);
        state.update_switch(N005 as usize, N006 as usize, 2, self.treble_shift);
        state.update_switch(N016 as usize, N017 as usize, 3, self.lead);
        state.update_switch(N029 as usize, N030 as usize, 4, self.lead);
        state.update_switch_gnd(N035 as usize, 5, self.lead);
        state.update_switch_gnd(N026 as usize, 6, self.lead_bright);
        state.update_switch_gnd(N041 as usize, 7, self.boost);
        state.update_switch_gnd(N040 as usize, 8, self.deep);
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
        // const SCALE: f64 = 2.0 / crate::VD;
        state.solve(self);
        self.capacitors.update_z_state(state);
        // state.get_voltage(N042 as usize) * SCALE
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
            v_g: [100.0, -100.0],
            v_p: [500.0, -100.0],
            v_k: [100.0, -100.0],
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
            2 => "3b",
            3 => "4a",
            4 => "2b",
            5 => "2a",
            _ => panic!("There are only 6 tubes!"),
        };

        let v_g = self.fmt_string(self.v_g[0], self.v_g[1], widths[0], "vg", suffix);
        let v_p = self.fmt_string(self.v_p[0], self.v_p[1], widths[1], "vp", suffix);
        let v_k = self.fmt_string(self.v_k[0], self.v_k[1], widths[2], "vk", suffix);

        write!(f, "{v_g}, {v_p}, {v_k},")
    }
}

#[cfg(test)]
mod preamp {
    use super::*;
    use mna::{DeviceVoltages, state2::{Circuit2, MnaState2}};

    #[test]
    fn dc() {
        let mut p: Circuit2<Preamp> = Circuit2::new(48e3);

        for _ in 0..48000 { p.process(0.0); }
        #[cfg(feature = "stats")] p.state.reset_stats();

        let mut tube_voltages = DeviceVoltages::<6, TubeVoltage>::new("TubeVoltages");

        let mut out_min = 1f64;
        let mut out_max = -1f64;

        const NUM_SAMPLE: usize = 48000 * 2;

        // let sine_wave = |t: f64| -> f64 { (2.0 * core::f64::consts::PI * 440.0 * t).sin() * 0.4 };

        for _ in 0..NUM_SAMPLE {
            // let v_in = sine_wave(i as f64 / 48e3);
            let v_in = 0.0;
            let out = p.process(v_in);
            tube_voltages.record(p.state.voltages());
            if out > out_max { out_max = out }
            if out < out_min { out_min = out }
        }
        #[cfg(feature = "stats")] p.state.print_stats("post-eq", NUM_SAMPLE as f64);
        println!("> out_min: {out_min:.2}, out_max: {out_max:.2}");
        println!("{tube_voltages:?}");
    }
}
