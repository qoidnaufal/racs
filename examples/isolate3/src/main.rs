use mk2cp_lib::{
    coupling::v1a_v1b_coupling::Stage1,
    coupling::v3b_v4a_coupling::Stage2,
    coupling::v2a_v2b_coupling::Stage3,
    post_eq::PostEq,
    Sample,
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
    fn new(sample_rate: Sample, mode: OversamplingMode) -> Self {
        let factor = mode.factor_f();

        Self {
            stage1: Stage1::with_sample_rate(sample_rate * factor),
            stage2: Stage2::with_sample_rate(sample_rate * factor),
            stage3: Stage3::with_sample_rate(sample_rate * factor),
            post_eq: PostEq::with_sample_rate(sample_rate * factor),
            oversampler: FixedOversampler::new(mode)
        }
    }

    fn process(&mut self, input: Sample) -> Sample {
        self.oversampler.process(input, |v_in| {
            let v_in = self.stage1.process(v_in);
            let v_in = self.stage2.process(v_in);
            let v_in = self.stage3.process(v_in);
            self.post_eq.process(v_in)
        })
    }

    #[cfg(feature = "stats")]
    pub fn reset_stats(&mut self) {
        self.stage1.mna.reset_stats();
        self.stage2.mna.reset_stats();
        self.stage3.mna.reset_stats();
        self.post_eq.mna.reset_stats();
    }

    #[cfg(feature = "stats")]
    pub fn print_stats(&self) {
        self.stage1.mna.print_stats("stage1");
        self.stage2.mna.print_stats("stage2");
        self.stage3.mna.print_stats("stage3");
        self.post_eq.mna.print_stats("post-eq");
    }
}

fn main() {
    let input_path = "./assets/input5.wav";
    let sample_rate = 48e3;
    let mode = OversamplingMode::None;
    let mut p = Preamp::new(sample_rate, mode);

    println!("--- Warming up ---");
    for _ in 0..100 { p.process(0.0); }
    #[cfg(feature = "stats")] p.reset_stats();
    println!("--- Working on: {input_path:?} ---");

    #[cfg(feature = "stats")] let now = std::time::Instant::now();

    let mut min = 1.0;
    let mut max = -1.0;

    match wav::test_wav_file(
        input_path, |v_in, pct| {
            let out = p.process(v_in);
            if out > max { max = out }
            if out < min { min = out }
            print!("\rprogress: {} {pct:.2} %", "#".repeat(pct as usize));
        })
    {
        Ok(num_sample) => {
            #[cfg(feature = "stats")] let end = now.elapsed();

            println!("\n--- FINISHED ---");
            let _ = num_sample;

            #[cfg(feature = "stats")]
            {
                p.print_stats();

                #[cfg(not(feature = "f32"))]
                let time_per_sample = end.div_f64(num_sample as Sample);
                #[cfg(feature = "f32")]
                let time_per_sample = end.div_f32(num_sample as Sample);

                println!(" > samples: {num_sample}");
                println!(" > time taken: {end:?}");
                println!(" > time per sample: {time_per_sample:?}");
                println!(" > time per cycle: {:.2?}", time_per_sample * 48000);
            }
            println!("vmin: {min:.2} vmax: {max:.2}");
            #[cfg(feature = "f32")] println!("using f32");
        },
        Err(err) => {
            println!("\n--- ERROR ENCOUTERED ---");
            println!(" > {err:?}");
        },
    }
}
