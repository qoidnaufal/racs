use mna::state2::Circuit2;
use mk2cp_lib::{
    preamp2::Preamp,
    post_eq_3::GraphEq,
};

use sampler::*;

pub struct Mk2cp {
    preamp: Circuit2<Preamp>,
    post_eq: Circuit2<GraphEq>,
    sampler: Sampler,
}

impl Mk2cp {
    fn new(sample_rate: f64, mode: OversamplingMode) -> Self {
        let sample_rate = sample_rate * mode.factor();

        Self {
            preamp: Circuit2::new(sample_rate),
            post_eq: Circuit2::new(sample_rate),
            sampler: Sampler::new(mode)
        }
    }

    fn process(&mut self, input: f64, min_max: &mut [f64]) -> f64 {
        const DEBUG_NODE: usize = GraphEq::debug_node();
        self.sampler.process(input, |v_in| {
            let preamp_out = self.preamp.process(v_in);
            let s1_out = self.preamp.state.x[27];
            let s2_out = self.preamp.state.x[35];
            let graph_eq_in = self.post_eq.state.x[DEBUG_NODE];

            if s1_out < min_max[0] { min_max[0] = s1_out }
            if s1_out > min_max[1] { min_max[1] = s1_out }
            if s2_out < min_max[2] { min_max[2] = s2_out }
            if s2_out > min_max[3] { min_max[3] = s2_out }
            if preamp_out < min_max[4] { min_max[4] = preamp_out }
            if preamp_out > min_max[5] { min_max[5] = preamp_out }
            if graph_eq_in < min_max[6] { min_max[6] = graph_eq_in }
            if graph_eq_in > min_max[7] { min_max[7] = graph_eq_in }

            self.post_eq.process(preamp_out)
        })
    }

    fn warm_up(&mut self) {
        self.sampler.process(0.0, |input| {
            let preamp_out = self.preamp.process(input);
            self.post_eq.process(preamp_out)
        });
    }

    #[cfg(feature = "stats")]
    pub fn reset_stats(&mut self) {
        self.preamp.state.stats.reset_stats();
        self.post_eq.state.stats.reset_stats();
    }

    #[cfg(feature = "stats")]
    pub fn print_stats(&self, num_samples: usize) {
        let factor = self.sampler.mode.factor();
        let num_samples = num_samples as f64 * factor;
        self.preamp.state.stats.print_stats("preamp", num_samples);
        self.post_eq.state.stats.print_stats("post-eq", num_samples);
    }
}

#[inline]
fn run_audio_file(p: &mut Mk2cp) {
    let root = std::path::Path::new(&env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap();
    let input_path = root.join("assets/input7.wav");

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
        1.0, -1.0,
        1.0, -1.0,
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
            min_max[..7].chunks_exact(2).enumerate().for_each(|(i, val)| {
                let i = i + 1;
                println!(" > s{i}_min: {:.2}, s{i}_max: {:.2}", val[0], val[1]);
            });
            println!(" > eq_in_min: {:.2}, eq_in_max: {:.2}", min_max[6], min_max[7]);
            println!(" > output_min: {out_min:.2} output_max: {out_max:.2}");
        },
        Err(err) => {
            println!("\n--- ERROR ENCOUTERED ---");
            println!(" > {err:?}");
        },
    }
}

fn generate_sine_wave(num_samples: usize, amplitude: f64) -> Box<[f64]> {
    (0..num_samples).map(|n| {
        let t = n as f64 / 48e3;
        (2.0 * core::f64::consts::PI * 440.0 * t).sin() * amplitude
    })
    .collect()
}

fn run_sine_wave(p: &mut Mk2cp) {
    println!("--- \x1B[1;32mWarming up\x1B[0m ---");
    for _ in 0..48000 { p.warm_up() }
    #[cfg(feature = "stats")] p.reset_stats();
    println!("--- \x1B[1;32mWorking on:\x1B[0m sine_wave ---");

    #[cfg(feature = "stats")] let now = std::time::Instant::now();

    let mut in_min = 1.0;
    let mut in_max = -1.0;

    let mut out_min = 1.0;
    let mut out_max = -1.0;

    let mut min_max = [
        1.0, -1.0,
        1.0, -1.0,
        1.0, -1.0,
        1.0, -1.0,
    ];

    let num_sample = 48000 * 4;
    let num_sample_f64 = num_sample as f64;
    let sine_wave = generate_sine_wave(num_sample, 1.0);
    for i in 0..num_sample {
        let input = sine_wave[i];
        let out = p.process(input, &mut min_max);
        if input > in_max { in_max = input }
        if input < in_min { in_min = input }
        if out > out_max { out_max = out }
        if out < out_min { out_min = out }
        let pct = i as f64 / num_sample_f64 * 100.0;
        print!("\rprogress: {} {pct:.2} %", "#".repeat(pct as usize));
    }

    #[cfg(feature = "stats")] let end = now.elapsed();

    println!("\n--- \x1B[1;32mFINISHED\x1B[0m ---");

    #[cfg(feature = "stats")]
    {
        p.print_stats(num_sample);

        let time_per_sample = end.div_f64(num_sample_f64);

        println!(" > samples: {num_sample}");
        println!(" > time taken: {end:?}");
        println!(" > time per sample: {time_per_sample:?}");
        println!(" > time per cycle: {:.2?}", time_per_sample * 48000);
    }
    println!("\n--- \x1B[1;32mPROCESSING RESULTS\x1B[0m ---");
    println!(" > input_min: {in_min:.2} input_max: {in_max:.2}");
    min_max[..7].chunks_exact(2).enumerate().for_each(|(i, val)| {
        let i = i + 1;
        println!(" > s{i}_min: {:.2}, s{i}_max: {:.2}", val[0], val[1]);
    });
    println!(" > eq_in_min: {:.2}, eq_in_max: {:.2}", min_max[6], min_max[7]);
    println!(" > output_min: {out_min:.2} output_max: {out_max:.2}");
}

fn main() {
    let sample_rate = 48e3;
    let mode = OversamplingMode::None;
    let mut p = Mk2cp::new(sample_rate, mode);
    // p.preamp.model.set_master(1.0);
    // p.post_eq.model.set_active(false);
    // p.post_eq.model.set_80_hz(1.0);
    // p.post_eq.model.set_240_hz(1.0);
    // p.post_eq.model.set_750_hz(1.0);
    // p.post_eq.model.set_2200_hz(1.0);
    // p.post_eq.model.set_6600_hz(1.0);

    let mut args = std::env::args();
    match args.nth(1) {
        Some(arg) => match arg.as_str() {
            "audio" => run_audio_file(&mut p),
            "sine" => run_sine_wave(&mut p),
            _ => eprintln!("specify `audio` or `sine`"),
        }
        _ => eprintln!("specify `audio` or `sine`")
    }
    // run_audio_file(&mut p);
}

 // > samples: 1933582
 // > time taken: 11.676909542s
 // > time per sample: 6.039µs
 // > time per cycle: 289.87ms
