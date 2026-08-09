use std::path::Path;
use std::io::Write;

use mna::state2::{Circuit2, MnaState2, MnaCircuit};
use mna::DeviceVoltages;
use slo100_lib::PreampTrait;
use slo100_lib::preamp::TubeVoltage;

use sampler::*;

enum Process {
    Audio1,
    Audio2,
    Process,
    Print,
}

impl From<&str> for Process {
    fn from(value: &str) -> Self {
        match value {
            "audio1" => Self::Audio1,
            "audio2" => Self::Audio2,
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
    gain1: Option<f64>,
    gain2: Option<f64>,
    bass: Option<f64>,
    mid: Option<f64>,
    treble: Option<f64>,
    master1: Option<f64>,
    master2: Option<f64>,
    od: bool,
    crunch: bool,
    bright: bool,
    process: Process,
}

impl Commands {
    fn new() -> Self {
        let mut this = Self {
            presence: None,
            input_path: None,
            output_path: None,
            gain1: None,
            gain2: None,
            bass: None,
            mid: None,
            treble: None,
            master1: None,
            master2: None,
            od: true,
            crunch: true,
            bright: true,
            process: Process::Print,
        };

        let args = std::env::args().collect::<Vec<_>>();
        if let Some(arg2) = args.get(1..) {
            let mut i = 0;
            while i < arg2.len() {
                match arg2[i].as_str() {
                    "--pres" => {
                        if let Some(val) = arg2.get(i + 1).and_then(|n| n.parse::<f64>().ok()) {
                            println!("set presence to: {val}");
                            this.presence = Some(val);
                            i += 1;
                        }
                    }
                    "--gain1" => {
                        if let Some(val) = arg2.get(i + 1).and_then(|n| n.parse::<f64>().ok()) {
                            println!("set gain1 to: {val}");
                            this.gain1 = Some(val);
                            i += 1;
                        }
                    }
                    "--gain2" => {
                        if let Some(val) = arg2.get(i + 1).and_then(|n| n.parse::<f64>().ok()) {
                            println!("set gain2 to: {val}");
                            this.gain2 = Some(val);
                            i += 1;
                        }
                    }
                    "--bass" => {
                        if let Some(val) = arg2.get(i + 1).and_then(|n| n.parse::<f64>().ok()) {
                            println!("set bass to: {val}");
                            this.bass = Some(val);
                            i += 1;
                        }
                    }
                    "--mid" => {
                        if let Some(val) = arg2.get(i + 1).and_then(|n| n.parse::<f64>().ok()) {
                            println!("set mid to: {val}");
                            this.mid = Some(val);
                            i += 1;
                        }
                    }
                    "--treble" => {
                        if let Some(val) = arg2.get(i + 1).and_then(|n| n.parse::<f64>().ok()) {
                            println!("set treble to: {val}");
                            this.treble = Some(val);
                            i += 1;
                        }
                    }
                    "--master1" => {
                        if let Some(val) = arg2.get(i + 1).and_then(|n| n.parse::<f64>().ok()) {
                            println!("set master1 to: {val}");
                            this.master1 = Some(val);
                            i += 1;
                        }
                    }
                    "--master2" => {
                        if let Some(val) = arg2.get(i + 1).and_then(|n| n.parse::<f64>().ok()) {
                            println!("set master2 to: {val}");
                            this.master2 = Some(val);
                            i += 1;
                        }
                    }
                    "-i" => {
                        if let Some(path) = arg2.get(i + 1).map(|n| n.as_str()) {
                            let input = format!("assets/{path}.wav");
                            this.input_path = Some(input);
                            i += 1;
                        }
                    }
                    "-o" => {
                        if let Some(path) = arg2.get(i + 1).map(|n| n.as_str()) {
                            let output = format!("assets/{path}.wav");
                            this.output_path = Some(output);
                            i += 1;
                        }
                    }
                    "--clean" => {
                        this.od = false;
                        println!("on clean mode");
                    }
                    "--crunch" => {
                        this.od = false;
                        this.crunch = true;
                        println!("on crunch mode");
                    }
                    "--bright" => {
                        this.bright = true;
                        println!("bright is on");
                    }
                    other => this.process = other.into(),
                }
                i += 1;
            }
        }

        this
    }
}

pub struct Slo100<T: PreampTrait, const N: usize> {
    preamp: Circuit2<T>,
    voltage_recorder: DeviceVoltages<N, TubeVoltage>,
    sampler: Sampler,
}

impl<T: PreampTrait, const N: usize> Slo100<T, N> {
    fn new(sample_rate: f64, mode: OversamplingMode, commands: &Commands) -> Self {
        let sample_rate = sample_rate * mode.factor();

        let mut this = Self {
            preamp: Circuit2::new(sample_rate),
            voltage_recorder: DeviceVoltages::new("PreampTubeVoltages"),
            sampler: Sampler::new(mode)
        };

        if let Some(val) = commands.gain1 { this.preamp.model.set_gain1(val) }
        if let Some(val) = commands.gain2 { this.preamp.model.set_gain2(val) }
        if let Some(val) = commands.bass { this.preamp.model.set_bass(val) }
        if let Some(val) = commands.mid { this.preamp.model.set_mid(val) }
        if let Some(val) = commands.treble { this.preamp.model.set_treble(val) }
        if let Some(val) = commands.master1 { this.preamp.model.set_master1(val) }
        if let Some(val) = commands.master2 { this.preamp.model.set_master2(val) }
        if let Some(val) = commands.presence { this.preamp.model.set_presence(val) }
        this.preamp.model.toggle_od(commands.od);
        this.preamp.model.toggle_crunch(commands.crunch);
        this.preamp.model.toggle_bright(commands.bright);

        this
    }

    fn process(&mut self, input: f64) -> f64 {
        self.sampler.process(input, |v_in| {
            let preamp_out = self.preamp.process(v_in);
            self.voltage_recorder.record(&self.preamp.state.voltages());
            preamp_out
        })
    }

    fn warm_up(&mut self) {
        println!("--- \x1B[1;32mWarming up\x1B[0m ---");
        for i in 0..48000 {
            self.sampler.process(0.0, |input| {
                self.preamp.process(input)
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
    }

    #[cfg(feature = "stats")]
    pub fn print_stats(&self, num_samples: usize) {
        let factor = self.sampler.mode.factor();
        let num_samples = num_samples as f64 * factor;
        self.preamp.state.print_stats("preamp", num_samples);
    }
}

#[cold]
#[inline(never)]
fn print_result<T: PreampTrait, const N: usize>(
    #[cfg(feature = "stats")] now: std::time::Instant,
    p: &Slo100<T, N>,
    num_sample: usize,
    min_max: [f64; 4]
) {
    clear_row();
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
    println!(" > input_min: {:.2} input_max: {:.2}", min_max[0], min_max[1]);
    println!(" > output_min: {:.2} output_max: {:.2}", min_max[2], min_max[3]);
    println!("{:?}", p.voltage_recorder);
}

#[inline]
fn isolate<T: PreampTrait, const N: usize>(p: &mut Slo100<T, N>, input_path: impl AsRef<Path>) {
    p.warm_up();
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
            print_progress(pct);
        })
    {
        Ok(num_sample) => print_result(
            #[cfg(feature = "stats")] now,
            p,
            num_sample,
            [in_min, in_max, out_min, out_max]
        ),
        Err(err) => {
            println!("\n--- ERROR ENCOUTERED ---");
            println!(" > {err:?}");
        },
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

#[inline]
fn process<T: PreampTrait, const N: usize>(
    p: &mut Slo100<T, N>,
    input_path: impl AsRef<Path>,
    output_path: impl AsRef<Path>,
) {
    p.warm_up();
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
            print_progress(pct);
            out / 160.0
        })
    {
        Ok(num_sample) => print_result(
            #[cfg(feature = "stats")] now,
            p,
            num_sample,
            [in_min, in_max, out_min, out_max]
        ),
        Err(err) => {
            println!("\n--- ERROR ENCOUTERED ---");
            println!(" > {err:?}");
        },
    }
}

fn main() {
    let sample_rate = 48e3;
    let mode = OversamplingMode::None;

    let root = Path::new(&env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap();

    let commands = Commands::new();
    let input_path = root.join(commands.input_path.as_ref().unwrap_or(&String::from("assets/input7.wav")));

    match commands.process {
        Process::Audio1 => {
            let mut p = Slo100::<slo100_lib::preamp::Preamp, 8>::new(sample_rate, mode, &commands);
            isolate(&mut p, input_path);
        }
        Process::Audio2 => {
            let mut p = Slo100::<slo100_lib::preamp2::Preamp, 6>::new(sample_rate, mode, &commands);
            isolate(&mut p, input_path);
        }
        Process::Process => {
            let mut p = Slo100::<slo100_lib::preamp::Preamp, 8>::new(sample_rate, mode, &commands);
            let output_path = root.join(commands.output_path.as_ref().expect("please provide the output path"));
            process(&mut p, input_path, output_path);
        }
        Process::Print => {
            let mut p = Slo100::<slo100_lib::preamp::Preamp, 8>::new(sample_rate, mode, &commands);
            p.preamp.state.a.a_inv.matrix.copy_data(&p.preamp.state.constant_state);
            p.preamp.model.stamp_non_linear(&mut p.preamp.state);
            println!("{:?}", p.preamp.state.a)
        }
    }
}
