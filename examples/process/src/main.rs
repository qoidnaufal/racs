// use mk2cp_lib::version1::v1a::V1AStage;
// use mk2cp_lib::version1::v1b::LeadStage;
// use mk2cp_lib::version1::v2a::V2AStage;
// use mk2cp_lib::version1::v2b::V2BStage;
// use mk2cp_lib::post_eq::PostEq;

// use oversampling::*;

// pub struct Preamp {
//     stage1: V1AStage,
//     stage2: LeadStage,
//     v2a: V2AStage,
//     v2b: V2BStage,
//     post_eq: PostEq,
//     oversampler: FixedOversampler,
// }

// impl Preamp {
//     fn new(sample_rate: f64, mode: OversamplingMode) -> Self {
//         let factor = mode.factor_f();

//         let mut this = Self {
//             stage1: V1AStage::new(),
//             stage2: LeadStage::new(),
//             v2a: V2AStage::new(),
//             v2b: V2BStage::new(),
//             post_eq: PostEq::new(),
//             oversampler: FixedOversampler::new(mode)
//         };

//         this.stage1.set_sample_rate(sample_rate, factor);
//         this.stage2.set_sample_rate(sample_rate, factor);
//         this.v2a.set_sample_rate(sample_rate, factor);
//         this.v2b.set_sample_rate(sample_rate, factor);
//         this.post_eq.set_sample_rate(sample_rate, factor);

//         this.post_eq.circuit.set_80_hz(0.5 * (1.0 + 6.0 / 12.0));
//         this.post_eq.circuit.set_240_hz(0.5 * (1.0 + 5.0 / 12.0));
//         this.post_eq.circuit.set_750_hz(0.5 * (1.0 + -7.0 / 12.0));
//         this.post_eq.circuit.set_2200_hz(0.5 * (1.0 + 3.0 / 12.0));
//         this.post_eq.circuit.set_6600_hz(0.5 * (1.0 + 4.0 / 12.0));

//         this
//     }

//     fn process(&mut self, input: f64) -> f64 {
//         self.oversampler.process(input, |v_in| {
//             let v_in = self.stage1.process(v_in);
//             let v_in = self.stage2.process(v_in);
//             let v_in = self.v2a.process(v_in);
//             let v_in = self.v2b.process(v_in);
//             self.post_eq.process(v_in)
//         })
//     }

//     fn warm_up(&mut self, v_in: f64) {
//         let v_in = self.stage1.process(v_in);
//         let v_in = self.stage2.process(v_in);
//         let v_in = self.v2a.process(v_in);
//         let v_in = self.v2b.process(v_in);
//         self.post_eq.process(v_in);
//     }

//     #[cfg(feature = "stats")]
//     pub fn reset_stats(&mut self) {
//         self.stage1.mna.reset_stats();
//         self.stage2.mna.reset_stats();
//         self.v2a.mna.reset_stats();
//         self.v2b.mna.reset_stats();
//         self.post_eq.mna.reset_stats();
//     }

//     #[cfg(feature = "stats")]
//     pub fn print_stats(&self) {
//         self.stage1.mna.print_stats("v1a");
//         self.stage2.mna.print_stats("lead_stage");
//         self.v2a.mna.print_stats("v2a");
//         self.v2b.mna.print_stats("v2b");
//         self.post_eq.mna.print_stats("post-eq");
//     }
// }

// fn main() {
//     let input_path = "./assets/input7.wav";
//     let output_path = "./assets/v1_i7_x1_ehx_all.wav";
//     let sample_rate = 48e3;
//     let mode = OversamplingMode::None;
//     let mut p = Preamp::new(sample_rate, mode);

//     println!("--- Warming up ---");
//     for _ in 0..100_000 { p.warm_up(0.0) }
//     #[cfg(feature = "stats")] p.reset_stats();
//     println!("--- Working on: {input_path:?} -> {output_path:?} ---");

//     #[cfg(feature = "stats")] let now = std::time::Instant::now();
//     let mut min = 1.0;
//     let mut max = -1.0;
//     let freq: f64 = 410.0;
//     let freq = freq.recip();
//     match wav::process_wav_file(
//         input_path, output_path, |v_in, pct| {
//             let out = p.process(v_in);
//             if out > max { max = out }
//             if out < min { min = out }
//             print!("\rprogress: {} {pct:.2} %", "#".repeat(pct as usize));
//             out * freq
//         })
//     {
//         Ok(num_sample) => {
//             #[cfg(feature = "stats")] let end = now.elapsed();

//             println!("\n--- FINISHED: written to: {output_path} ---");
//             let _ = num_sample;

//             #[cfg(feature = "stats")]
//             {
//                 p.print_stats();

//                 let time_per_sample = end.div_f64(num_sample as f64);

//                 println!(" > samples: {num_sample}");
//                 println!(" > time taken: {end:?}");
//                 println!(" > time per sample: {time_per_sample:?}");
//                 println!(" > time per cycle: {:.2?}", time_per_sample * 48000);
//             }
//             println!("vmin: {min:.2} vmax: {max:.2}");
//         },
//         Err(err) => {
//             println!("\n--- ERROR ENCOUTERED ---");
//             println!(" > {err:?}");
//         },
//     }
// }

fn main() {}
