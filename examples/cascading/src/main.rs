use std::path::{Path, PathBuf};
use std::io::Write;

use mna::state2::{Circuit2, MnaState2};
use mna::DeviceVoltages;
use mesa_lib::cascading::stage1::Stage1;
use mesa_lib::cascading::stage2::Stage2;
use mesa_lib::cascading::stage3::Stage3;
use mesa_lib::post_eq_2::{GraphEq, JunctionVoltage};

use sampler::*;

enum Process {
    Audio,
    SineWave,
    Process,
}

impl From<&str> for Process {
    fn from(value: &str) -> Self {
        match value {
            "audio" => Self::Audio,
            "sine" => Self::SineWave,
            "process" => Self::Process,
            other => panic!("\x1B[31m[WARN]\x1B[0m {other:?} is invalid command")
        }
    }
}

struct Commands {
    input_path: Option<String>,
    output_path: Option<String>,
    vol1: Option<f64>,
    lead_drive: Option<f64>,
    master: Option<f64>,
    lead_master: Option<f64>,
    treble_shift: bool,
    bass_shift: bool,
    lead: bool,
    deep: bool,
    graph_eq: bool,
    process: Process,
}

impl Commands {
    fn new() -> Self {
        let mut this = Self {
            input_path: None,
            output_path: None,
            vol1: None,
            lead_drive: None,
            master: None,
            lead_master: None,
            treble_shift: true,
            bass_shift: false,
            lead: true,
            deep: true,
            graph_eq: true,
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
                    other => this.process = other.into(),
                }
                i += 1;
            }
        }

        this
    }
}

pub struct Mk2cp {
    stage1: Circuit2<Stage1>,
    stage2: Circuit2<Stage2>,
    stage3: Circuit2<Stage3>,
    post_eq: Circuit2<GraphEq>,
    tube_voltages: SpecialDeviceVoltages,
    bjt_voltages: DeviceVoltages<4, JunctionVoltage>,
    preamp_out_max: f64,
    preamp_out_min: f64,
    sampler: Sampler,
}

impl Mk2cp {
    fn new(sample_rate: f64, mode: OversamplingMode, commands: &Commands) -> Self {
        let sample_rate = sample_rate * mode.factor();

        let mut this = Self {
            stage1: Circuit2::new(sample_rate),
            stage2: Circuit2::new(sample_rate),
            stage3: Circuit2::new(sample_rate),
            post_eq: Circuit2::new(sample_rate),
            tube_voltages: SpecialDeviceVoltages::new(),
            bjt_voltages: DeviceVoltages::new("BjtVoltages"),
            preamp_out_max: -300.0,
            preamp_out_min: 300.0,
            sampler: Sampler::new(mode)
        };

        if let Some(val) = commands.vol1 { this.stage1.model.set_volume1(val) }
        if let Some(val) = commands.lead_drive { this.stage2.model.set_lead_drive(val) }
        if let Some(val) = commands.master { this.stage3.model.set_master(val) }
        if let Some(val) = commands.lead_master { this.stage3.model.set_lead_master(val) }
        this.stage1.model.toggle_treble_shift(commands.treble_shift);
        this.stage1.model.toggle_bass_shift(commands.bass_shift);
        this.stage2.model.toggle_lead(commands.lead);
        this.stage3.model.toggle_lead(commands.lead);
        this.stage3.model.toggle_deep(commands.deep);
        this.post_eq.model.set_active(commands.graph_eq);

        this
    }

    fn process(&mut self, input: f64) -> f64 {
        self.sampler.process(input, |v_in| {
            let s1_out = self.stage1.process(v_in);
            let s2_out = self.stage2.process(s1_out);
            let preamp_out = self.stage3.process(s2_out);

            self.tube_voltages.record(
                self.stage1.state.voltages(),
                self.stage2.state.voltages(),
                self.stage3.state.voltages(),
            );

            if preamp_out < self.preamp_out_min { self.preamp_out_min = preamp_out }
            if preamp_out > self.preamp_out_max { self.preamp_out_max = preamp_out }

            let out = self.post_eq.process(preamp_out);
            self.bjt_voltages.record(&self.post_eq.state.voltages());
            out
        })
    }

    fn warm_up(&mut self) {
        println!("--- \x1B[1;32mWarming up\x1B[0m ---");
        for i in 0..48000 {
            self.sampler.process(0.0, |input| {
                let s1_out = self.stage1.process(input);
                let s2_out = self.stage2.process(s1_out);
                let preamp_out = self.stage3.process(s2_out);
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
        self.stage1.state.reset_stats();
        self.stage2.state.reset_stats();
        self.stage3.state.reset_stats();
        self.post_eq.state.reset_stats();
    }

    #[cfg(feature = "stats")]
    pub fn print_stats(&self, num_samples: usize) {
        let factor = self.sampler.mode.factor();
        let num_samples = num_samples as f64 * factor;
        self.stage1.state.print_stats("stage1", num_samples);
        self.stage2.state.print_stats("stage2", num_samples);
        self.stage3.state.print_stats("stage3", num_samples);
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
    println!(" > preamp out min: {:.2}, preamp out max {:.2}", p.preamp_out_min, p.preamp_out_max);
    println!(" > output_min: {out_min:.2} output_max: {out_max:.2}");
    println!("{:?}", p.tube_voltages);
    println!("{:?}", p.bjt_voltages);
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
    p.warm_up();
    println!("--- \x1B[1;32mWorking on:\x1B[0m sine_wave ---");

    #[cfg(feature = "stats")] let now = std::time::Instant::now();

    let mut out_min = 1.0;
    let mut out_max = -1.0;

    let num_sample = 48000 * 4;
    let amplitude = 0.6;

    let sine_wave = |t: f64, freq: f64| -> f64 { (2.0 * core::f64::consts::PI * freq * t).sin() };

    for i in 0..num_sample {
        let t = i as f64 / 48e3;
        let input = sine_wave(t, 880.0) * amplitude;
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
    }
}

#[derive(Clone, Copy)]
pub struct SpecialTubeVoltage {
    v_g: [f64; 2],
    v_p: [f64; 2],
    v_k: [f64; 2],
}

impl SpecialTubeVoltage {
    fn new() -> Self {
        Self {
            // min, max
            v_g: [100.0, -100.0],
            v_p: [500.0, -100.0],
            v_k: [100.0, -100.0],
        }
    }

    fn fmt_space(&self, val: f64) -> usize {
        let s = val.is_sign_negative() as usize;
        let vabs = val.abs() as usize;
        let digits = if vabs != 0 { vabs.ilog10() } else { 0 };
        digits as usize + s
    }

    fn fmt_string(
        &self,
        min: f64,
        max: f64,
        width: usize,
        prefix: impl core::fmt::Display,
        suffix: impl core::fmt::Display,
    ) -> String {
        let min_space = self.fmt_space(min);
        let max_space = self.fmt_space(max);
        let min_width = width - min_space;
        let max_width = width - max_space;
        format!("\x1B[1;32m[{prefix}_{suffix}]\x1B[0m min: {:min_width$}\x1B[1;34m{min:.2}\x1B[0m, max: {:max_width$}\x1B[1;34m{max:.2}\x1B[0m", "", "")
    }

    fn record(&mut self, v: &[f64], ng: usize, np: usize, nk: usize) {
        let v_g = v[ng];
        let v_p = v[np];
        let v_k = v[nk];

        if v_g < self.v_g[0] { self.v_g[0] = v_g }
        if v_g > self.v_g[1] { self.v_g[1] = v_g }
        if v_p < self.v_p[0] { self.v_p[0] = v_p }
        if v_p > self.v_p[1] { self.v_p[1] = v_p }
        if v_k < self.v_k[0] { self.v_k[0] = v_k }
        if v_k > self.v_k[1] { self.v_k[1] = v_k }
    }

    fn fmt_width(&self, widths: &mut [usize]) {
        let v_g = self.v_g.iter().fold(0usize, |dv, v| dv.max(self.fmt_space(*v)));
        let v_p = self.v_p.iter().fold(0usize, |dv, v| dv.max(self.fmt_space(*v)));
        let v_k = self.v_k.iter().fold(0usize, |dv, v| dv.max(self.fmt_space(*v)));
        widths[0] = widths[0].max(v_g);
        widths[1] = widths[1].max(v_p);
        widths[2] = widths[2].max(v_k);
    }

    fn write(&self, f: &mut core::fmt::Formatter<'_>, widths: &[usize], suffix: &str) -> core::fmt::Result {
        let v_g = self.fmt_string(self.v_g[0], self.v_g[1], widths[0], "vg", suffix);
        let v_p = self.fmt_string(self.v_p[0], self.v_p[1], widths[1], "vp", suffix);
        let v_k = self.fmt_string(self.v_k[0], self.v_k[1], widths[2], "vk", suffix);

        write!(f, "{v_g}, {v_p}, {v_k},")
    }
}

pub struct SpecialDeviceVoltages {
    inner: [SpecialTubeVoltage; 6],
}

impl SpecialDeviceVoltages {
    fn new() -> Self {
        Self {
            inner: [SpecialTubeVoltage::new(); 6]
        }
    }

    pub fn record(&mut self, x1: &[f64], x2: &[f64], x3: &[f64]) {
        self.inner[0].record(x1, 0, 2, 4);
        self.inner[1..4]
            .iter_mut()
            .enumerate()
            .for_each(|(idx, recorder)| recorder.record(x2, idx, idx + 4, idx + 8));
        self.inner[4..6]
            .iter_mut()
            .enumerate()
            .for_each(|(idx, recorder)| recorder.record(x3, idx, idx + 2, idx + 4));
    }
}

impl core::fmt::Debug for SpecialDeviceVoltages {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "\x1B[1;33mTubeVoltage\x1B[0m {{")?;
        let mut widths = [0usize; 6];
        for i in 0..6 {
            self.inner[i].fmt_width(&mut widths);
        }
        for i in 0..6 {
            let suffix = match i {
                0 => "1a",
                1 => "1b",
                2 => "3b",
                3 => "4a",
                4 => "2b",
                5 => "2a",
                _ => panic!("There are only 6 tubes!"),
            };
            write!(f, "{:>4}", "")?;
            self.inner[i].write(f, &widths, suffix)?;
            writeln!(f, "")?;
        }
        write!(f, "}}")
    }
}

fn main() {
    let sample_rate = 48e3;
    let mode = OversamplingMode::None;
    let commands = Commands::new();
    let mut p = Mk2cp::new(sample_rate, mode, &commands);

    process(&mut p, &commands, sample_rate);
}
