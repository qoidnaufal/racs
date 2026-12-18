use mna::state2::*;
use mna::components::triode::*;
use mna::components::linear::Potentiometer3;

mna::build_nodes!(
    NodeId {
        N013, N019, N023, N030, // grids
        N014, N020, N024, N031, // anodes
        N015, N021, N025, N032, // cathodes

        N010, // ve
        N027, // vd

        N016, N017, N17B, N018,
        N022, N026, N028, N029,
    }
);

const NUM_NL: usize = 4 * 2;
const NODES: usize = NodeId::NODE_COUNT;
const SWITCHES: usize = 3;
const VS: usize = 3;
const ELEM: usize = NODES + SWITCHES + VS;

pub struct Stage2 {
    capacitors: Box<Capacitors>,
    lead_drive: Potentiometer3,
    pub lead: bool,
    pub lead_bright: bool,
    pub tubes: TubeDevices<4>,
}

impl Stage2 {
    crate::impl_preamp!(
        set_lead_drive, lead_drive, LEAD_DRIVE;
    );

    crate::impl_preamp!(
        bool => toggle_lead, lead;
        bool => toggle_lead_bright, lead_bright;
    );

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
        } = &TriodeSimdOutput::calc_x4_ptr(
            &self.tubes,
            state.next_x.ptr(N013 as usize),
            state.next_x.ptr(N014 as usize),
            state.next_x.ptr(N015 as usize),
        );
        for i in 0..4 {
            let ng = i;
            let np = ng + 4;
            let nk = ng + 8;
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
        for i in 0..4 {
            let ng = i;
            let np = ng + 4;
            let nk = ng + 8;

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
    Capacitors, <Stage2 as MnaCircuit>::State, ELEM, NODES, {
        #[doc = "use 15e-6 or 22e-6. On mkv, 15e-6 is used and in parallel with 0.47e-6"]
        c8: 15e-6         => (N015,),

        v1b_cag: CAG      => (N014, N013),
        v1b_cak: CAK      => (N014, N015),
        v1b_cgk: CGK      => (N013, N015),

        #[doc = "Either use 0.1u or 0.047u"]
        c9: 0.047e-6      => (N014, N016),
        c10: 20e-12       => (N016, N030),
        c11: 47e-12       => (N030,),
        #[doc = "high-pass filter to the lead-channel"]
        c12: 0.022e-6     => (N017, N17B),

        #[doc = "v3b feedback cap"]
        c14: 120e-12      => (N021, N019),
        c15: 2.2e-6       => (N021,),
        c17: 0.022e-6     => (N020, N022),
        c18: 1000e-12     => (N023,),
        #[doc = "Lead Bright capacitor"]
        c20: 0.22e-6      => (N025, N026),
        c21: 0.047e-6     => (N024, N028),
        c22: 250e-12      => (N028, N029),
        #[doc = "removed on simulclass"]
        c23: 500e-12      => (N029,),

        v3b_cag: CAG      => (N020, N019),
        v3b_cak: CAK      => (N020, N021),
        v3b_cgk: CGK      => (N019, N021),

        v4a_cag: CAG      => (N024, N023),
        v4a_cak: CAK      => (N024, N025),
        v4a_cgk: CGK      => (N023, N025),

        v2a_cag: CAG      => (N031, N030),
        v2a_cak: CAK      => (N031, N032),
        v2a_cgk: CGK      => (N030, N032),

        // ===================================================
        // mods
        // ===================================================

        #[doc =
            "Roll off high-end. Combined with c20, this makes v4a acts like a mid-boost stage.
            Removed on simulclass."
        ]
        c19: 1000e-12     => (N010, N024),
        // #[doc = "Feedback cap on v4a to roll-off some top end"]
        // c20b: 120e-12     => (N023, N025),
        // #[doc = "on ++ mod use 15e-6, mid gain switch (on mkiv) use 2.2e-6"]
        // c24: 15e-6        => (N032,),
    }
);

const LEAD_DRIVE: f64 = 1e6;

impl MnaCircuit for Stage2 {
    type State = NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL>;

    fn new(sample_rate: f64) -> Self {
        Self {
            capacitors: Box::new(Capacitors::new(sample_rate)),
            lead_drive: Potentiometer3::new(LEAD_DRIVE, 0.63),
            lead: true,
            lead_bright: true,
            tubes: TubeDevices::new([TriodeModel::Rsd1; 4]),
        }
    }

    fn update_sample_rate(&mut self, new: f64, old: f64, state: &mut Self::State) {
        self.capacitors.update_sample_rate(new, old, state);
    }

    fn stamp_linear_components(&self, state: &mut Self::State) {
        self.capacitors.stamp(state);
        mna::build_resistor!(
            ELEM, NODES, state, {
                r8: 100e3  => (N010, N014),
                r9: 1.5e3  => (N015,),

                r10: 100e3 => (N016,),
                r11: 3.3e6 => (N016, N030),
                r12: 680e3 => (N030,),

                r13: 680e3 => (N17B, N018),
                r14: 475e3 => (N019,),
                r15: 1.5e3 => (N021,),
                r16: 82e3  => (N010, N020),
                r17: 270e3 => (N022, N023),
                r18: 68e3  => (N023,),
                r19: 270e3 => (N010, N024),  // use 270k or 274k
                r20: 15e3  => (N026,),       // 15e3 or 6.8e3 or 22e3 (markiv)
                r21: 3.3e3 => (N025,),
                r22: 220e3 => (N028, N029),
                r23: 100e3 => (N029,),

                r24: 1.5e3 => (N032,),       // v2a cathode
                r25: 100e3 => (N027, N031),
            }
        );
    }

    fn register_constant_state(&self, state: &mut Self::State) {
        let mut builder = state.constant_state_builder();
        builder
            .set_input_signal(N013 as usize)
            .stamp_triode_incident(N013 as usize, N014 as usize, N015 as usize)
            .stamp_triode_incident(N019 as usize, N020 as usize, N021 as usize)
            .stamp_triode_incident(N023 as usize, N024 as usize, N025 as usize)
            .stamp_triode_incident(N030 as usize, N031 as usize, N032 as usize)
            .set_power_supply(N010 as usize, crate::VE)
            .set_power_supply(N027 as usize, crate::VD);
        builder.finish();
    }

    fn stamp_potentiometers(&self, state: &mut Self::State) {
        state.stamp_potentiometer3_gnd(N018 as usize, N019 as usize, &self.lead_drive);
    }

    fn update_switches(&self, state: &mut Self::State) {
        state.update_switch(N016 as usize, N017 as usize, 0, self.lead);
        state.update_switch(N029 as usize, N030 as usize, 1, self.lead);
        state.update_switch_gnd(N026 as usize, 2, self.lead_bright);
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
        state.get_voltage(N030 as usize)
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
        assert!(idx < 4);
        assert!(v.len() == ELEM);

        let v_g = v[idx];
        let v_p = v[idx + 4];
        let v_k = v[idx + 8];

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
            1 => "3b",
            2 => "4a",
            3 => "2b",
            _ => panic!("There are only 4 tubes!"),
        };

        let v_g = self.fmt_string(self.v_g[0], self.v_g[1], widths[0], "vg", suffix);
        let v_p = self.fmt_string(self.v_p[0], self.v_p[1], widths[1], "vp", suffix);
        let v_k = self.fmt_string(self.v_k[0], self.v_k[1], widths[2], "vk", suffix);

        write!(f, "{v_g}, {v_p}, {v_k},")
    }
}
