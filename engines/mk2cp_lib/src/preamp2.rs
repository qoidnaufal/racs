use mna::state2::*;
use mna::components::triode::*;
use mna::components::linear::{Potentiometer, VariResistor};

mna::build_nodes!(
    NodeId {
        N003,
        N004,
        N005,
        N006,
        N007,
        N008,
        N009,
        N010, // ve
        N011,

        N016,
        N017,
        N018,
        N022,
        N026,
        N027, // vc
        N028,
        N029,

        N033,
        N034,
        N035,
        N036,
        N040,
        N042, // voltage divider resistor
        N043, // preamp output

        N000, // guitar signal in
        N001,
        N002,
        N013,
        N014, // output of stage 1
        N015,

        N019,
        N020,
        N021,
        N023,
        N024,
        N025,

        N030, // output of stage 2
        N031,
        N032,
        N037,
        N038,
        N039,

        // N100,
        // N101,
    }
);

const NUM_NL: usize = 6 * 2;
const NODES: usize = NodeId::NODE_COUNT;
const SWITCHES: usize = 8;
const VS: usize = 3;
const ELEM: usize = NODES + SWITCHES + VS;

// use mna::components::diode::*;
// struct PowerSupply {
//     pub diodes: DiodeDevices<4>,
// }

pub struct Preamp {
    capacitors: Box<Capacitors>,

    pub vol: Potentiometer,
    pub treble: Potentiometer,
    pub bass: VariResistor,
    pub mid: VariResistor,
    pub lead_drive: Potentiometer,
    pub lead_master: VariResistor,
    pub master: VariResistor,

    pub bass_shift: bool,
    pub treble_shift: bool,
    pub bright: bool,
    pub lead: bool,
    pub bright_lead: bool,
    pub deep: bool,

    pub tubes: TubeDevices<6>,

    // pub v1a: TriodeModel,
    // pub v1b: TriodeModel,
    // pub v3b: TriodeModel,
    // pub v4a: TriodeModel,
    // pub v2a: TriodeModel,
    // pub v2b: TriodeModel,

    // triode_params: DZMultiParams<6>,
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

    pub fn set_v1a(&mut self, model: TriodeModel) {
        self.tubes.update(model, 0);
        // self.v1a = model;
        // self.triode_params.update(model, 0);
    }

    pub fn set_v1b(&mut self, model: TriodeModel) {
        self.tubes.update(model, 1);
        // self.v1b = model;
        // self.triode_params.update(model, 1);
    }

    pub fn set_v3b(&mut self, model: TriodeModel) {
        self.tubes.update(model, 2);
        // self.v3b = model;
        // self.triode_params.update(model, 2);
    }

    pub fn set_v4a(&mut self, model: TriodeModel) {
        self.tubes.update(model, 3);
        // self.v4a = model;
        // self.triode_params.update(model, 3);
    }

    pub fn set_v2a(&mut self, model: TriodeModel) {
        self.tubes.update(model, 4);
        // self.v2a = model;
        // self.triode_params.update(model, 4);
    }

    pub fn set_v2b(&mut self, model: TriodeModel) {
        self.tubes.update(model, 5);
        // self.v2b = model;
        // self.triode_params.update(model, 5);
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    pub fn stamp_nl_neon(&self, state: &mut <Self as MnaCircuit>::State) {
        let TriodeSimdOutput {
            ig_eq,
            ip_eq,
            g_grid,
            g_gp,
            g_m,
            g_plate,
            det_inv,
        } = TriodeSimdOutput::dempwolf_zolzer_x6(
            &self.tubes,
            v_g(&state.x),
            v_p(&state.x),
            v_k(&state.x),
        );
        for i in 0..6 {
            let offset = i * 3;
            let ng = TRIODE_NODES[offset] as usize;
            let np = TRIODE_NODES[offset + 1] as usize;
            let nk = TRIODE_NODES[offset + 2] as usize;
            state.stamp_current_source(ng, nk, ig_eq[i]);
            state.stamp_current_source(np, nk, ip_eq[i]);
            state.stamp_triode_conductance(
                g_grid[i], g_gp[i],
                g_m[i], g_plate[i],
                det_inv[i],
                i
            );
        }
    }

    #[inline(always)]
    pub fn stamp_nl(&self, state: &mut <Self as MnaCircuit>::State) {
        // let devices = [&self.v1a, &self.v1b, &self.v3b, &self.v4a, &self.v2a, &self.v2b];
        for i in 0..6 {
            let offset = i * 3;
            let ng = TRIODE_NODES[offset] as usize;
            let np = TRIODE_NODES[offset + 1] as usize;
            let nk = TRIODE_NODES[offset + 2] as usize;

            let output = self.tubes.calc(state.next_x[ng], state.next_x[np], state.next_x[nk], i);

            // let output = devices[i].dempwolf_zolzer(
            //     state.next_x[ng] - state.next_x[nk],
            //     state.next_x[np] - state.next_x[nk],
            // );

            state.stamp_current_source(ng, nk, output.ig_eq);
            state.stamp_current_source(np, nk, output.ip_eq);
            state.stamp_triode_conductance(
                output.g_grid, 0.0,
                output.g_m, output.g_plate,
                output.det_inv,
                i
            );
        }
    }
}

const TRIODE_NODES: [NodeId; 18] = [
    N000, N001, N002,
    N013, N014, N015,
    N019, N020, N021,
    N023, N024, N025,
    N030, N031, N032,
    N037, N038, N039,
];

#[inline]
fn v_g<const N: usize>(x: &math::vector::VecF<N>) -> [f64; 6] {
    [
        x[N000 as usize],
        x[N013 as usize],
        x[N019 as usize],
        x[N023 as usize],
        x[N030 as usize],
        x[N037 as usize],
    ]
}

#[inline]
fn v_p<const N: usize>(x: &math::vector::VecF<N>) -> [f64; 6] {
    [
        x[N001 as usize],
        x[N014 as usize],
        x[N020 as usize],
        x[N024 as usize],
        x[N031 as usize],
        x[N038 as usize],
    ]
}

#[inline]
fn v_k<const N: usize>(x: &math::vector::VecF<N>) -> [f64; 6] {
    [
        x[N002 as usize],
        x[N015 as usize],
        x[N021 as usize],
        x[N025 as usize],
        x[N032 as usize],
        x[N039 as usize],
    ]
}

mna::build_capacitors2!(
    Capacitors, <Preamp as MnaCircuit>::State, ELEM, NODES, {
        c2: 0.47e-6       => (N002,),
        c3: 15e-6         => (N002, N003), // 15µ or 22µ
        c4: 0.047e-6      => (N004, N009),
        c5: 0.1e-6        => (N004, N008),
        c6: 250e-12       => (N001, N006),
        c7: 750e-12       => (N001, N005),
        c9: 15e-6         => (N015,),      // 15µ or 22µ
        c_bright: 180e-12 => (N011, N013),

        v1a_cag: CAG      => (N001, N000),
        v1a_cak: CAK      => (N001, N002),
        v1a_cgk: CGK      => (N000, N002),

        v1b_cag: CAG      => (N014, N013),
        v1b_cak: CAK      => (N014, N015),
        v1b_cgk: CGK      => (N013, N015),

        c10: 0.047e-6     => (N014, N016),
        c11: 20e-12       => (N016, N030),
        c12: 47e-12       => (N030,),

        c14: 120e-12      => (N021, N019),
        c15: 2.2e-6       => (N021,),
        c17: 0.022e-6     => (N020, N022),
        c18: 1000e-12     => (N023,),
        c19: 1000e-12     => (N027, N024),
        c20: 0.22e-6      => (N025, N026), // lead bright cap
        c21: 0.047e-6     => (N024, N028),
        c22: 250e-12      => (N028, N029),
        c23: 500e-12      => (N029,),

        v3b_cag: CAG      => (N020, N019),
        v3b_cak: CAK      => (N020, N021),
        v3b_cgk: CGK      => (N019, N021),

        v4a_cag: CAG      => (N024, N023),
        v4a_cak: CAK      => (N024, N025),
        v4a_cgk: CGK      => (N023, N025),

        c24: 15e-6        => (N032,),      // ADDITIONAL (C++ mod): bypass cap for v2a
        c26: 0.047e-6     => (N031, N033),
        c31: 15e-6        => (N039, N040), // 22e-6 or 15e-6
        c32: 0.47e-6      => (N039,),
        c33: 0.047e-6     => (N038, N042), // output of v2b plate

        v2a_cag: CAG      => (N031, N030),
        v2a_cak: CAK      => (N031, N032),
        v2a_cgk: CGK      => (N030, N032),

        v2b_cag: CAG      => (N038, N037),
        v2b_cak: CAK      => (N038, N039),
        v2b_cgk: CGK      => (N037, N039),

        // c84: 30e-6        => (N100,),
        // c85: 30e-6        => (N101,),
        // c86: 30e-6        => (N027,),
        // c87: 30e-6        => (N010,),
    }
);

const R_VOL1: f64 = 1e6;
const R_BASS: f64 = 250e3;
const R_MID: f64 = 10e3;
const R_TREBLE: f64 = 250e3;
const R_GAIN: f64 = 1e6;
const R_MASTER: f64 = 1e6;
const R_LEAD_MASTER: f64 = 100e3;

impl MnaCircuit for Preamp {
    type State = NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL>;

    fn new(sample_rate: f64) -> Self {
        Self {
            capacitors: Box::new(Capacitors::new(sample_rate)),
            vol: Potentiometer::new(R_VOL1, 0.65),
            bass: VariResistor::new(R_BASS, 0.201),
            mid: VariResistor::new(R_MID, 0.33),
            treble: Potentiometer::new(R_TREBLE, 0.76),
            lead_drive: Potentiometer::new(R_GAIN, 0.56),
            lead_master: VariResistor::new(R_LEAD_MASTER, 0.5),
            master: VariResistor::new(R_MASTER, 0.8),
            bass_shift: false,
            treble_shift: true,
            bright: true,
            lead: true,
            bright_lead: true,
            deep: true,
            tubes: TubeDevices::new([TriodeModel::Rsd1; 6]),
            // v1a: TriodeModel::Rsd1,
            // v1b: TriodeModel::Rsd1,
            // v3b: TriodeModel::Rsd1,
            // v4a: TriodeModel::Rsd1,
            // v2a: TriodeModel::Rsd1,
            // v2b: TriodeModel::Rsd1,
            // triode_params: DZMultiParams::new([
            //     TriodeModel::Rsd1,
            //     TriodeModel::Rsd1,
            //     TriodeModel::Rsd1,
            //     TriodeModel::Rsd1,
            //     TriodeModel::Rsd1,
            //     TriodeModel::Rsd1,
            // ]),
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
                r16: 82e3  => (N027, N020),
                r17: 270e3 => (N022, N023),
                r18: 68e3  => (N023,),
                r19: 274e3 => (N027, N024),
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
                r32: 1.5e3 => (N039,),      // v2b cathode -> 1k or 1.5k
                r33: 120e3 => (N027, N038),
                r33: 22e3  => (N042, N043), // voltage divider resistor

                // r84: 5.6e3 => (N100, N101),
                // r85: 5.6e3 => (N010, N027),
                // r86: 1e3   => (N027, N010),
            }
        );
    }

    fn register_constant_state(&self, state: &mut Self::State) {
        state.constant_state_builder()
            .set_input_signal(N000 as usize)
            .stamp_triode_incident(N000 as usize, N001 as usize, N002 as usize)
            .stamp_triode_incident(N013 as usize, N014 as usize, N015 as usize)
            .stamp_triode_incident(N019 as usize, N020 as usize, N021 as usize)
            .stamp_triode_incident(N023 as usize, N024 as usize, N025 as usize)
            .stamp_triode_incident(N030 as usize, N031 as usize, N032 as usize)
            .stamp_triode_incident(N037 as usize, N038 as usize, N039 as usize)
            // .set_power_supply(N100 as usize, crate::VB)
            .set_power_supply(N010 as usize, crate::VE)
            .set_power_supply(N027 as usize, crate::VC)
            .stamp_switch_incident(N007 as usize, N011 as usize)
            .stamp_switch_incident_gnd(N003 as usize)
            .stamp_switch_incident(N005 as usize, N006 as usize)
            .stamp_switch_incident(N016 as usize, N017 as usize)
            .stamp_switch_incident(N029 as usize, N030 as usize)
            .stamp_switch_incident_gnd(N035 as usize)
            .stamp_switch_incident_gnd(N026 as usize)
            .stamp_switch_incident_gnd(N040 as usize)
            .finish();
    }

    fn stamp_variables(&self, state: &mut Self::State) {
        state.stamp_potentiometer(N006 as usize, N007 as usize, N008 as usize, &self.treble);
        state.stamp_vari_resistor(N008 as usize, N009 as usize, &self.bass);
        state.stamp_vari_resistor_gnd(N009 as usize, &self.mid);
        state.stamp_potentiometer_gnd(N007 as usize, N013 as usize, &self.vol);
        state.stamp_potentiometer_gnd(N018 as usize, N019 as usize, &self.lead_drive);
        state.stamp_vari_resistor(N034 as usize, N035 as usize, &self.lead_master);
        state.stamp_vari_resistor_gnd(N043 as usize, &self.master);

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
struct TubeVoltage {
    v_g: [f64; 2],
    v_p: [f64; 2],
    v_k: [f64; 2],
}

pub struct PreampTubeVoltages<const N: usize> {
    inner: [TubeVoltage; N]
}

impl TubeVoltage {
    pub fn new() -> Self {
        Self {
            // min, max
            v_g: [300.0, -300.0],
            v_p: [300.0, -300.0],
            v_k: [300.0, -300.0],
        }
    }

    pub fn record<const ELEM: usize>(&mut self, v: &math::vector::VecF<ELEM>, idx: usize) {
        debug_assert!(idx < 6);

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
}

impl<const N: usize> PreampTubeVoltages<N> {
    pub fn new() -> Self {
        Self {
            inner: [TubeVoltage::new(); N]
        }
    }

    pub fn record<const ELEM: usize>(&mut self, v: &math::vector::VecF<ELEM>) {
        self.inner.iter_mut().enumerate().for_each(|(idx, tube)| {
            tube.record(v, idx);
        });
    }
}

impl<const N: usize> core::fmt::Debug for PreampTubeVoltages<N> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        writeln!(f, "PreampTubeVoltages {{")?;
        for i in 0..N {
            let voltages = &self.inner[i];
            let v_g = format!("vg_{i}_min: {:.2}, vg_{i}_max: {:.2}", voltages.v_g[0], voltages.v_g[1]);
            let v_p = format!("vp_{i}_min: {:.2}, vp_{i}_max: {:.2}", voltages.v_p[0], voltages.v_p[1]);
            let v_k = format!("vk_{i}_min: {:.2}, vk_{i}_max: {:.2}", voltages.v_k[0], voltages.v_k[1]);

            writeln!(f, "    {v_g}  |  {v_p}  |  {v_k},")?;
        }

        write!(f, "}}")
    }
}
