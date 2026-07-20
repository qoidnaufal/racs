use std::path::Path;

use mna::state2::{Circuit2, MnaState2, MnaCircuit};
use mna::DeviceVoltages;
use slo100_lib::preamp::{Preamp, TubeVoltage};

use sampler::*;

pub struct Slo100 {
    preamp: Circuit2<Preamp>,
    voltage_recorder: DeviceVoltages<8, TubeVoltage>,
    sampler: Sampler,
}

impl Slo100 {
    fn new(sample_rate: f64, mode: OversamplingMode) -> Self {
        let sample_rate = sample_rate * mode.factor();

        Self {
            preamp: Circuit2::new(sample_rate),
            voltage_recorder: DeviceVoltages::new("PreampTubeVoltages"),
            sampler: Sampler::new(mode)
        }
    }

    fn process(&mut self, input: f64) -> f64 {
        self.sampler.process(input, |v_in| {
            let preamp_out = self.preamp.process(v_in);
            self.voltage_recorder.record(&self.preamp.state.voltages());
            preamp_out
        })
    }

    fn warm_up(&mut self) {
        self.sampler.process(0.0, |input| {
            self.preamp.process(input)
        });
    }

    #[cfg(feature = "stats")]
    pub fn reset_stats(&mut self) {
        self.preamp.state.reset_stats();
    }

    #[cfg(feature = "stats")]
    pub fn print_stats(&self, num_samples: usize) {
        let factor = self.sampler.mode.factor();
        let num_samples = num_samples as f64 * factor;
        self.preamp.state.print_stats("preamp", num_samples);
    }
}

#[inline]
fn isolate(p: &mut Slo100, input_path: impl AsRef<Path>) {
    println!("--- \x1B[1;32mWarming up\x1B[0m ---");
    for _ in 0..48000 { p.warm_up() }
    #[cfg(feature = "stats")] p.reset_stats();
    println!("--- \x1B[1;32mWorking on:\x1B[0m {:?} ---", input_path.as_ref());

    #[cfg(feature = "stats")] let now = std::time::Instant::now();

    let mut in_min = 1.0;
    let mut in_max = -1.0;

    let mut out_min = 1.0;
    let mut out_max = -1.0;

    match wav::test_wav_file(
        input_path, |v_in, pct| {
            let out = p.process(v_in); // * 1e5 / 378.0;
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
            println!("{:?}", p.voltage_recorder);
            println!(" > output_min: {out_min:.2} output_max: {out_max:.2}");
        },
        Err(err) => {
            println!("\n--- ERROR ENCOUTERED ---");
            println!(" > {err:?}");
        },
    }
}

#[inline]
fn process(p: &mut Slo100, input_path: impl AsRef<Path>, output_path: impl AsRef<Path>) {
    println!("--- \x1B[1;32mWarming up\x1B[0m ---");
    for _ in 0..48000 { p.warm_up() }
    #[cfg(feature = "stats")] p.reset_stats();
    println!("--- \x1B[1;32mWorking on:\x1B[0m {:?} ---", input_path.as_ref());

    #[cfg(feature = "stats")] let now = std::time::Instant::now();

    let mut in_min = 1.0;
    let mut in_max = -1.0;

    let mut out_min = 1.0;
    let mut out_max = -1.0;

    match wav::process_wav_file(
        input_path, &output_path, |v_in, pct| {
            let out = p.process(v_in); // * 1e5 / 378.0;
            if v_in > in_max { in_max = v_in }
            if v_in < in_min { in_min = v_in }
            if out > out_max { out_max = out }
            if out < out_min { out_min = out }
            print!("\rprogress: {} {pct:.2} %", "#".repeat(pct as usize));
            out / 160.0
        })
    {
        Ok(num_sample) => {
            #[cfg(feature = "stats")] let end = now.elapsed();

            println!("\n--- \x1B[1;32mFINISHED: \x1B[0m {:?} ---", output_path.as_ref());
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
            println!("{:?}", p.voltage_recorder);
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
    let mut p = Slo100::new(sample_rate, mode);

    let root = Path::new(&env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap();
    let input_path = root.join("assets/input7.wav");
    let output_path = root.join("assets/slo100.wav");

    let mut args = std::env::args();
    match args.nth(1) {
        Some(arg) => match arg.as_str() {
            "isolate" => {
                isolate(&mut p, input_path);
            }
            "process" => {
                process(&mut p, input_path, output_path);
            }
            "print" => {
                p.preamp.state.a.a_inv.matrix.copy_data(&p.preamp.state.constant_state);
                p.preamp.model.stamp_non_linear(&mut p.preamp.state);
                println!("{:?}", p.preamp.state.a)
            }
            _ => eprintln!("specify `audio` or `print`"),
        }
        _ => eprintln!("specify `audio` or `print`")
    }
}
