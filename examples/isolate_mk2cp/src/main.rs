use mna::state2::{Circuit2, MnaState2, MnaCircuit};
use mna::{DeviceVoltages, VoltageRecorder};
use mk2cp_lib::preamp2::{Preamp, PreampTubeVoltages};

use sampler::*;

pub struct Mk2cp<T: MnaCircuit> {
    preamp: Circuit2<Preamp>,
    post_eq: Circuit2<T>,
    preamp_out_max: f64,
    preamp_out_min: f64,
    // vn100_max: f64,
    // vn100_min: f64,
    // vn027_max: f64,
    // vn027_min: f64,
    // vn010_max: f64,
    // vn010_min: f64,
    sampler: Sampler,
}

impl<T: MnaCircuit> Mk2cp<T> {
    fn new(sample_rate: f64, mode: OversamplingMode) -> Self {
        let sample_rate = sample_rate * mode.factor();

        Self {
            preamp: Circuit2::new(sample_rate),
            post_eq: Circuit2::new(sample_rate),
            preamp_out_max: -300.0,
            preamp_out_min: 300.0,
            // vn100_max: -300.0,
            // vn100_min: 300.0,
            // vn027_max: -300.0,
            // vn027_min: 300.0,
            // vn010_max: -300.0,
            // vn010_min: 300.0,
            sampler: Sampler::new(mode)
        }
    }

    fn process<const N: usize, R: VoltageRecorder>(
        &mut self,
        input: f64,
        tubes: &mut PreampTubeVoltages<6>,
        recorder: &mut Option<mna::DeviceVoltages<N, R>>
    ) -> f64 {
        // const DEBUG_NODE: usize = GraphEq::debug_node();
        self.sampler.process(input, |v_in| {
            let preamp_out = self.preamp.process(v_in);
            tubes.record(&self.preamp.state.x);
            if let Some(recorder) = recorder.as_mut() {
                recorder.record(&self.post_eq.state.voltages());
            }

            if preamp_out < self.preamp_out_min { self.preamp_out_min = preamp_out }
            if preamp_out > self.preamp_out_max { self.preamp_out_max = preamp_out }

            // let vn100 = self.preamp.state.x[42];
            // let vn027 = self.preamp.state.x[7];
            // let vn010 = self.preamp.state.x[14];

            // if vn100 < self.vn100_min { self.vn100_min = vn100 }
            // if vn100 > self.vn100_max { self.vn100_max = vn100 }
            // if vn027 < self.vn027_min { self.vn027_min = vn027 }
            // if vn027 > self.vn027_max { self.vn027_max = vn027 }
            // if vn010 < self.vn010_min { self.vn010_min = vn010 }
            // if vn010 > self.vn010_max { self.vn010_max = vn010 }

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
        self.preamp.state.reset_stats();
        self.post_eq.state.reset_stats();
    }

    #[cfg(feature = "stats")]
    pub fn print_stats(&self, num_samples: usize) {
        let factor = self.sampler.mode.factor();
        let num_samples = num_samples as f64 * factor;
        self.preamp.state.print_stats("preamp", num_samples);
        self.post_eq.state.print_stats("post-eq", num_samples);
    }
}

#[inline]
fn run_audio_file<T, const N: usize, R>(p: &mut Mk2cp<T>, mut recorder: Option<DeviceVoltages<N, R>>)
where
    T: MnaCircuit,
    R: VoltageRecorder,
{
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

    let mut tube_voltages = PreampTubeVoltages::<6>::new();

    match wav::test_wav_file(
        input_path, |v_in, pct| {
            let out = p.process(v_in, &mut tube_voltages, &mut recorder);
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
            println!("{tube_voltages:?}");
            println!(" > preamp out min: {:.2}, preamp out max {:.2}", p.preamp_out_min, p.preamp_out_max);
            if let Some(recorder) = recorder.as_ref() {
                println!("{recorder:?}");
            }
            println!(" > output_min: {out_min:.2} output_max: {out_max:.2}");
            // println!(" > vn100_min: {:.2} vn100_max: {:.2}", p.vn100_min, p.vn100_max);
            // println!(" > vn010_min: {:.2} vn010_max: {:.2}", p.vn010_min, p.vn010_max);
            // println!(" > vn027_min: {:.2} vn027_max: {:.2}", p.vn027_min, p.vn027_max);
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

fn run_sine_wave<T, const N: usize, R>(p: &mut Mk2cp<T>, mut recorder: Option<DeviceVoltages<N, R>>)
where
    T: MnaCircuit,
    R: VoltageRecorder,
{
    println!("--- \x1B[1;32mWarming up\x1B[0m ---");
    for _ in 0..48000 { p.warm_up() }
    #[cfg(feature = "stats")] p.reset_stats();
    println!("--- \x1B[1;32mWorking on:\x1B[0m sine_wave ---");

    #[cfg(feature = "stats")] let now = std::time::Instant::now();

    let mut in_min = 1.0;
    let mut in_max = -1.0;

    let mut out_min = 1.0;
    let mut out_max = -1.0;

    let mut tube_voltages = PreampTubeVoltages::<6>::new();

    let num_sample = 48000 * 4;
    let num_sample_f64 = num_sample as f64;
    let sine_wave = generate_sine_wave(num_sample, 1.0);
    for i in 0..num_sample {
        let input = sine_wave[i];
        let out = p.process(input, &mut tube_voltages, &mut recorder);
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
    println!(" > input_min: {in_min:.2}, input_max: {in_max:.2}");
    println!("{tube_voltages:?}");
    println!(" > preamp out min: {:.2}, preamp out max {:.2}", p.preamp_out_min, p.preamp_out_max);
    if let Some(recorder) = recorder.as_ref() {
        println!("{recorder:?}");
    }
    println!(" > output_min: {out_min:.2}, output_max: {out_max:.2}");
}

#[inline]
fn process_audio_file<T, const N: usize, R>(
    p: &mut Mk2cp<T>,
    mut recorder: Option<DeviceVoltages<N, R>>,
    output_name: &str,
)
where
    T: MnaCircuit,
    R: VoltageRecorder,
{
    let root = std::path::Path::new(&env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap();
    let input_path = root.join("assets/input7.wav");
    let output_path = root.join("assets").join(output_name);

    println!("--- \x1B[1;32mWarming up\x1B[0m ---");
    for _ in 0..48000 { p.warm_up() }
    #[cfg(feature = "stats")] p.reset_stats();
    println!("--- \x1B[1;32mWorking on:\x1B[0m {input_path:?} ---");

    #[cfg(feature = "stats")] let now = std::time::Instant::now();

    let mut in_min = 1.0;
    let mut in_max = -1.0;

    let mut out_min = 1.0;
    let mut out_max = -1.0;

    let mut tube_voltages = PreampTubeVoltages::<6>::new();

    match wav::process_wav_file(
        input_path, &output_path, |v_in, pct| {
            let out = p.process(v_in, &mut tube_voltages, &mut recorder);
            if v_in > in_max { in_max = v_in }
            if v_in < in_min { in_min = v_in }
            if out > out_max { out_max = out }
            if out < out_min { out_min = out }
            print!("\rprogress: {} {pct:.2} %", "#".repeat(pct as usize));
            out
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
            println!("{tube_voltages:?}");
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

    let args = std::env::args().collect::<Vec<_>>();
    match args.get(1) {
        Some(arg) => match arg.as_str() {
            "audio1" => {
                let mut p = Mk2cp::<mk2cp_lib::post_eq::GraphEq>::new(sample_rate, mode);
                let recorder = DeviceVoltages::<5, mk2cp_lib::post_eq::BjtVoltage>::new("GraphEq");
                // p.post_eq.model.set_active(false);
                // p.post_eq.model.set_80_hz(1.0);
                // p.post_eq.model.set_240_hz(1.0);
                // p.post_eq.model.set_750_hz(1.0);
                // p.post_eq.model.set_2200_hz(1.0);
                // p.post_eq.model.set_6600_hz(1.0);
                run_audio_file(&mut p, Some(recorder));
            }
            "audio2" => {
                let mut p = Mk2cp::<mk2cp_lib::post_eq_2::GraphEq>::new(sample_rate, mode);
                let recorder = DeviceVoltages::<5, mk2cp_lib::post_eq_2::BjtVoltage>::new("GraphEq");
                run_audio_file(&mut p, Some(recorder));
            }
            "audio3" => {
                let mut p = Mk2cp::<mk2cp_lib::post_eq_3::GraphEq>::new(sample_rate, mode);
                if let Some(a) = args.get(2) && let Some(b) = args.get(3) {
                    match a.as_str() {
                        "-p" => {
                            if let Some(val) = b.parse::<f64>().ok() {
                                println!("setting pressence to: {val}");
                                p.post_eq.model.set_presence(val);
                            }
                        }
                        _ => {}
                    }
                }
                // p.post_eq.model.set_presence(1.0);
                // p.post_eq.model.set_active(false);
                // p.preamp.model.lead_channel(false);
                // p.preamp.model.treble_shift(false);
                // p.preamp.model.bass_shift(true);
                run_audio_file(&mut p, None::<mna::DeviceVoltages<5, mk2cp_lib::post_eq::BjtVoltage>>);
                let v = p.post_eq.state.x[mk2cp_lib::post_eq_3::GraphEq::debug_node()];
                println!("v: {v}");
            }
            "sine" => {
                let mut p = Mk2cp::<mk2cp_lib::post_eq_2::GraphEq>::new(sample_rate, mode);
                p.preamp.model.set_volume1(1.0);
                p.preamp.model.set_bass(1.0);
                p.preamp.model.set_middle(1.0);
                p.preamp.model.set_treble(1.0);
                p.preamp.model.set_lead_drive(1.0);
                p.preamp.model.set_master(1.0);
                p.preamp.model.set_lead_master(1.0);
                let recorder = DeviceVoltages::<5, mk2cp_lib::post_eq_2::BjtVoltage>::new("GraphEq");
                run_sine_wave(&mut p, Some(recorder));
            }
            "process" => {
                let mut p = Mk2cp::<mk2cp_lib::post_eq_3::GraphEq>::new(sample_rate, mode);
                p.post_eq.model.set_presence(0.2);
                // p.preamp.model.lead_channel(false);
                // p.preamp.model.treble_shift(false);
                // p.preamp.model.bass_shift(true);
                process_audio_file(
                    &mut p,
                    None::<mna::DeviceVoltages<5, mk2cp_lib::post_eq::BjtVoltage>>,
                    "presence_min.wav"
                );
            }
            _ => eprintln!("specify `audio` or `sine`"),
        }
        _ => eprintln!("specify `audio<1 or 2 or 3>` or `sine`")
    }
}
