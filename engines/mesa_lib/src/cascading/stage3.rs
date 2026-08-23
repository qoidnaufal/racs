use mna::state2::*;
use mna::components::triode::*;
use mna::components::bjt::*;
use mna::components::linear::VariResistor;

mna::build_nodes!(
    NodeId {
        N030, N037, // grids
        N031, N038, // anodes
        N032, N039, // cathodes

        N027, // vd

        N033, N034,
        N035, N036,
        N040,
        N042, // preamp output

        N044, N051, N045,
        N052,
    }
);

const NUM_NL: usize = (2 + 1) * 2;
const NODES: usize = NodeId::NODE_COUNT;
const SWITCHES: usize = 2;
const VS: usize = 3;
const ELEM: usize = NODES + SWITCHES + VS;

pub struct Stage3 {
    capacitors: Box<Capacitors>,
    lead_master: VariResistor,
    master: VariResistor,
    pub lead: bool,
    pub deep: bool,
    pub tubes: TubeDevices<2>,
    q1: BjtDevices<1>,
}

impl Stage3 {
    crate::impl_preamp!(
        set_master, master, MASTER;
        set_lead_master, lead_master, LEAD_MASTER;
    );

    crate::impl_preamp!(
        bool => toggle_deep, deep;
        bool => toggle_lead, lead;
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
        } = &TriodeSimdOutput::calc_x2_ptr(
            &self.tubes,
            state.next_x.ptr(N030 as usize),
            state.next_x.ptr(N031 as usize),
            state.next_x.ptr(N032 as usize),
        );
        for i in 0..2 {
            let ng = i;
            let np = i + 2;
            let nk = i + 4;
            state.stamp_current_source(ng, nk, ig_eq[i]);
            state.stamp_current_source(np, nk, ip_eq[i]);
            state.stamp_triode_conductance(
                g_grid[i],
                g_m[i],
                g_plate[i],
                det_inv[i],
            );
        }

        self.stamp_bjt(state);
    }

    #[inline(always)]
    pub fn stamp_nl(&self, state: &mut <Self as MnaCircuit>::State) {
        for i in 0..2 {
            let ng = i;
            let np = i + 2;
            let nk = i + 4;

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

        self.stamp_bjt(state);
    }

    #[inline]
    fn stamp_bjt(&self, state: &mut <Self as MnaCircuit>::State) {
        let output = self.q1.ebers_moll(
            state.next_x[N044 as usize],
            state.next_x[N051 as usize],
            state.next_x[N045 as usize],
            0
        );
        state.stamp_current_source(N044 as usize, N045 as usize, output.ib_eq);
        state.stamp_current_source(N051 as usize, N045 as usize, output.ic_eq);
        state.stamp_bjt_conductance(
            output.dib_dvbe,
            output.dib_dvbc,
            output.dic_dvbe,
            output.dic_dvbc,
            output.det_inv,
        );
    }
}

mna::build_capacitors2!(
    #[doc = "maybe provide a way to change some capacitor connection?"]
    Capacitors, <Stage3 as MnaCircuit>::State, ELEM, NODES, {
        c11: 47e-12       => (N030,),

        c26: 0.047e-6     => (N031, N033),
        #[doc = "Pull Deep capacitor. Use 15e-6 or 22e-6"]
        c31: 15e-6        => (N039, N040),
        c32: 0.47e-6      => (N039,),
        #[doc = "output hi-pass filter"]
        c33: 0.047e-6     => (N038, N042),

        v2a_cag: CAG      => (N031, N030),
        v2a_cak: CAK      => (N031, N032),
        v2a_cgk: CGK      => (N030, N032),

        v2b_cag: CAG      => (N038, N037),
        v2b_cak: CAK      => (N038, N039),
        v2b_cgk: CGK      => (N037, N039),

        c34: 0.1e-6       => (N042, N044),
        c35: 3.3e-6       => (N052,),

        // ===================================================
        // mods
        // ===================================================

        // #[doc = "on ++ mod use 15e-6, mid gain switch (on mkiv) use 2.2e-6"]
        // c24: 15e-6        => (N032,),
    }
);

const MASTER: f64 = 100e3;
const LEAD_MASTER: f64 = 100e3;

impl MnaCircuit for Stage3 {
    type State = NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL>;

    fn new(sample_rate: f64) -> Self {
        Self {
            capacitors: Box::new(Capacitors::new(sample_rate)),
            master: VariResistor::new(MASTER, 0.318),
            lead_master: VariResistor::new(LEAD_MASTER, 0.291),
            lead: true,
            deep: true,
            tubes: TubeDevices::new([TriodeModel::Rsd1; 2]),
            q1: BjtDevices::new([BjtModel::MPSA20; 1]),
        }
    }

    fn update_sample_rate(&mut self, new: f64, old: f64, state: &mut Self::State) {
        self.capacitors.update_sample_rate(new, old, state);
    }

    fn stamp_linear_components(&self, state: &mut Self::State) {
        self.capacitors.stamp(state);
        mna::build_resistor!(
            ELEM, NODES, state, {
                r12: 680e3 => (N030,),

                r24: 1.5e3 => (N032,),       // v2a cathode
                r25: 100e3 => (N027, N031),
                r26: 47e3  => (N033, N034),
                r27: 150e3 => (N034, N036),
                r28: 3.3e3 => (N036, N037),  // 2.2k or 3.3k
                r29: 4.7e3 => (N036,),
                r30: 47e3  => (N037,),
                r31: 68e3  => (N040,),       // r_deep -> 68k or 15k
                r32: 1e3   => (N039,),       // v2b cathode -> 1.5k or 1k or 680
                r33: 120e3 => (N027, N038),

                r34: 1e6   => (N044,),
                r35: 470e3 => (N044, N052),
                r36: 22e3  => (N051, N052),
                r37: 3.3e3 => (N045,),
            }
        );
    }

    fn register_constant_state(&self, state: &mut Self::State) {
        let mut builder = state.constant_state_builder();
        builder
            .set_input_signal(N030 as usize)
            .set_power_supply(N027 as usize, crate::VD)
            .set_power_supply(N051 as usize, crate::VCC)
            .stamp_triode_incident(N030 as usize, N031 as usize, N032 as usize)
            .stamp_triode_incident(N037 as usize, N038 as usize, N039 as usize)
            .stamp_bjt_incident(N044 as usize, N051 as usize, N045 as usize);
        builder.finish();
    }

    fn stamp_potentiometers(&self, state: &mut Self::State) {
        state.stamp_vari_resistor(N034 as usize, N035 as usize, &self.lead_master);
        state.stamp_vari_resistor_gnd(N042 as usize, &self.master);
    }

    fn update_switches(&self, state: &mut Self::State) {
        state.update_switch_gnd(N035 as usize, 0, self.lead);
        state.update_switch_gnd(N040 as usize, 1, self.deep);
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
        // there's an actual loading from the bjt on the next graph-eq section
        // this `hack` is to ensure the output can be safely fed to graph-eq
        // const SCALE: f64 = 2.0 / crate::VD;
        state.solve(self);
        self.capacitors.update_z_state(state);
        state.get_voltage(N042 as usize)
    }
}
