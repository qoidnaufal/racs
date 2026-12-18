use std::path::{Path, PathBuf};
use std::io::Write;

use mna::state2::{Circuit2, MnaState2, MnaCircuit};
use mna::DeviceVoltages;
use mesa_lib::mk2cp::{Preamp, TubeVoltage};
// use mesa_lib::post_eq_2::{GraphEq, JunctionVoltage};
use mesa_lib::post_eq_3::GraphEq;

use sampler::*;

enum Process {
    Audio,
    SineWave,
    Process,
    Print,
}

impl From<&str> for Process {
    fn from(value: &str) -> Self {
        match value {
            "audio" => Self::Audio,
            "sine" => Self::SineWave,
            "process" => Self::Process,
            "print" => Self::Print,
            other => panic!("\x1B[31m[WARN]\x1B[0m {other:?} is invalid command")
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
    scoop: bool,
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
            scoop: false,
            no_denormals: false,
            process: Process::Audio,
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
                    "--scoop" => {
                        this.scoop = true;
                        println!("graph eq set to scooped mid");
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

pub struct Mk2cp {
    preamp: Circuit2<Preamp>,
    post_eq: Circuit2<GraphEq>,
    tube_voltages: DeviceVoltages<6, TubeVoltage>,
    // bjt_voltages: DeviceVoltages<4, JunctionVoltage>,
    preamp_out_max: f64,
    preamp_out_min: f64,
    sampler: Sampler,
}

impl Mk2cp {
    fn new(sample_rate: f64, mode: OversamplingMode, commands: &Commands) -> Self {
        let sample_rate = sample_rate * mode.factor();

        let mut this = Self {
            preamp: Circuit2::new(sample_rate),
            post_eq: Circuit2::new(sample_rate),
            tube_voltages: DeviceVoltages::new("PreampTubeVoltages"),
            // bjt_voltages: DeviceVoltages::new("BjtVoltages"),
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
        this.post_eq.model.set_active(commands.graph_eq);

        if commands.scoop {
            this.post_eq.model.set_80_hz(0.75);
            this.post_eq.model.set_240_hz(0.55);
            this.post_eq.model.set_750_hz(0.1);
            this.post_eq.model.set_2200_hz(0.55);
            this.post_eq.model.set_6600_hz(0.75);
        }

        this
    }

    fn process(&mut self, input: f64) -> f64 {
        self.sampler.process(input, |v_in| {
            let preamp_out = self.preamp.process(v_in);
            self.tube_voltages.record(self.preamp.state.voltages());

            if preamp_out < self.preamp_out_min { self.preamp_out_min = preamp_out }
            if preamp_out > self.preamp_out_max { self.preamp_out_max = preamp_out }

            let out = self.post_eq.process(preamp_out);
            // self.bjt_voltages.record(&self.post_eq.state.voltages());
            out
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
fn print_result(
    #[cfg(feature = "stats")] now: std::time::Instant,
    p: &mut Mk2cp,
    sample_rate: u32,
    num_sample: usize,
    out_min: f64,
    out_max: f64,
) {
    clear_row();
    #[cfg(feature = "stats")] let end = now.elapsed();

    println!("--- \x1B[1;32mFINISHED\x1B[0m ---");
    let _ = num_sample;
    let _ = sample_rate;

    #[cfg(feature = "stats")]
    {
        p.print_stats(num_sample);

        let time_per_sample = end.div_f64(num_sample as f64);

        println!("\x1B[1;34m--- Performace meters ---\x1B[0m");
        println!(" > samples                : {num_sample}");
        println!(" > time taken             : {end:?}");
        println!(" > time per sample        : {time_per_sample:?}");
        println!(" > time per frame ({sample_rate}) : {:.2?}", time_per_sample * sample_rate);
    }
    println!("\n--- \x1B[1;32mPROCESSING RESULTS\x1B[0m ---");
    println!(" > preamp out min: {:.2e}, preamp out max {:.2e}", p.preamp_out_min, p.preamp_out_max);
    println!(" > output_min: {out_min:.2} output_max: {out_max:.2}");
    println!("{:?}", p.tube_voltages);
    // println!("{:?}", p.bjt_voltages);
}

fn print_progress(pct: f64) {
    const DONE: &str = "####################################################################################################";
    print!("\rprogress: {} {pct:.2}%", &DONE[..pct as usize]);
    std::io::stdout().flush().unwrap();
}

fn clear_row() {
    print!("\r\x1B[2K");
    std::io::stdout().flush().unwrap();
}

#[inline]
fn run_audio_file(
    p: &mut Mk2cp,
    input_path: impl AsRef<Path>,
    sample_rate: u32,
) {
    p.warm_up();
    println!("--- \x1B[1;32mWorking on:\x1B[0m {:?} ---", input_path.as_ref());

    #[cfg(feature = "stats")] let now = std::time::Instant::now();

    let mut out_min = 1.0;
    let mut out_max = -1.0;

    let mut streamer = wav::streamer(input_path, 4096).unwrap();
    match streamer.run(|v_in, pct| {
        let out = p.process(v_in);
        if out > out_max { out_max = out }
        if out < out_min { out_min = out }

        print_progress(pct);
    }) {
        Ok(num_sample) => print_result(
            #[cfg(feature = "stats")] now,
            p,
            sample_rate,
            num_sample,
            out_min,
            out_max,
        ),
        Err(err) => {
            println!("\n--- ERROR ENCOUTERED ---");
            println!(" > {err:?}");
        },
    }
}

fn run_sine_wave(p: &mut Mk2cp, sample_rate: u32) {
    const FREQ_PI2: f64 = 2.0 * core::f64::consts::PI * 1e3;

    p.warm_up();
    println!("--- \x1B[1;32mWorking on:\x1B[0m sine_wave ---");

    #[cfg(feature = "stats")] let now = std::time::Instant::now();

    let mut out_min = 1.0;
    let mut out_max = -1.0;

    let num_sample = 48000;
    let amplitude = 0.1;

    let sine_wave = |t: f64| -> f64 { (FREQ_PI2 * t).sin() };

    for i in 0..num_sample {
        let t = i as f64 / 48e3;
        let input = sine_wave(t) * amplitude;
        let out = p.process(input);

        if out > out_max { out_max = out }
        if out < out_min { out_min = out }

        let pct = i as f64 / num_sample as f64 * 100.0;
        print_progress(pct);
    }

    print_result(
        #[cfg(feature = "stats")] now,
        p,
        sample_rate,
        num_sample,
        out_min,
        out_max,
    );
}

#[inline]
fn process_audio_file(
    p: &mut Mk2cp,
    input_path: impl AsRef<Path>,
    output_path: impl AsRef<Path>,
    sample_rate: u32,
) {
    p.warm_up();
    println!("--- \x1B[1;32mWorking on:\x1B[0m {:?} ---", input_path.as_ref());

    #[cfg(feature = "stats")] let now = std::time::Instant::now();

    let mut out_min = 1.0;
    let mut out_max = -1.0;

    let mut streamer = wav::streamer(input_path, 4096).unwrap();
    match streamer.process(output_path, |v_in, pct| {
            let out = p.process(v_in);
            if out > out_max { out_max = out }
            if out < out_min { out_min = out }
            print_progress(pct);
            out
        })
    {
        Ok(num_sample) => print_result(
            #[cfg(feature = "stats")] now,
            p,
            sample_rate,
            num_sample,
            out_min,
            out_max,
        ),
        Err(err) => {
            println!("\n--- ERROR ENCOUTERED ---");
            println!(" > {err:?}");
        },
    }
}

fn get_input<'a>(commands: &'a Commands, root: &'a Path) -> PathBuf {
    let input = commands
        .input_path
        .as_ref()
        .map(String::as_str)
        .unwrap_or("assets/input7.wav");
    root.join(input)
}

fn process(
    p: &mut Mk2cp,
    commands: &Commands,
    sample_rate: f64,
) {
    let root = std::path::Path::new(&env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap();

    match commands.process {
        Process::Audio => {
            println!("mode: audio");
            let input_path = get_input(commands, root);
            run_audio_file(p, input_path, sample_rate as _);
        }
        Process::SineWave => {
            println!("mode: sine wave");
            run_sine_wave(p, sample_rate as _);
        }
        Process::Process => {
            let output_path = commands
                .output_path
                .as_ref()
                .map(|o| root.join(o))
                .expect("Please provide the output path");
            println!("mode: process");
            let input_path = get_input(commands, root);
            process_audio_file(
                p,
                input_path,
                output_path,
                sample_rate as _,
            );
        }
        Process::Print => {
            p.preamp.state.a.a_inv.matrix.copy_data(&p.preamp.state.constant_state);
            p.preamp.model.stamp_potentiometers(&mut p.preamp.state);
            p.preamp.model.update_switches(&mut p.preamp.state);
            p.preamp.state.a.initialize();

            let sparse = p.preamp.state.a.a_inv.matrix.to_sparse();
            println!("{sparse:?}");
        }
    }
}

fn main() {
    let sample_rate = 48e3;
    let mode = OversamplingMode::None;
    let commands = Commands::new();
    let mut p = Mk2cp::new(sample_rate, mode, &commands);

    process(&mut p, &commands, sample_rate);
}
