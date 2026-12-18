use mna::state2::*;
use mna::components::triode::*;
use mna::components::linear::{Potentiometer3, Potentiometer2};

mna::build_nodes!(
    NodeId {
        N000, N013, // grids
        N001, N014, // anodes
        N002, N015, // cathodes

        N003, N004, N005,
        N006, N007, N008,
        N009, N011,

        N010, // ve
    }
);

const NUM_NL: usize = 2 * 2;
const NODES: usize = NodeId::NODE_COUNT;
const SWITCHES: usize = 3;
const VS: usize = 2;
const ELEM: usize = NODES + SWITCHES + VS;

pub struct Stage1 {
    capacitors: Box<Capacitors>,
    vol: Potentiometer3,
    treble: Potentiometer3,
    bass: Potentiometer2,
    mid: Potentiometer2,
    pub bass_shift: bool,
    pub treble_shift: bool,
    pub bright: bool,
    pub tubes: TubeDevices<2>,
}

impl Stage1 {
    crate::impl_preamp!(
        set_volume1, vol, VOL1;
        set_treble, treble, TREBLE;
        set_bass, bass, BASS;
        set_middle, mid, MID;
    );

    crate::impl_preamp!(
        bool => toggle_bright, bright;
        bool => toggle_treble_shift, treble_shift;
        bool => toggle_bass_shift, bass_shift;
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
            state.next_x.ptr(N000 as usize),
            state.next_x.ptr(N001 as usize),
            state.next_x.ptr(N002 as usize),
        );
        for i in 0..2 {
            let ng = i;
            let np = ng + 2;
            let nk = ng + 4;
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
        for i in 0..2 {
            let ng = i;
            let np = ng + 2;
            let nk = ng + 4;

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
    Capacitors, <Stage1 as MnaCircuit>::State, ELEM, NODES, {
        c1: 0.47e-6       => (N002,),
        #[doc = "use 15e-6 or 22e-6"]
        c2: 15e-6         => (N002, N003),
        c3: 0.047e-6      => (N004, N009),
        c4: 0.1e-6        => (N004, N008),
        c5: 250e-12       => (N001, N006),
        c6: 750e-12       => (N001, N005),
        c7: 120e-12       => (N011, N013),
        #[doc = "use 15e-6 or 22e-6. On mkv, 15e-6 is used and in parallel with 0.47e-6"]
        c8: 15e-6         => (N015,),

        v1a_cag: CAG      => (N001, N000),
        v1a_cak: CAK      => (N001, N002),
        v1a_cgk: CGK      => (N000, N002),

        v1b_cag: CAG      => (N014, N013),
        v1b_cak: CAK      => (N014, N015),
        v1b_cgk: CGK      => (N013, N015),
    }
);

const VOL1: f64 = 1e6;
const TREBLE: f64 = 250e3;
const BASS: f64 = 250e3;
const MID: f64 = 10e3;

impl MnaCircuit for Stage1 {
    type State = NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL>;

    fn new(sample_rate: f64) -> Self {
        Self {
            capacitors: Box::new(Capacitors::new(sample_rate)),
            vol: Potentiometer3::new(VOL1, 0.702),
            treble: Potentiometer3::new(TREBLE, 0.743),
            bass: Potentiometer2::new(BASS, 0.197),
            mid: Potentiometer2::new(MID, 0.331),
            bass_shift: false,
            treble_shift: true,
            bright: true,
            tubes: TubeDevices::new([TriodeModel::Rsd1; 2]),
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
            }
        );
    }

    fn register_constant_state(&self, state: &mut Self::State) {
        let mut builder = state.constant_state_builder();
        builder
            .set_input_signal(N000 as usize)
            .stamp_triode_incident(N000 as usize, N001 as usize, N002 as usize)
            .stamp_triode_incident(N013 as usize, N014 as usize, N015 as usize)
            .set_power_supply(N010 as usize, crate::VE);
        builder.finish();
    }

    fn stamp_potentiometers(&self, state: &mut Self::State) {
        state.stamp_potentiometer3_gnd(N007 as usize, N013 as usize, &self.vol);
        state.stamp_potentiometer3(N006 as usize, N007 as usize, N008 as usize, &self.treble);
        state.stamp_potentiometer2(N008 as usize, N009 as usize, &self.bass);
        state.stamp_potentiometer2_gnd(N009 as usize, &self.mid);
    }

    fn update_switches(&self, state: &mut Self::State) {
        state.update_switch(N007 as usize, N011 as usize, 0, self.bright);
        state.update_switch_gnd(N003 as usize, 1, self.bass_shift);
        state.update_switch(N005 as usize, N006 as usize, 2, self.treble_shift);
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
        state.get_voltage(N013 as usize)
    }
}
