use mna::state2::Circuit2;
use mk2cp_lib::{
    // stage1::Stage1,
    // stage2b::Stage2,
    // stage3::Stage3,
    preamp2::Preamp,
    post_eq::GraphEq,
};

use sampler::*;

pub struct Mk2cp {
    preamp: Circuit2<Preamp>,
    // stage1: Circuit<Stage1>,
    // stage2: Circuit<Stage2>,
    // stage3: Circuit<Stage3>,
    post_eq: Circuit2<GraphEq>,
    sampler: Sampler,
}

impl Mk2cp {
    fn new(sample_rate: f64, mode: OversamplingMode) -> Self {
        let sample_rate = sample_rate * mode.factor();

        Self {
            preamp: Circuit2::new(sample_rate),
            // stage1: Circuit::new(sample_rate),
            // stage2: Circuit::new(sample_rate),
            // stage3: Circuit::new(sample_rate),
            post_eq: Circuit2::new(sample_rate),
            sampler: Sampler::new(mode)
        }
    }

    fn process(&mut self, input: f64, min_max: &mut [f64]) -> f64 {
        self.sampler.process(input, |v_in| {
            // let v_in = self.stage1.process(v_in);
            // if v_in < min_max[0] { min_max[0] = v_in }
            // if v_in > min_max[1] { min_max[1] = v_in }

            // let v_in = self.stage2.process(v_in);
            // if v_in < min_max[2] { min_max[2] = v_in }
            // if v_in > min_max[3] { min_max[3] = v_in }

            // let v_in = self.stage3.process(v_in);
            // if v_in < min_max[4] { min_max[4] = v_in }
            // if v_in > min_max[5] { min_max[5] = v_in }

            let preamp_out = self.preamp.process(v_in);
            let s1_out = self.preamp.state.x[27];
            let s2_out = self.preamp.state.x[35];
            if s1_out < min_max[0] { min_max[0] = s1_out }
            if s1_out > min_max[1] { min_max[1] = s1_out }
            if s2_out < min_max[2] { min_max[2] = s2_out }
            if s2_out > min_max[3] { min_max[3] = s2_out }
            if preamp_out < min_max[4] { min_max[4] = preamp_out }
            if preamp_out > min_max[5] { min_max[5] = preamp_out }

            self.post_eq.process(preamp_out)
        })
    }

    fn warm_up(&mut self) {
        self.sampler.process(0.0, |input| {
            let preamp_out = self.preamp.process(input);
            // let out1 = self.stage1.process(input);
            // let out2 = self.stage2.process(out1);
            // let out3 = self.stage3.process(out2);
            self.post_eq.process(preamp_out)
        });
    }

    #[cfg(feature = "stats")]
    pub fn reset_stats(&mut self) {
        self.preamp.state.stats.reset_stats();
        // self.stage1.state.stats.reset_stats();
        // self.stage2.state.stats.reset_stats();
        // self.stage3.state.stats.reset_stats();
        self.post_eq.state.stats.reset_stats();
    }

    #[cfg(feature = "stats")]
    pub fn print_stats(&self, num_samples: usize) {
        let factor = self.sampler.mode.factor();
        let num_samples = num_samples as f64 * factor;
        self.preamp.state.stats.print_stats("preamp", num_samples);
        // self.stage1.state.stats.print_stats("stage1", num_samples);
        // self.stage2.state.stats.print_stats("stage2", num_samples);
        // self.stage3.state.stats.print_stats("stage3", num_samples);
        self.post_eq.state.stats.print_stats("post-eq", num_samples);
    }
}

#[inline]
fn process_audio_file(p: &mut Mk2cp) {
    let root = std::path::Path::new(&env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap();
    let input_path = root.join("assets/input7.wav");
    let output_path = root.join("assets/bjt.wav");

    println!("--- \x1B[1;32mWarming up\x1B[0m ---");
    for _ in 0..48000 { p.warm_up() }
    #[cfg(feature = "stats")] p.reset_stats();
    println!("--- \x1B[1;32mWorking on:\x1B[0m {input_path:?} ---");

    #[cfg(feature = "stats")] let now = std::time::Instant::now();

    let mut in_min = 1.0;
    let mut in_max = -1.0;

    let mut out_min = 1.0;
    let mut out_max = -1.0;

    let mut min_max = [
        1.0, -1.0,
        1.0, -1.0,
        1.0, -1.0
    ];

    match wav::process_wav_file(
        input_path, &output_path, |v_in, pct| {
            let out = p.process(v_in, &mut min_max);
            if v_in > in_max { in_max = v_in }
            if v_in < in_min { in_min = v_in }
            if out > out_max { out_max = out }
            if out < out_min { out_min = out }
            print!("\rprogress: {} {pct:.2} %", "#".repeat(pct as usize));
            out / 42.0
        })
    {
        Ok(num_sample) => {
            #[cfg(feature = "stats")] let end = now.elapsed();

            println!("\n--- \x1B[1;32mFINISHED: \x1B[0m {output_path:?} ---");
            let _ = num_sample;

            #[cfg(feature = "stats")]
            {
                p.print_stats(num_sample);

                let time_per_sample = end.div_f64(num_sample as f64);

                println!(" > samples: {num_sample}");
                println!(" > time taken: {end:?}");
                println!(" > time per sample: {time_per_sample:?}");
                println!(" > time per cycle: {:.2?}", time_per_sample * 48000);
            }
            println!("\n--- \x1B[1;32mPROCESSING RESULTS\x1B[0m ---");
            println!(" > input_min: {in_min:.2} input_max: {in_max:.2}");
            min_max.chunks_exact(2).enumerate().for_each(|(i, val)| {
                let i = i + 1;
                println!(" > s{i}_min: {:.2}, s{i}_max: {:.2}", val[0], val[1]);
            });
            println!(" > output_min: {out_min:.2} output_max: {out_max:.2}");
        },
        Err(err) => {
            println!("\n--- ERROR ENCOUTERED ---");
            println!(" > {err:?}");
        },
    }
}

fn main() {
    let sample_rate = 48e3;
    let mode = OversamplingMode::None;
    let mut p = Mk2cp::new(sample_rate, mode);
    // p.post_eq.model.flat();
    // p.post_eq.model.set_active(false);

    process_audio_file(&mut p);
}

 // > samples: 1933582
 // > time taken: 11.676909542s
 // > time per sample: 6.039µs
 // > time per cycle: 289.87ms
