// use mna::state2::*;
// use mna::components::jfet::*;
// use mna::components::bjt::gp::{BjtDevices, SimdGPOutput};
// use mna::components::bjt::BjtModel;
// use mna::components::linear::{Potentiometer, VariResistor};

// mna::build_nodes!(
//     NodeId {
//         // 1a   1b    3b    4a    2a    2b
//         N000, N013, N019, N023, N030, N037, // grids
//         N001, N014, N020, N024, N031, N038, // anodes
//         N002, N015, N021, N025, N032, N039, // cathodes

//         N003, N004, N005,
//         N006, N007, N008,
//         N009, N011,

//         N010, // ve
//         N027, // vc

//         N016, N017, N17B,
//         N018,
//         N022, N026, N028,
//         N029, N033, N034,
//         N035, N036, N040,

//         N041,
//         N042, // preamp output

//         // =============================
//         // Graph-EQ section
//         // =============================

//         N044, N045,
//         N046, N047, N048,
//         N049, N050, N051,

//         N052,
//         N053,

//         N054, N055, N056,
//         N057, N058, N059,
//         N060, N061, N062,
//         N063, N064, N065,
//         N066, N067, N068,
//         N069,
//     }
// );

// const NUM_NL: usize = (6 * 2) + (4 * 3);
// // const NUM_NL: usize = (6 * 2) + (4 * 2);
// const NODES: usize = NodeId::NODE_COUNT;
// const SWITCHES: usize = 9;
// const VS: usize = 4;
// const ELEM: usize = NODES + SWITCHES + VS;

// pub struct Preamp {
//     capacitors: Box<Capacitors>,
//     inductors: Inductors,

//     vol: Potentiometer,
//     treble: Potentiometer,
//     bass: VariResistor,
//     mid: VariResistor,
//     lead_drive: Potentiometer,
//     lead_master: VariResistor,
//     master: VariResistor,

//     pub bass_shift: bool,
//     pub treble_shift: bool,
//     pub bright: bool,
//     pub lead: bool,
//     pub lead_bright: bool,
//     pub deep: bool,

//     /// v1a, v1b, v3b, v4a, v2b, v2a
//     pub tubes: TubeDevices<6>,

//     pub pot80: Potentiometer,
//     pub pot240: Potentiometer,
//     pub pot750: Potentiometer,
//     pub pot22k: Potentiometer,
//     pub pot66k: Potentiometer,

//     pub bjts: BjtDevices<4>,
//     pub post_eq: bool,
// }

// /// nb, nc, ne
// const BJT_NODES: [NodeId; 12] = [
//     N044, N051, N045,
//     N046, N049, N047,
//     N048, N051, N047,
//     N049, N050, N051,
// ];

// #[inline]
// fn get_voltage(next_x: &math::vector::VecF<ELEM>, offset: usize) -> [f64; 4] {
//     [
//         next_x[BJT_NODES[offset] as usize],
//         next_x[BJT_NODES[offset + 3] as usize],
//         next_x[BJT_NODES[offset + 6] as usize],
//         next_x[BJT_NODES[offset + 9] as usize],
//     ]
// }

// impl Preamp {
//     crate::impl_preamp!(
//         set_volume1, vol, R_VOL1;
//         set_treble, treble, R_TREBLE;
//         set_bass, bass, R_BASS;
//         set_middle, mid, R_MID;
//         set_master, master, R_MASTER;
//         set_lead_drive, lead_drive, R_GAIN;
//         set_lead_master, lead_master, R_LEAD_MASTER;
//     );

//     crate::impl_preamp!(
//         bool => toggle_bright, bright;
//         bool => toggle_treble_shift, treble_shift;
//         bool => toggle_bass_shift, bass_shift;
//         bool => toggle_deep, deep;
//         bool => toggle_lead, lead;
//         bool => toggle_lead_bright, lead_bright;
//     );

//     pub fn set_tube(&mut self, model: TriodeModel, idx: usize) {
//         self.tubes.update(model, idx);
//     }

//     pub fn set_all_tube(&mut self, model: TriodeModel) {
//         self.tubes.update_all(model);
//     }

//     #[inline(always)]
//     #[cfg(target_feature = "neon")]
//     pub fn stamp_nl_neon(&self, state: &mut <Self as MnaCircuit>::State) {
//         let TriodeSimdOutput {
//             ig_eq,
//             ip_eq,
//             g_grid,
//             g_m,
//             g_plate,
//             det_inv,
//         } = &TriodeSimdOutput::calc_x6_ptr(
//             &self.tubes,
//             state.next_x.ptr(N000 as usize),
//             state.next_x.ptr(N001 as usize),
//             state.next_x.ptr(N002 as usize),
//         );
//         for i in 0..6 {
//             let ng = i;
//             let np = ng + 6;
//             let nk = ng + 12;
//             state.stamp_current_source(ng, nk, ig_eq[i]);
//             state.stamp_current_source(np, nk, ip_eq[i]);
//             state.stamp_triode_conductance(
//                 g_grid[i],
//                 g_m[i],
//                 g_plate[i],
//                 det_inv[i],
//             );
//         }

//         // let SimdEMOutput {
//         //     ic_eq,
//         //     ib_eq,
//         //     dib_dvbe,
//         //     dib_dvbc,
//         //     dic_dvbe,
//         //     dic_dvbc,
//         //     det_inv,
//         // } = self.bjts.calc_x4(
//         //     get_voltage(&state.next_x, 0),
//         //     get_voltage(&state.next_x, 1),
//         //     get_voltage(&state.next_x, 2),
//         // );

//         // for i in 0..4 {
//         //     let nb = BJT_NODES[i * 3] as usize;
//         //     let nc = BJT_NODES[i * 3 + 1] as usize;
//         //     let ne = BJT_NODES[i * 3 + 2] as usize;

//         //     state.stamp_current_source(nc, ne, ic_eq[i]);
//         //     state.stamp_current_source(nb, ne, ib_eq[i]);
//         //     state.stamp_bjt_em_conductance(
//         //         dib_dvbe[i],
//         //         dib_dvbc[i],
//         //         dic_dvbe[i],
//         //         dic_dvbc[i],
//         //         det_inv[i],
//         //     );
//         // }

//         let SimdGPOutput {
//             i_be_eq,
//             i_bc_eq,
//             i_ce_eq,
//             gmu,
//             gpi,
//             go,
//             gm,
//         } = self.bjts.calc_x4(
//             get_voltage(&state.next_x, 0),
//             get_voltage(&state.next_x, 1),
//             get_voltage(&state.next_x, 2),
//         );

//         for i in 0..4 {
//             let nb = BJT_NODES[i * 3] as usize;
//             let nc = BJT_NODES[i * 3 + 1] as usize;
//             let ne = BJT_NODES[i * 3 + 2] as usize;

//             state.stamp_current_source(nb, ne, i_be_eq[i]);
//             state.stamp_current_source(nc, ne, i_ce_eq[i]);
//             state.stamp_current_source(nb, nc, i_bc_eq[i]);
//             state.stamp_bjt_gp_conductance(
//                 gpi[i],
//                 gmu[i],
//                 go[i],
//                 gm[i],
//             );
//         }
//     }

//     #[inline(always)]
//     pub fn stamp_nl(&self, state: &mut <Self as MnaCircuit>::State) {
//         for i in 0..6 {
//             let ng = i;
//             let np = ng + 6;
//             let nk = ng + 12;

//             let output = self.tubes.calc(state.next_x[ng], state.next_x[np], state.next_x[nk], i);

//             state.stamp_current_source(ng, nk, output.ig_eq);
//             state.stamp_current_source(np, nk, output.ip_eq);
//             state.stamp_triode_conductance(
//                 output.g_grid,
//                 output.g_m,
//                 output.g_plate,
//                 output.det_inv,
//             );
//         }

//         // for i in 0..4 {
//         //     let nb = BJT_NODES[i * 3] as usize;
//         //     let nc = BJT_NODES[i * 3 + 1] as usize;
//         //     let ne = BJT_NODES[i * 3 + 2] as usize;

//         //     let output = self.bjts.calc(
//         //         state.next_x[nb],
//         //         state.next_x[nc],
//         //         state.next_x[ne],
//         //         i
//         //     );

//         //     state.stamp_current_source(nc, ne, output.ic_eq);
//         //     state.stamp_current_source(nb, ne, output.ib_eq);
//         //     state.stamp_bjt_em_conductance(
//         //         output.dib_dvbe,
//         //         output.dib_dvbc,
//         //         output.dic_dvbe,
//         //         output.dic_dvbc,
//         //         output.det_inv,
//         //     );
//         // }

//         for i in 0..4 {
//             let nb = BJT_NODES[i * 3] as usize;
//             let nc = BJT_NODES[i * 3 + 1] as usize;
//             let ne = BJT_NODES[i * 3 + 2] as usize;

//             let output = self.bjts.calc(
//                 state.next_x[nb],
//                 state.next_x[nc],
//                 state.next_x[ne],
//                 i
//             );

//             state.stamp_current_source(nb, ne, output.i_be_eq);
//             state.stamp_current_source(nc, ne, output.i_ce_eq);
//             state.stamp_current_source(nb, nc, output.i_bc_eq);
//             state.stamp_bjt_gp_conductance(
//                 output.gpi,
//                 output.gmu,
//                 output.go,
//                 output.gm,
//             );
//         }
//     }
// }

// mna::build_capacitors2!(
//     #[doc = "maybe provide a way to change some capacitor connection?"]
//     Capacitors, <Preamp as MnaCircuit>::State, ELEM, NODES, {
//         c1: 0.47e-6       => (N002,),
//         #[doc = "use 15e-6 or 22e-6"]
//         c2: 15e-6         => (N002, N003),
//         c3: 0.047e-6      => (N004, N009),
//         c4: 0.1e-6        => (N004, N008),
//         c5: 250e-12       => (N001, N006),
//         c6: 750e-12       => (N001, N005),
//         c7: 120e-12       => (N011, N013),
//         #[doc = "use 15e-6 or 22e-6. On mkv, 15e-6 is used and in parallel with 0.47e-6"]
//         c8: 15e-6         => (N015,),

//         v1a_cag: CAG      => (N001, N000),
//         v1a_cak: CAK      => (N001, N002),
//         v1a_cgk: CGK      => (N000, N002),

//         v1b_cag: CAG      => (N014, N013),
//         v1b_cak: CAK      => (N014, N015),
//         v1b_cgk: CGK      => (N013, N015),

//         #[doc = "Either use 0.1u or 0.047u"]
//         c9: 0.047e-6      => (N014, N016),
//         c10: 20e-12       => (N016, N030),
//         c11: 47e-12       => (N030,),
//         #[doc = "high-pass filter to the lead-channel"]
//         c12: 0.022e-6     => (N017, N17B),

//         #[doc = "v3b feedback cap"]
//         c14: 120e-12      => (N021, N019),
//         c15: 2.2e-6       => (N021,),
//         c17: 0.022e-6     => (N020, N022),
//         c18: 1000e-12     => (N023,),
//         #[doc = "Lead Bright capacitor"]
//         c20: 0.22e-6      => (N025, N026),
//         c21: 0.047e-6     => (N024, N028),
//         c22: 250e-12      => (N028, N029),
//         c23: 500e-12      => (N029,),

//         v3b_cag: CAG      => (N020, N019),
//         v3b_cak: CAK      => (N020, N021),
//         v3b_cgk: CGK      => (N019, N021),

//         v4a_cag: CAG      => (N024, N023),
//         v4a_cak: CAK      => (N024, N025),
//         v4a_cgk: CGK      => (N023, N025),

//         c26: 0.047e-6     => (N031, N033),
//         #[doc = "Pull Deep capacitor. Use 15e-6 or 22e-6"]
//         c31: 15e-6        => (N039, N040),
//         c32: 0.47e-6      => (N039,),
//         #[doc = "output hi-pass filter"]
//         // c33: 0.047e-6     => (N038, N042),
//         c33: 0.047e-6     => (N038, N041),

//         v2a_cag: CAG      => (N031, N030),
//         v2a_cak: CAK      => (N031, N032),
//         v2a_cgk: CGK      => (N030, N032),

//         v2b_cag: CAG      => (N038, N037),
//         v2b_cak: CAK      => (N038, N039),
//         v2b_cgk: CGK      => (N037, N039),

//         // ===================================================
//         // mods
//         // ===================================================

//         // #[doc = "Reduce the brightness on lead stage"]
//         // c19: 1000e-12     => (N010, N024),
//         // #[doc = "Feedback cap on v4a to roll-off some top end"]
//         // c20b: 120e-12     => (N023, N025),
//         // #[doc = "on ++ mod use 15e-6, mid gain switch (on mkiv) use 2.2e-6"]
//         // c24: 15e-6        => (N032,),
//         // #[doc = "Feedback cap on v2a"]
//         // c30: 120e-12      => (N037, N039),

//         // ===================================================
//         // Graph-EQ
//         // ===================================================

//         c34: 0.1e-6        => (N042, N044),
//         c35: 3.3e-6        => (N052,),
//         c36: 47e-12        => (N049, N050),
//         c37: 47e-12        => (N048, N050),
//         #[doc = "use 10u or 0.22u"]
//         c_38: 10e-6        => (N050, N053),

//         c55: 3.3e-6        => (N056, N069),
//         c56: 0.47e-6       => (N059, N069),
//         c57: 0.22e-6       => (N062, N069),
//         c58: 0.15e-6       => (N065, N069),
//         c59: 0.033e-6      => (N068, N069),
//     }
// );

// mna::build_inductors2!(
//     Inductors, <Preamp as MnaCircuit>::State, ELEM, NODES, {
//         l55: 1.0   => (N055, N056),
//         l56: 0.39  => (N058, N059),
//         l57: 0.22  => (N061, N062),
//         l58: 0.068 => (N064, N065),
//         l59: 0.033 => (N067, N068),
//     }
// );

// const R_VOL1: f64 = 1e6;
// const R_BASS: f64 = 250e3;
// const R_MID: f64 = 10e3;
// const R_TREBLE: f64 = 250e3;
// const R_GAIN: f64 = 1e6;
// const R_MASTER: f64 = 100e3;
// const R_LEAD_MASTER: f64 = 100e3;

// impl MnaCircuit for Preamp {
//     type State = NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL>;

//     fn new(sample_rate: f64) -> Self {
//         Self {
//             capacitors: Box::new(Capacitors::new(sample_rate)),
//             inductors: Inductors::new(sample_rate),
//             vol: Potentiometer::new(R_VOL1, 0.8),
//             treble: Potentiometer::new(R_TREBLE, 0.75),
//             bass: VariResistor::new(R_BASS, 0.2),
//             mid: VariResistor::new(R_MID, 0.3),
//             master: VariResistor::new(R_MASTER, 0.3),
//             lead_drive: Potentiometer::new(R_GAIN, 0.55),
//             lead_master: VariResistor::new(R_LEAD_MASTER, 0.3),
//             bass_shift: false,
//             treble_shift: true,
//             bright: true,
//             lead: true,
//             lead_bright: true,
//             deep: true,
//             tubes: TubeDevices::new([TriodeModel::Rsd1; 6]),

//             pot80: Potentiometer::new(50e3, 0.8),
//             pot240: Potentiometer::new(50e3, 0.6),
//             pot750: Potentiometer::new(50e3, 0.06),
//             pot22k: Potentiometer::new(50e3, 0.5),
//             pot66k: Potentiometer::new(50e3, 0.73),

//             bjts: BjtDevices::new([
//                 BjtModel::MPSA20,
//                 BjtModel::MPSA20,
//                 BjtModel::MPSA20,
//                 BjtModel::ECG159,
//             ]),
//             post_eq: true,
//         }
//     }

//     fn update_sample_rate(&mut self, new: f64, old: f64, state: &mut Self::State) {
//         self.capacitors.update_sample_rate(new, old, state);
//         self.inductors.update_sample_rate(new, old, state);
//     }

//     fn stamp_linear_components(&self, state: &mut Self::State) {
//         self.capacitors.stamp(state);
//         self.inductors.stamp(state);
//         mna::build_resistor!(
//             ELEM, NODES, state, {
//                 r1: 1e6       => (N000,),
//                 r2: 1.5e3     => (N002,),
//                 r3: 15e3      => (N003,),
//                 r4: 150e3     => (N010, N001),
//                 r5: 100e3     => (N001, N004),
//                 r6: 10e6      => (N005, N006),
//                 r8: 100e3     => (N010, N014),
//                 r9: 1.5e3     => (N015,),

//                 r10: 100e3    => (N016,),
//                 r11: 3.3e6    => (N016, N030),
//                 r12: 680e3    => (N030,),

//                 r13: 680e3    => (N17B, N018),
//                 r14: 475e3    => (N019,),
//                 r15: 1.5e3    => (N021,),
//                 r16: 82e3     => (N010, N020),
//                 r17: 270e3    => (N022, N023),
//                 r18: 68e3     => (N023,),
//                 r19: 270e3    => (N010, N024),  // use 270k or 274k
//                 r20: 15e3     => (N026,),       // 15e3 or 6.8e3 or 22e3 (markiv)
//                 r21: 3.3e3    => (N025,),
//                 r22: 220e3    => (N028, N029),
//                 r23: 100e3    => (N029,),

//                 r24: 1.5e3    => (N032,),       // v2a cathode
//                 r25: 100e3    => (N027, N031),
//                 r26: 47e3     => (N033, N034),
//                 r27: 150e3    => (N034, N036),
//                 r28: 3.3e3    => (N036, N037),  // 2.2k or 3.3k
//                 r29: 4.7e3    => (N036,),
//                 r30: 47e3     => (N037,),
//                 r31: 68e3     => (N040,),       // r_deep -> 68k or 15k
//                 r32: 1e3      => (N039,),       // v2b cathode -> 1.5k or 1k or 680
//                 r33: 120e3    => (N027, N038),

//                 r34: 47e3     => (N041, N042),

//                 // ===================================================
//                 // Graph-EQ
//                 // ===================================================

//                 // r35: 1e6      => (N042,),
//                 r36: 1e6      => (N044,),
//                 r37: 470e3    => (N044, N052),
//                 r38: 22e3     => (N051, N052),
//                 r39: 3.3e3    => (N045,),
//                 r40: 3.3e3    => (N045, N046),
//                 r41: 22e3     => (N047,),
//                 r42: 3.3e3    => (N048, N050),
//                 r43: 3.3e3    => (N050,),
//                 r44: 10e3     => (N053,),      // use 10e3 or 100e3
//                 r45: 1e6      => (N069,),

//                 r55: 470.0    => (N054, N055),
//                 r56: 470.0    => (N057, N058),
//                 r57: 470.0    => (N060, N061),
//                 r58: 1e3      => (N063, N064),
//                 r59: 1e3      => (N066, N067),
//             }
//         );
//     }

//     fn register_constant_state(&self, state: &mut Self::State) {
//         let mut builder = state.constant_state_builder();
//         builder.set_input_signal(N000 as usize)
//             .stamp_triode_incident(N000 as usize, N001 as usize, N002 as usize)
//             .stamp_triode_incident(N013 as usize, N014 as usize, N015 as usize)
//             .stamp_triode_incident(N019 as usize, N020 as usize, N021 as usize)
//             .stamp_triode_incident(N023 as usize, N024 as usize, N025 as usize)
//             .stamp_triode_incident(N030 as usize, N031 as usize, N032 as usize)
//             .stamp_triode_incident(N037 as usize, N038 as usize, N039 as usize)
//             .set_power_supply(N010 as usize, crate::VE)
//             .set_power_supply(N027 as usize, crate::VD)
//             .set_power_supply(N051 as usize, 24.0)
//             .stamp_bjt_gp_incident(N044 as usize, N051 as usize, N045 as usize)
//             .stamp_bjt_gp_incident(N046 as usize, N049 as usize, N047 as usize)
//             .stamp_bjt_gp_incident(N048 as usize, N051 as usize, N047 as usize)
//             .stamp_bjt_gp_incident(N049 as usize, N050 as usize, N051 as usize);
//         builder.finish();
//     }

//     fn stamp_potentiometers(&self, state: &mut Self::State) {
//         state.stamp_potentiometer(N006 as usize, N007 as usize, N008 as usize, &self.treble);
//         state.stamp_vari_resistor(N008 as usize, N009 as usize, &self.bass);
//         state.stamp_vari_resistor_gnd(N009 as usize, &self.mid);
//         state.stamp_potentiometer_gnd(N007 as usize, N013 as usize, &self.vol);
//         state.stamp_potentiometer_gnd(N018 as usize, N019 as usize, &self.lead_drive);
//         state.stamp_vari_resistor(N034 as usize, N035 as usize, &self.lead_master);
//         state.stamp_vari_resistor_gnd(N042 as usize, &self.master);

//         state.stamp_potentiometer(N048 as usize, N054 as usize, N046 as usize, &self.pot80);
//         state.stamp_potentiometer(N048 as usize, N057 as usize, N046 as usize, &self.pot240);
//         state.stamp_potentiometer(N048 as usize, N060 as usize, N046 as usize, &self.pot750);
//         state.stamp_potentiometer(N048 as usize, N063 as usize, N046 as usize, &self.pot22k);
//         state.stamp_potentiometer(N048 as usize, N066 as usize, N046 as usize, &self.pot66k);
//     }

//     fn update_switches(&self, state: &mut Self::State) {
//         state.update_switch(N007 as usize, N011 as usize, 0, self.bright);
//         state.update_switch_gnd(N003 as usize, 1, self.bass_shift);
//         state.update_switch(N005 as usize, N006 as usize, 2, self.treble_shift);
//         state.update_switch(N016 as usize, N017 as usize, 3, self.lead);
//         state.update_switch(N029 as usize, N030 as usize, 4, self.lead);
//         state.update_switch_gnd(N035 as usize, 5, self.lead);
//         state.update_switch_gnd(N026 as usize, 6, self.lead_bright);
//         state.update_switch_gnd(N040 as usize, 7, self.deep);

//         state.update_switch_gnd(N069 as usize, 8, self.post_eq);
//     }

//     fn stamp_reactive_state(&self, state: &mut Self::State) {
//         self.capacitors.stamp_z_state(state);
//         self.inductors.stamp_z_state(state);
//     }

//     fn stamp_non_linear(&self, state: &mut Self::State) {
//         #[cfg(target_feature = "neon")]
//         self.stamp_nl_neon(state);

//         #[cfg(not(target_feature = "neon"))]
//         self.stamp_nl(state)
//     }

//     fn process(&mut self, state: &mut Self::State) -> f64 {
//         state.solve(self);
//         self.capacitors.update_z_state(state);
//         self.inductors.update_z_state(state);
//         state.get_voltage(N053 as usize) * 1e3
//     }
// }

// #[derive(Clone, Copy)]
// pub struct TubeVoltage {
//     v_g: [f64; 2],
//     v_p: [f64; 2],
//     v_k: [f64; 2],
// }

// impl mna::VoltageRecorder for TubeVoltage {
//     fn new() -> Self {
//         Self {
//             // min, max
//             v_g: [100.0, -100.0],
//             v_p: [500.0, -100.0],
//             v_k: [100.0, -100.0],
//         }
//     }

//     fn variable_counts() -> usize {
//         3
//     }

//     fn record(&mut self, v: &[f64], idx: usize) {
//         debug_assert!(idx < 6);

//         let v_g = v[idx];
//         let v_p = v[idx + 6];
//         let v_k = v[idx + 12];

//         if v_g < self.v_g[0] { self.v_g[0] = v_g }
//         if v_g > self.v_g[1] { self.v_g[1] = v_g }
//         if v_p < self.v_p[0] { self.v_p[0] = v_p }
//         if v_p > self.v_p[1] { self.v_p[1] = v_p }
//         if v_k < self.v_k[0] { self.v_k[0] = v_k }
//         if v_k > self.v_k[1] { self.v_k[1] = v_k }
//     }

//     fn fmt_width(&self, widths: &mut [usize]) {
//         let v_g = self.v_g.iter().fold(0usize, |dv, v| dv.max(self.fmt_space(*v)));
//         let v_p = self.v_p.iter().fold(0usize, |dv, v| dv.max(self.fmt_space(*v)));
//         let v_k = self.v_k.iter().fold(0usize, |dv, v| dv.max(self.fmt_space(*v)));
//         widths[0] = widths[0].max(v_g);
//         widths[1] = widths[1].max(v_p);
//         widths[2] = widths[2].max(v_k);
//     }

//     fn write(&self, f: &mut core::fmt::Formatter<'_>, widths: &[usize], idx: usize) -> core::fmt::Result {
//         let suffix = match idx {
//             0 => "1a",
//             1 => "1b",
//             2 => "4a",
//             3 => "3b",
//             4 => "2b",
//             5 => "2a",
//             _ => panic!("There are only 6 tubes!"),
//         };

//         let v_g = self.fmt_string(self.v_g[0], self.v_g[1], widths[0], "vg", suffix);
//         let v_p = self.fmt_string(self.v_p[0], self.v_p[1], widths[1], "vp", suffix);
//         let v_k = self.fmt_string(self.v_k[0], self.v_k[1], widths[2], "vk", suffix);

//         write!(f, "{v_g}, {v_p}, {v_k},")
//     }
// }

// #[derive(Clone, Copy)]
// pub struct JunctionVoltage {
//     v_be: [f64; 2],
//     v_bc: [f64; 2],
//     v_ce: [f64; 2],
// }

// impl mna::VoltageRecorder for JunctionVoltage {
//     fn new() -> Self {
//         Self {
//             // min, max
//             v_be: [300.0, -300.0],
//             v_bc: [300.0, -300.0],
//             v_ce: [300.0, -300.0],
//         }
//     }

//     fn variable_counts() -> usize {
//         3
//     }

//     fn record(&mut self, v: &[f64], idx: usize) {
//         let v_b = v[BJT_NODES[idx * 3] as usize];
//         let v_c = v[BJT_NODES[idx * 3 + 1] as usize];
//         let v_e = v[BJT_NODES[idx * 3 + 2] as usize];

//         let v_be = v_b - v_e;
//         let v_ce = v_c - v_e;
//         let v_bc = v_be - v_ce;

//         if v_be < self.v_be[0] { self.v_be[0] = v_be }
//         if v_be > self.v_be[1] { self.v_be[1] = v_be }
//         if v_bc < self.v_bc[0] { self.v_bc[0] = v_bc }
//         if v_bc > self.v_bc[1] { self.v_bc[1] = v_bc }
//         if v_ce < self.v_ce[0] { self.v_ce[0] = v_ce }
//         if v_ce > self.v_ce[1] { self.v_ce[1] = v_ce }
//     }

//     fn fmt_width(&self, widths: &mut [usize]) {
//         let v_be = self.v_be.iter().fold(0usize, |dv, v| dv.max(self.fmt_space(*v)));
//         let v_bc = self.v_bc.iter().fold(0usize, |dv, v| dv.max(self.fmt_space(*v)));
//         let v_ce = self.v_ce.iter().fold(0usize, |dv, v| dv.max(self.fmt_space(*v)));
//         widths[0] = widths[0].max(v_be);
//         widths[1] = widths[1].max(v_bc);
//         widths[2] = widths[2].max(v_ce);
//     }

//     fn write(&self, f: &mut core::fmt::Formatter<'_>, widths: &[usize], idx: usize) -> core::fmt::Result {
//         // let suffix = [b'q', idx as u8 + 48];
//         // let suffix = str::from_utf8(&suffix).unwrap();
//         let v_be = self.fmt_string(self.v_be[0], self.v_be[1], widths[0], "vbe", idx);
//         let v_bc = self.fmt_string(self.v_bc[0], self.v_bc[1], widths[1], "vbc", idx);
//         let v_ce = self.fmt_string(self.v_ce[0], self.v_ce[1], widths[1], "vce", idx);

//         write!(f, "{v_be}, {v_bc}, {v_ce},")
//     }
// }

// #[cfg(test)]
// mod fet {
//     use super::*;
//     use mna::{DeviceVoltages, state2::{Circuit2, MnaState2}};

//     #[test]
//     fn all() {
//         let mut p: Circuit2<Preamp> = Circuit2::new(48e3);

//         for _ in 0..48000 { p.process(0.0); }
//         #[cfg(feature = "stats")] p.state.reset_stats();

//         let mut tube_voltages = DeviceVoltages::<6, TubeVoltage>::new("TubeVoltages");
//         let mut bjt_voltages = DeviceVoltages::<4, JunctionVoltage>::new("JunctionVoltages");

//         let mut out_min = 1f64;
//         let mut out_max = -1f64;

//         let mut preamp_out_min = 1f64;
//         let mut preamp_out_max = -1f64;

//         const NUM_SAMPLE: usize = 48000;

//         for _ in 0..NUM_SAMPLE {
//             // let t = i as f64 / 48e3;
//             // let v_in = (2.0 * core::f64::consts::PI * 440.0 * t).sin() * 12.0;
//             let v_in = 0.0;
//             let out = p.process(v_in);
//             let preamp_out = p.state.get_voltage(N042 as usize);
//             tube_voltages.record(p.state.voltages());
//             bjt_voltages.record(p.state.voltages());
//             if preamp_out > preamp_out_max { preamp_out_max = preamp_out }
//             if preamp_out < preamp_out_min { preamp_out_min = preamp_out }
//             if out > out_max { out_max = out }
//             if out < out_min { out_min = out }
//         }
//         #[cfg(feature = "stats")] p.state.print_stats("post-eq", NUM_SAMPLE as f64);
//         println!("> preamp_out_min: {preamp_out_min:.2}, preamp_out_max: {preamp_out_max:.2}");
//         println!("> out_min: {out_min:.2}, out_max: {out_max:.2}");
//         println!("{tube_voltages:?}");
//         println!("{bjt_voltages:?}");
//     }
// }
