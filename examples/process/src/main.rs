use mk2cp_lib::coupling::v1a_v1b_coupling::Stage1;
use mk2cp_lib::coupling::v3b_v4a_coupling::Stage2;
use mk2cp_lib::stage3::v2a::MixerStage;
use mk2cp_lib::stage3::v2b::V2BStage;
use mk2cp_lib::post_eq::PostEq;
use mk2cp_lib::OversamplingMode;

pub struct Preamp {
    stage1: Stage1,
    stage2: Stage2,
    v2a: MixerStage,
    v2b: V2BStage,
    post_eq: PostEq,
}

impl Preamp {
    fn new(sample_rate: f64, mode: OversamplingMode) -> Self {
        let mut this = Self {
            stage1: Stage1::new(),
            stage2: Stage2::new(),
            v2a: MixerStage::new(),
            v2b: V2BStage::new(),
            post_eq: PostEq::new(),
        };

        this.stage1.set_oversampling(mode, sample_rate);
        this.stage2.set_oversampling(mode, sample_rate);
        this.v2a.set_oversampling(mode, sample_rate);
        this.v2b.set_oversampling(mode, sample_rate);
        this.post_eq.set_oversampling(mode, sample_rate);

        this.post_eq.block.set_80_hz(0.5 * (1.0 + 6.0 / 12.0));
        this.post_eq.block.set_240_hz(0.5 * (1.0 + 5.0 / 12.0));
        this.post_eq.block.set_750_hz(0.5 * (1.0 + -7.0 / 12.0));
        this.post_eq.block.set_2200_hz(0.5 * (1.0 + 3.0 / 12.0));
        this.post_eq.block.set_6600_hz(0.5 * (1.0 + 4.0 / 12.0));

        this
    }

    fn process(&mut self, input: f64) -> f64 {
        let input = self.stage1.process(input);
        let input = self.stage2.process(input);
        let input = self.v2a.process(input);
        let input = self.v2b.process(input);
        self.post_eq.process(input)
    }

    #[cfg(feature = "stats")]
    pub fn reset_stats(&mut self) {
        self.stage1.mna.reset_stats();
        self.stage2.mna.reset_stats();
        self.v2a.mna.reset_stats();
        self.v2b.mna.reset_stats();
        self.post_eq.mna.reset_stats();
    }

    #[cfg(feature = "stats")]
    pub fn print_stats(&self) {
        self.stage1.mna.print_stats("stage1");
        self.stage2.mna.print_stats("stage2");
        self.v2a.mna.print_stats("v2a");
        self.v2b.mna.print_stats("v2b");
        self.post_eq.mna.print_stats("post-eq");
    }
}

fn main() {
    let input_path = "./assets/input5.wav";
    let output_path = "./assets/version3_5a.wav";
    let sample_rate = 48e3;
    let mode = OversamplingMode::None;
    let mut p = Preamp::new(sample_rate, mode);

    println!("--- Warming up ---");
    for _ in 0..100_000 { p.process(0.0); }

    #[cfg(feature = "stats")] p.reset_stats();
    println!("--- Working on: {input_path:?} -> {output_path:?} ---");

    #[cfg(feature = "stats")] let now = std::time::Instant::now();
    let mut min = 1.0;
    let mut max = -1.0;
    match wav::process_wav_file(
        input_path, output_path, |v_in, pct| {
            let out = p.process(v_in);
            if out > max { max = out }
            if out < min { min = out }
            print!("\rprogress: {} {pct:.2} %", "#".repeat(pct as usize));
            out / 410.0
        })
    {
        Ok(_) => {
            #[cfg(feature = "stats")] let end = now.elapsed();

            println!("\n--- FINISHED: written to: {output_path} ---");

            #[cfg(feature = "stats")]
            {
                p.print_stats();

                let sample_count = p.stage1.mna.stats.m_samples / mode.factor();
                let time_per_sample = end.div_f64(sample_count as f64);

                println!(" > samples: {sample_count}");
                println!(" > time taken: {end:?}");
                println!(" > time per sample: {time_per_sample:?}");
                println!(" > time per cycle: {:.2?}", time_per_sample * 48000);
            }
            println!("vmin: {min:.2} vmax: {max:.2}");
        },
        Err(err) => {
            println!("\n--- ERROR ENCOUTERED ---");
            println!(" > {err:?}");
        },
    }
}
