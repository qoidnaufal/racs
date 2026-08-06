use mna::state2::{NonLinearState2, MnaCircuit};
use mna::components::linear::VariResistor;
use mna::components::triode::*;
use mna::components::pentode::*;

mna::build_nodes!(
    NodeId {
        N000, N001, N002,
        N003, N004, N005,
        N006, N007, N008,
        N009, N010, N011,
        N012, N013, N014,

        N015, N016, N017, N018, // N019,
        N021, N022, N023, N024, // N025,
        N027, N028, N029,       // N030,
        N032, N033, N034, N035, // N036,

        N038,
        N039,
        N040,
        N041,
        N042,
    }
);

const NODES: usize = NodeId::NODE_COUNT;
const NUM_NL: usize = 2 * 2 + 4 * 3;
const SWITCHES: usize = 1;
const TRANSFORMER_WINDING: usize = 3;
const VS: usize = 5 + TRANSFORMER_WINDING - 1;
const ELEM: usize = NODES + SWITCHES + VS;

mna::build_capacitors2!(
    Capacitors, <PowerAmp as MnaCircuit>::State, ELEM, NODES, {
        c1: 0.1e-6    => (N000, N001),
        c2: 0.1e-6    => (N002, N012),
        c3: 250e-12   => (N002, N005),
        c4: 0.1e-6    => (N005, N014),
        c5: 120e-12   => (N011, N005),
        c6: 0.1e-6    => (N004, N007),
        c7: 5e-9      => (N007, N009),
        c8: 0.047e-6  => (N008,),

        v5a_cag: CAG  => (N002, N001),
        v5a_cak: CAK  => (N002, N003),
        v5a_cgk: CGK  => (N001, N003),

        v5b_cag: CAG  => (N005, N004),
        v5b_cak: CAK  => (N005, N003),
        v5b_cgk: CGK  => (N004, N003),

        v8_cag: ValveModel::GC6L6.cag() => (N017, N015),
        v8_cak: ValveModel::GC6L6.cak() => (N017, N018),
        v8_cgk: ValveModel::GC6L6.cgk() => (N015, N018),

        v6_cag: ValveModel::GC6L6.cag() => (N023, N021),
        v6_cak: ValveModel::GC6L6.cak() => (N023, N024),
        v6_cgk: ValveModel::GC6L6.cgk() => (N021, N024),

        v7_cag: ValveModel::GC6L6.cag() => (N029, N027),
        v7_cak: ValveModel::GC6L6.cak() => (N029, N024),
        v7_cgk: ValveModel::GC6L6.cgk() => (N027, N024),

        v9_cag: ValveModel::GC6L6.cag() => (N034, N032),
        v9_cak: ValveModel::GC6L6.cak() => (N034, N035),
        v9_cgk: ValveModel::GC6L6.cgk() => (N032, N035),
    }
);

pub struct PowerAmp {
    capacitors: Box<Capacitors>,
    pressence: VariResistor,
    simul_class: bool,

    triodes: TubeDevices<2>,
    valves: ValveDevices<4>,
}

const TRIODE_NODES: [NodeId; 6] = [
    N001, N002, N003,
    N004, N005, N003,
];

const VALVE_NODES: [NodeId; 16] = [
    N015, N016, N017, N018, // N019,
    N021, N022, N023, N024, // N025,
    N027, N028, N029, N024, // N030,
    N032, N033, N034, N035, // N036,
];

impl PowerAmp {
    #[inline]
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
            } = TriodeSimdOutput::calc_x2(
                &self.triodes,
                [state.next_x[N001 as usize], state.next_x[N004 as usize]],
                [state.next_x[N002 as usize], state.next_x[N005 as usize]],
                [state.next_x[N003 as usize], state.next_x[N003 as usize]],
            );
            for i in 0..2 {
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
                );
            }
        }
        {
            let (pentode, diode) = SimdPentodeOutput::reefman_simplified_x4(
                &self.valves,
                SimdValveNodeVoltages {
                    v_g: [state.next_x[N015 as usize], state.next_x[N021 as usize], state.next_x[N027 as usize], state.next_x[N032 as usize]],
                    v_s: [state.next_x[N016 as usize], state.next_x[N022 as usize], state.next_x[N028 as usize], state.next_x[N033 as usize]],
                    v_p: [state.next_x[N017 as usize], state.next_x[N023 as usize], state.next_x[N029 as usize], state.next_x[N034 as usize]],
                    v_k: [state.next_x[N018 as usize], state.next_x[N024 as usize], state.next_x[N024 as usize], state.next_x[N035 as usize]],
                },
                // [state.x[N019 as usize], state.x[N025 as usize], state.x[N030 as usize], state.x[N036 as usize]]
            );
            for i in 0..4 {
                let offset = i * 4;
                let ng = VALVE_NODES[offset] as usize;
                let ns = VALVE_NODES[offset + 1] as usize;
                let np = VALVE_NODES[offset + 2] as usize;
                let nk = VALVE_NODES[offset + 3] as usize;
                // let nx = VALVE_NODES[offset + 4] as usize;
                state.stamp_current_source(ng, nk, diode.i_eq[i]);
                state.stamp_current_source(ns, nk, pentode.is_eq[i]);
                state.stamp_current_source(np, nk, pentode.ip_eq[i]);
                state.stamp_pentode_conductance(
                    diode.g[i],
                    pentode.g_screen[i],
                    pentode.g_sg[i],
                    pentode.g_plate[i],
                    pentode.g_m1[i],
                    pentode.g_m2[i],
                );
                // state.stamp_diode_conductance(diode.g[i], i);
            }
        }
    }

    #[inline]
    pub fn stamp_nl(&self, state: &mut <Self as MnaCircuit>::State) {
        for i in 0..2 {
            let offset = i * 3;
            let ng = TRIODE_NODES[offset] as usize;
            let np = TRIODE_NODES[offset + 1] as usize;
            let nk = TRIODE_NODES[offset + 2] as usize;
            let output = self.triodes.calc(state.next_x[ng], state.next_x[np], state.next_x[nk], i);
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
            let offset = i * 4;
            let ng = VALVE_NODES[offset] as usize;
            let ns = VALVE_NODES[offset + 1] as usize;
            let np = VALVE_NODES[offset + 2] as usize;
            let nk = VALVE_NODES[offset + 3] as usize;
            // let nx = VALVE_NODES[offset + 4] as usize;
            let (pentode, diode) = self.valves
                .reefman_simplified(
                    ValveNodeVoltages {
                        v_g: state.next_x[ng],
                        v_s: state.next_x[ns],
                        v_p: state.next_x[np],
                        v_k: state.next_x[nk],
                    },
                i
            );
            state.stamp_current_source(ng, nk, diode.i_eq);
            state.stamp_current_source(ns, nk, pentode.is_eq);
            state.stamp_current_source(np, nk, pentode.ip_eq);
            state.stamp_pentode_conductance(
                diode.g,
                pentode.g_screen,
                pentode.g_sg,
                pentode.g_plate,
                pentode.g_m1,
                pentode.g_m2,
            );
            // state.stamp_diode_conductance(diode.g[i], i);
        }
    }
}

const PRESENCE: f64 = 250e3;

impl MnaCircuit for PowerAmp {
    type State = NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL>;

    fn new(sample_rate: f64) -> Self {
        Self {
            capacitors: Box::new(Capacitors::new(sample_rate)),
            pressence: VariResistor::new(PRESENCE, 0.5),
            simul_class: true,
            triodes: TubeDevices::new([TriodeModel::Rsd1; 2]),
            valves: ValveDevices::new([ValveModel::GC6L6; 4]),
        }
    }

    fn update_sample_rate(&mut self, new: f64, old: f64, state: &mut Self::State) {
        self.capacitors.update_sample_rate(new, old, state);
    }

    fn stamp_linear_components(&self, state: &mut Self::State) {
        mna::build_resistor!(
            ELEM, NODES, state, {
                r102: 100e3 => (N001, N006),
                r103: 470.0 => (N003, N006),
                r104: 150e3 => (N004, N006),
                r105: 22e3  => (N006, N007),
                r106: 1.5e3 => (N008, N007),
                r107: 56e3  => (N009, N007),
                r108: 3.3e3 => (N008,),
                r109: 3.3e3 => (N009, N010),

                r_out: 8.0  => (N042,),

                r110: 82e3  => (N002, N011),
                r111: 91e3  => (N005, N011),
                r112: 220e3 => (N012, N013),
                r113: 220e3 => (N014, N013),

                r114: 220e3 => (N012, N015),
                r115: 1e6   => (N015,),
                r116: 470.0 => (N039, N016),
                // rgk1: 1.5e3 => (N015, N019),
                rak1: 100e3 => (N017, N018),

                r117: 2.2e3 => (N012, N021),
                r118: 470.0 => (N038, N022),
                // rgk2: 1.5e3 => (N021, N025),
                rak2: 100e3 => (N023, N024),

                r119: 2.2e3 => (N014, N027),
                r120: 470.0 => (N038, N028),
                // rgk3: 1.5e3 => (N027, N030),
                rak3: 100e3 => (N029, N024),

                r121: 220e3 => (N014, N032),
                r122: 1e6   => (N032,),
                r123: 470.0 => (N040, N033),
                // rgk4: 1.5e3 => (N032, N036),
                rak4: 100e3 => (N034, N035),
            }
        );
    }

    fn register_constant_state(&self, state: &mut Self::State) {
        state.constant_state_builder()
            .set_input_signal(N000 as usize)
            .set_power_supply(N011 as usize, crate::VC)
            .set_power_supply(N013 as usize, -52.0)
            .set_power_supply(N038 as usize, crate::VB)
            .set_power_supply(N041 as usize, crate::VA)
            .stamp_triode_incident(N001 as usize, N002 as usize, N003 as usize)
            .stamp_triode_incident(N004 as usize, N005 as usize, N003 as usize)
            .stamp_pentode_incident(N015 as usize, N016 as usize, N017 as usize, N018 as usize)
            .stamp_pentode_incident(N021 as usize, N022 as usize, N023 as usize, N024 as usize)
            .stamp_pentode_incident(N027 as usize, N028 as usize, N029 as usize, N024 as usize)
            .stamp_pentode_incident(N032 as usize, N033 as usize, N034 as usize, N035 as usize)
            // .stamp_diode_incident(N019 as usize, N018 as usize)
            // .stamp_diode_incident(N025 as usize, N024 as usize)
            // .stamp_diode_incident(N030 as usize, N024 as usize)
            // .stamp_diode_incident(N036 as usize, N035 as usize)
            .stamp_transformer3_gnd(N039 as usize, N040 as usize, N041 as usize, N042 as usize, 20.6, 20.6)
            .stamp_switch_incident_gnd(N024 as usize)
            .finish();
    }

    fn stamp_potentiometers(&self, state: &mut Self::State) {
        state.stamp_vari_resistor(N042 as usize, N010 as usize, &self.pressence);
    }

    fn update_switches(&self, state: &mut Self::State) {
        state.update_switch_gnd(N024 as usize, 0, self.simul_class);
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
        state.get_voltage(N042 as usize)
    }
}

#[cfg(test)]
mod power_amp_test {
    #![allow(unused)]
    use super::*;
    use mna::state2::{Circuit2, MnaState2};

    const NUM_SAMPLE: usize = 400;

    fn sine_wave() -> Box<[f64]> {
        (0..NUM_SAMPLE).map(|n| {
            let t = n as f64 / 48e3;
            (2.0 * core::f64::consts::PI * 440.0 * t).sin()
        })
        .collect()
    }

    #[test]
    fn pow() {
        let mut c: Circuit2<PowerAmp> = Circuit2::new(48e3);
        // c.state.set_input(0.0);
        // c.model.stamp_reactive_state(&mut c.state);
        // c.state.a.a_inv.matrix.copy_data(&c.state.constant_state);
        // c.model.stamp_potentiometers(&mut c.state);
        // c.model.update_switches(&mut c.state);
        c.model.stamp_nl_neon(&mut c.state);
        println!("{:?}", c.state.a.c_inv);
        // println!("{:?}", c.state.a.a_inv.matrix);

        // for _ in 0..48000 { c.process(0.0); }
        // #[cfg(feature = "stats")] c.state.stats.reset_stats();

        // let input = sine_wave();
        // for i in 0..NUM_SAMPLE {
        //     // let v_in = 0.0;
        //     let v_in = input[i];
        //     let out = c.process(v_in);
        // }
        // #[cfg(feature = "stats")] c.state.stats.print_stats("power-amp", NUM_SAMPLE as f64);
    }
}
