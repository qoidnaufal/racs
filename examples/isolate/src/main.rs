use mk2cp_lib::{
    version2::{
        stage1::{Stage1, Stage1Inner},
        stage2::{Stage2, Stage2Inner},
        stage3::{Stage3, Stage3Inner},
    },
    post_eq_2::PostEq,
};

use oversampling::*;

pub struct Preamp {
    stage1: Stage1,
    stage2: Stage2,
    stage3: Stage3,
    post_eq: PostEq,
    oversampler: FixedOversampler,
}

impl Preamp {
    fn new(sample_rate: f64, mode: OversamplingMode) -> Self {
        let factor = mode.factor();

        Self {
            stage1: Stage1::new(sample_rate, factor),
            stage2: Stage2::new(sample_rate, factor),
            stage3: Stage3::new(sample_rate, factor),
            post_eq: PostEq::new(sample_rate, factor),
            oversampler: FixedOversampler::new(mode)
        }
    }

    fn prepare(&mut self) {
        self.stage1.update_pot(Stage1Inner::set_vol, 0.75);
        self.stage1.update_pot(Stage1Inner::set_treble, 0.8);
        self.stage1.update_pot(Stage1Inner::set_bass, 0.25);
        self.stage1.update_pot(Stage1Inner::set_mid, 0.33);

        self.stage2.update_pot(Stage2Inner::set_lead_drive, 0.7);

        self.stage3.update_pot(Stage3Inner::set_lead_master, 0.5);
        self.stage3.update_pot(Stage3Inner::set_master, 0.5);
    }

    fn process(&mut self, input: f64, min_max: &mut [f64]) -> f64 {
        self.oversampler.process(input, |v_in| {
            let v_in = self.stage1.process(v_in);
            if v_in < min_max[0] { min_max[0] = v_in }
            if v_in > min_max[1] { min_max[1] = v_in }

            let v_in = self.stage2.process(v_in);
            if v_in < min_max[2] { min_max[2] = v_in }
            if v_in > min_max[3] { min_max[3] = v_in }

            let v_in = self.stage3.process(v_in);
            if v_in < min_max[4] { min_max[4] = v_in }
            if v_in > min_max[5] { min_max[5] = v_in }

            self.post_eq.process(v_in)
        })
    }

    fn warm_up(&mut self, input: f64) -> f64 {
        self.oversampler.process(input, |v_in| {
            let v_in = self.stage1.process(v_in);
            let v_in = self.stage2.process(v_in);
            let v_in = self.stage3.process(v_in);
            self.post_eq.process(v_in)
        })
    }

    #[cfg(feature = "stats")]
    pub fn reset_stats(&mut self) {
        self.stage1.mna.stats.reset_stats();
        self.stage2.mna.stats.reset_stats();
        self.stage3.mna.stats.reset_stats();
        self.post_eq.mna.stats.reset_stats();
    }

    #[cfg(feature = "stats")]
    pub fn print_stats(&self, num_samples: usize) {
        let num_samples = num_samples as f64;
        let factor = self.oversampler.mode.factor();
        self.stage1.mna.stats.print_stats("stage1", num_samples * factor);
        self.stage2.mna.stats.print_stats("stage2", num_samples * factor);
        self.stage3.mna.stats.print_stats("stage3", num_samples * factor);
        self.post_eq.mna.stats.print_stats("post-eq", num_samples * factor);
    }
}

fn main() {
    let root = std::path::Path::new(&env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap();
    let input_path = root.join("assets/input7.wav");
    let sample_rate = 48e3;
    let mode = OversamplingMode::None;
    let mut p = Preamp::new(sample_rate, mode);
    p.prepare();

    println!("--- \x1B[1;32mWarming up\x1B[0m ---");
    for _ in 0..100 { p.warm_up(0.0); }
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

    match wav::test_wav_file(
        input_path, |v_in, pct| {
            let out = p.process(v_in, &mut min_max);
            if v_in > in_max { in_max = v_in }
            if v_in < in_min { in_min = v_in }
            if out > out_max { out_max = out }
            if out < out_min { out_min = out }
            print!("\rprogress: {} {pct:.2} %", "#".repeat(pct as usize));
        })
    {
        Ok(num_sample) => {
            #[cfg(feature = "stats")] let end = now.elapsed();

            println!("\n--- \x1B[1;32mFINISHED\x1B[0m ---");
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
            println!("\n--- \x1B[1;32mEXPECTED RESULTS\x1B[0m ---");
            println!("{EXPECTED}");
        },
        Err(err) => {
            println!("\n--- ERROR ENCOUTERED ---");
            println!(" > {err:?}");
        },
    }
}

const EXPECTED: &'static str = " > s1_min: 1.00, s1_max: 405.02
 > s2_min: -61.78, s2_max: 42.29
 > s3_min: -181.48, s3_max: 170.65
 > output_min: -176.74 output_max: 166.86
";
