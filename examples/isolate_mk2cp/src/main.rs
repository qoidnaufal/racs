use std::path::Path;
use std::io::Write;

use mna::state2::{Circuit2, MnaState2, MnaCircuit};
use mna::{DeviceVoltages, VoltageRecorder};
use mk2cp_lib::preamp2::{Preamp, TubeVoltage};

use sampler::*;

enum Process {
    Audio1,
    Audio2,
    Audio3,
    SineWave,
    Process,
    Print,
}

impl From<&str> for Process {
    fn from(value: &str) -> Self {
        match value {
            "audio1" => Self::Audio1,
            "audio2" => Self::Audio2,
            "audio3" => Self::Audio3,
            "sine" => Self::SineWave,
            "process" => Self::Process,
            "print" => Self::Print,
            other => {
                eprintln!("\x1B[31m[WARN]\x1B[0m {other:?} is invalid command");
                Self::Print
            }
        }
    }
}

struct Commands {
    presence: Option<f64>,
    input_path: Option<String>,
    output_path: Option<String>,
    vol1: Option<f64>,
    lead_drive: Option<f64>,
    master: Option<f64>,
    lead_master: Option<f64>,
    tube: Option<f64>,
    treble_shift: bool,
    bass_shift: bool,
    lead: bool,
    deep: bool,
    graph_eq: bool,
    no_denormals: bool,
    process: Process,
}

impl Commands {
    fn new() -> Self {
        let mut this = Self {
            presence: None,
            input_path: None,
            output_path: None,
            vol1: None,
            lead_drive: None,
            master: None,
            lead_master: None,
            tube: None,
            treble_shift: true,
            bass_shift: false,
            lead: true,
            deep: true,
            graph_eq: true,
            no_denormals: false,
            process: Process::Audio3,
        };

        let args = std::env::args().collect::<Vec<_>>();

        if let Some(arg2) = args.get(1..) {
            let parse = |msg: &str, i: &mut usize, field: &mut Option<f64>| {
                if let Some(val) = arg2.get(*i + 1).and_then(|n| n.parse::<f64>().ok()) {
                    println!("set {msg} to: {val}");
                    *field = Some(val);
                    *i += 1;
                }
            };

            let set_path = |i: &mut usize, field: &mut Option<String>| {
                if let Some(s) = arg2.get(*i + 1).map(String::as_str) {
                    let path = format!("assets/{s}.wav");
                    *field = Some(path);
                    *i += 1;
                }
            };

            let mut i = 0;

            while i < arg2.len() {
                match arg2[i].as_str() {
                    "--vol1" => parse("Vol1", &mut i, &mut this.vol1),
                    "--tube" => parse("Tube", &mut i, &mut this.tube),
                    "-p" => parse("Presence", &mut i, &mut this.presence),
                    "-ld" => parse("Lead Drive", &mut i, &mut this.lead_drive),
                    "-m" => parse("Master", &mut i, &mut this.master),
                    "-lm" => parse("Lead Master", &mut i, &mut this.lead_master),
                    "-i" => set_path(&mut i, &mut this.input_path),
                    "-o" => set_path(&mut i, &mut this.output_path),
                    "--clean" => {
                        this.lead = false;
                        println!("clean channel");
                    }
                    "--toff" => {
                        this.treble_shift = false;
                        println!("treble shift set to off")
                    }
                    "--bshift" => {
                        this.bass_shift = true;
                        println!("bass shift set to on")
                    }
                    "--doff" => {
                        this.deep = false;
                        println!("deep set to inactive");
                    }
                    "--eqoff" => {
                        this.graph_eq = false;
                        println!("graph eq set to inactive");
                    }
                    "--no-denormals" => {
                        this.no_denormals = true;
                        println!("no-denormal guard is active");
                    }
                    other => this.process = other.into(),
                }
                i += 1;
            }
        }

        this
    }
}

pub struct Mk2cp<T: MnaCircuit> {
    preamp: Circuit2<Preamp>,
    post_eq: Circuit2<T>,
    recorder: DeviceVoltages<6, TubeVoltage>,
    preamp_out_max: f64,
    preamp_out_min: f64,
    sampler: Sampler,
}

impl<T: MnaCircuit> Mk2cp<T> {
    fn new(sample_rate: f64, mode: OversamplingMode, commands: &Commands) -> Self {
        let sample_rate = sample_rate * mode.factor();

        let mut this = Self {
            preamp: Circuit2::new(sample_rate),
            post_eq: Circuit2::new(sample_rate),
            recorder: DeviceVoltages::new("PreampTubeVoltages"),
            preamp_out_max: -300.0,
            preamp_out_min: 300.0,
            sampler: Sampler::new(mode)
        };

        if let Some(val) = commands.vol1 { this.preamp.model.set_volume1(val) }
        if let Some(val) = commands.lead_drive { this.preamp.model.set_lead_drive(val) }
        if let Some(val) = commands.master { this.preamp.model.set_master(val) }
        if let Some(val) = commands.lead_master { this.preamp.model.set_lead_master(val) }
        if let Some(val) = commands.tube { this.preamp.model.set_all_tube(val.into()) }
        this.preamp.model.toggle_lead(commands.lead);
        this.preamp.model.toggle_deep(commands.deep);
        this.preamp.model.toggle_treble_shift(commands.treble_shift);
        this.preamp.model.toggle_bass_shift(commands.bass_shift);

        this
    }

    fn process<const N: usize, R: VoltageRecorder>(
        &mut self,
        input: f64,
        recorder: &mut Option<mna::DeviceVoltages<N, R>>
    ) -> f64 {
        self.sampler.process(input, |v_in| {
            let preamp_out = self.preamp.process(v_in);
            self.recorder.record(self.preamp.state.voltages());
            if let Some(recorder) = recorder.as_mut() {
                recorder.record(&self.post_eq.state.voltages());
            }

            if preamp_out < self.preamp_out_min { self.preamp_out_min = preamp_out }
            if preamp_out > self.preamp_out_max { self.preamp_out_max = preamp_out }

            self.post_eq.process(preamp_out)
        })
    }

    fn warm_up(&mut self) {
        println!("--- \x1B[1;32mWarming up\x1B[0m ---");
        for i in 0..48000 {
            self.sampler.process(0.0, |input| {
                let preamp_out = self.preamp.process(input);
                self.post_eq.process(preamp_out)
            });
            let pct = i as f64 / 48e3 * 100.0;
            print_progress(pct);
        }
        #[cfg(feature = "stats")] self.reset_stats();
        clear_row();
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

#[cold]
#[inline(never)]
fn print_result<T, R, const N: usize>(
    #[cfg(feature = "stats")] now: std::time::Instant,
    p: &mut Mk2cp<T>,
    num_sample: usize,
    recorder: Option<DeviceVoltages<N, R>>,
    min_max: [f64; 4]
)
where
    T: MnaCircuit,
    R: VoltageRecorder,
{
    clear_row();
    #[cfg(feature = "stats")] let end = now.elapsed();

    println!("--- \x1B[1;32mFINISHED\x1B[0m ---");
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
    println!(" > input_min: {:.2} input_max: {:.2}", min_max[0], min_max[1]);
    println!(" > preamp out min: {:.2}, preamp out max {:.2}", p.preamp_out_min, p.preamp_out_max);
    println!(" > output_min: {:.2} output_max: {:.2}", min_max[2], min_max[3]);
    println!("{:?}", p.recorder);
    if let Some(recorder) = recorder.as_ref() {
        println!("{recorder:?}");
    }
}

fn print_progress(pct: f64) {
    const DONE: &str = "████████████████████████████████████████████████████████████████████████████████████████████████████░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░";
    let i = pct as usize;
    print!("\rprogress: \x1B[1;32m{}\x1B[0m{} {pct:.2}%", &DONE[..i * 3], &DONE[300..(200-i) * 3 - 3]);
    std::io::stdout().flush().unwrap();
}

fn clear_row() {
    print!("\r\x1B[2K");
    std::io::stdout().flush().unwrap();
}

// fn clear_screen() {
//     print!("\x1B[2J\x1B[1;1H");
//     std::io::stdout().flush().unwrap();
// }

#[inline]
fn run_audio_file<T, const N: usize, R>(
    p: &mut Mk2cp<T>,
    mut recorder: Option<DeviceVoltages<N, R>>,
    input_path: impl AsRef<Path>,
)
where
    T: MnaCircuit,
    R: VoltageRecorder,
{
    p.warm_up();
    println!("--- \x1B[1;32mWorking on:\x1B[0m {:?} ---", input_path.as_ref());

    #[cfg(feature = "stats")] let now = std::time::Instant::now();

    let mut in_min = 1.0;
    let mut in_max = -1.0;

    let mut out_min = 1.0;
    let mut out_max = -1.0;

    match wav::test_wav_file(
        input_path, |v_in, pct| {
            let out = p.process(v_in, &mut recorder);
            if v_in > in_max { in_max = v_in }
            if v_in < in_min { in_min = v_in }
            if out > out_max { out_max = out }
            if out < out_min { out_min = out }

            print_progress(pct);
        })
    {
        Ok(num_sample) => print_result(
            #[cfg(feature = "stats")] now,
            p,
            num_sample,
            recorder,
            [in_min, in_max, out_min, out_max]
        ),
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

fn run_sine_wave<T, const N: usize, R>(
    p: &mut Mk2cp<T>,
    mut recorder: Option<DeviceVoltages<N, R>>,
)
where
    T: MnaCircuit,
    R: VoltageRecorder,
{
    p.warm_up();
    println!("--- \x1B[1;32mWorking on:\x1B[0m sine_wave ---");

    #[cfg(feature = "stats")] let now = std::time::Instant::now();

    let mut in_min = 1.0;
    let mut in_max = -1.0;

    let mut out_min = 1.0;
    let mut out_max = -1.0;

    let num_sample = 48000 * 4;
    let sine_wave = generate_sine_wave(num_sample, 0.5);
    for i in 0..num_sample {
        let input = sine_wave[i];
        let out = p.process(input, &mut recorder);
        if input > in_max { in_max = input }
        if input < in_min { in_min = input }
        if out > out_max { out_max = out }
        if out < out_min { out_min = out }
        let pct = i as f64 / num_sample as f64 * 100.0;
        print_progress(pct);
    }

    print_result(
        #[cfg(feature = "stats")] now,
        p,
        num_sample,
        recorder,
        [in_min, in_max, out_min, out_max]
    );
}

#[inline]
fn process_audio_file<T, const N: usize, R>(
    p: &mut Mk2cp<T>,
    mut recorder: Option<DeviceVoltages<N, R>>,
    input_path: impl AsRef<Path>,
    output_path: impl AsRef<Path>,
)
where
    T: MnaCircuit,
    R: VoltageRecorder,
{
    p.warm_up();
    println!("--- \x1B[1;32mWorking on:\x1B[0m {:?} ---", input_path.as_ref());

    #[cfg(feature = "stats")] let now = std::time::Instant::now();

    let mut in_min = 1.0;
    let mut in_max = -1.0;

    let mut out_min = 1.0;
    let mut out_max = -1.0;

    match wav::process_wav_file(
        input_path, &output_path, |v_in, pct| {
            let out = p.process(v_in, &mut recorder);
            if v_in > in_max { in_max = v_in }
            if v_in < in_min { in_min = v_in }
            if out > out_max { out_max = out }
            if out < out_min { out_min = out }
            print_progress(pct);
            out
        })
    {
        Ok(num_sample) => print_result(
            #[cfg(feature = "stats")] now,
            p,
            num_sample,
            recorder,
            [in_min, in_max, out_min, out_max]
        ),
        Err(err) => {
            println!("\n--- ERROR ENCOUTERED ---");
            println!(" > {err:?}");
        },
    }
}

fn process<P: AsRef<Path>>(
    commands: &Commands,
    sample_rate: f64,
    mode: OversamplingMode,
    input_path: impl AsRef<Path>,
    output_path: Option<P>,
) {
    match commands.process {
        Process::Audio1 => {
            println!("running audio1");
            let mut p = Mk2cp::<mk2cp_lib::post_eq::GraphEq>::new(sample_rate, mode, &commands);
            let recorder = DeviceVoltages::<5, mk2cp_lib::post_eq::BjtVoltage>::new("BjtVoltages");
            p.post_eq.model.set_active(commands.graph_eq);
            run_audio_file(&mut p, Some(recorder), input_path);
        }
        Process::Audio2 => {
            println!("running audio2");
            let mut p = Mk2cp::<mk2cp_lib::post_eq_2::GraphEq>::new(sample_rate, mode, &commands);
            let recorder = DeviceVoltages::<4, mk2cp_lib::post_eq_2::BjtVoltage>::new("BjtVoltages");
            p.post_eq.model.set_active(commands.graph_eq);
            run_audio_file(&mut p, Some(recorder), input_path);
        }
        Process::Audio3 => {
            println!("running audio3");
            let mut p = Mk2cp::<mk2cp_lib::post_eq_3::GraphEq>::new(sample_rate, mode, &commands);
            if let Some(val) = commands.presence { p.post_eq.model.set_presence(val) }
            p.post_eq.model.set_active(commands.graph_eq);
            run_audio_file(
                &mut p,
                None::<mna::DeviceVoltages<0, mk2cp_lib::post_eq::BjtVoltage>>,
                input_path,
            );
        }
        Process::SineWave => {
            println!("running sine wave");
            // let mut p = Mk2cp::<mk2cp_lib::post_eq_2::GraphEq>::new(sample_rate, mode, &commands);
            let mut p = Mk2cp::<mk2cp_lib::post_eq_3::GraphEq>::new(sample_rate, mode, &commands);
            // let recorder = DeviceVoltages::<4, mk2cp_lib::post_eq_2::BjtVoltage>::new("BjtVoltages");
            p.post_eq.model.set_active(commands.graph_eq);
            run_sine_wave(&mut p, None::<mna::DeviceVoltages<0, mk2cp_lib::post_eq_2::BjtVoltage>>);
        }
        Process::Process => {
            let output_path = output_path.expect("Please provide the output path");
            println!("running process");
            let mut p = Mk2cp::<mk2cp_lib::post_eq_3::GraphEq>::new(sample_rate, mode, &commands);
            let _status = std::process::Command::new("rm").arg::<&Path>(output_path.as_ref()).status();
            p.post_eq.model.set_active(commands.graph_eq);
            process_audio_file(
                &mut p,
                None::<mna::DeviceVoltages<5, mk2cp_lib::post_eq::BjtVoltage>>,
                input_path,
                output_path,
            );
        }
        Process::Print => {
            let mut p = Mk2cp::<mk2cp_lib::post_eq_3::GraphEq>::new(sample_rate, mode, &commands);
            p.preamp.state.a.a_inv.matrix.copy_data(&p.preamp.state.constant_state);
            p.preamp.model.stamp_potentiometers(&mut p.preamp.state);
            p.preamp.model.update_switches(&mut p.preamp.state);
            p.preamp.state.a.initialize();

            // println!("{:?}", p.preamp.state.a.a_inv.matrix);
            let sparse = p.preamp.state.a.a_inv.matrix.to_sparse();
            println!("{sparse:?}");
        }
    }
}

fn main() {
    let sample_rate = 48e3;
    let mode = OversamplingMode::None;
    let commands = Commands::new();

    let root = std::path::Path::new(&env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap();

    let input = commands
        .input_path
        .as_ref()
        .map(String::as_str)
        .unwrap_or("assets/input7.wav");

    let output = commands
        .output_path
        .as_ref()
        .map(String::as_str);

    let input_path = root.join(input);
    let output_path = output.map(|o| root.join(o));

    if commands.no_denormals {
        math::utils::no_denormals(|| process(&commands, sample_rate, mode, input_path, output_path));
    } else {
        process(&commands, sample_rate, mode, input_path, output_path)
    }
}
