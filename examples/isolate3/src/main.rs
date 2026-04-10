use mk2cp_lib::{
    coupling::v1a_v1b_coupling::Stage1,
    coupling::v3b_v4a_coupling::Stage2,
    stage3::{v2a::MixerStage, v2b::V2BStage},
};

use oversampling::*;

fn main() {
    let file_path = "./assets/input6.wav";
    let sample_rate: f64 = 48e3;
    let mode = OversamplingMode::X4;
    let factor = mode.factor_f();

    let mut oversampler = FixedOversampler::new(mode);

    let mut stage1 = Stage1::new();
    let mut stage2 = Stage2::new();
    let mut v2a = MixerStage::new();
    let mut v2b = V2BStage::new();

    stage1.set_sample_rate(sample_rate, factor);
    stage2.set_sample_rate(sample_rate, factor);
    v2a.set_sample_rate(sample_rate, factor);
    v2b.set_sample_rate(sample_rate, factor);

    println!("--- Warming up ---");
    for _ in 0..100_000 {
        let out1 = stage1.process(0.0);
        let out2 = stage2.process(out1);
        let out3 = v2a.process(out2);
        let _ = v2b.process(out3);
    }

    // println!("output at plate: {}", stage1.mna.x[2]);

    #[cfg(feature = "stats")]
    {
        stage1.mna.reset_stats();
        stage2.mna.reset_stats();
        v2a.mna.reset_stats();
        v2b.mna.reset_stats();
    }

    println!("--- WORKING: {:?} ---", file_path);

    #[cfg(feature = "stats")]
    let now = std::time::Instant::now();

    let mut in_min = 1.0; let mut in_max = -1.0;
    let mut stage1_min = 1.0; let mut stage1_max = -1.0;
    let mut stage2_min = 1.0; let mut stage2_max = -1.0;
    let mut v2a_min = 1.0; let mut v2a_max = -1.0;
    let mut v2b_min = 1.0; let mut v2b_max = -1.0;

    match wav::test_wav_file(
        file_path, |sample, pct| {
            if sample > in_max { in_max = sample }
            if sample < in_min { in_min = sample }

            oversampler.process(sample, |input| {
                let stage1_out = stage1.process(input);
                if stage1_out > stage1_max { stage1_max = stage1_out }
                if stage1_out < stage1_min { stage1_min = stage1_out }

                let stage2_out = stage2.process(stage1_out);
                if stage2_out > stage2_max { stage2_max = stage2_out }
                if stage2_out < stage2_min { stage2_min = stage2_out }

                let v2a_out = v2a.process(stage2_out);
                if v2a_out > v2a_max { v2a_max = v2a_out }
                if v2a_out < v2a_min { v2a_min = v2a_out }

                let v2b_out = v2b.process(v2a_out);
                if v2b_out > v2b_max { v2b_max = v2b_out }
                if v2b_out < v2b_min { v2b_min = v2b_out }
                v2b_out
            });

            print!("\rprogress: {} {pct:.2} %", "#".repeat(pct as usize));
        }
    ) {
        Ok(_) => {
            #[cfg(feature = "stats")]
            let end = now.elapsed();

            println!("\n--- FINISHED ---");

            #[cfg(feature = "stats")]
            {
                stage1.mna.print_stats("stage1");
                stage2.mna.print_stats("stage2");
                v2a.mna.print_stats("v2a");
                v2b.mna.print_stats("v2b");

                let sample_count = stage1.mna.stats.m_samples / mode.factor_u();
                let time_per_sample = end.div_f64(sample_count as f64);

                println!(" > samples: {}", sample_count);
                println!(" > time taken: {end:?}");
                println!(" > time per sample: {time_per_sample:?}");
                println!(" > time per cycle: {:.2?}\n", time_per_sample * 48000);
            }

            println!("input_min: {in_min:.2} input_max: {in_max:.2}");
            println!("stage1_min: {stage1_min:.2} stage1_max: {stage1_max:.2}");
            println!("stage2_min: {stage2_min:.2} stage2_max: {stage2_max:.2}");
            println!("v2a_min: {v2a_min:.2} v2a_max: {v2a_max:.2}");
            println!("v2b_min: {v2b_min:.2} v2b_max: {v2b_max:.2}");
        },
        Err(err) => println!("\n--- ERROR ENCOUTERED : {err:?}"),
    }
}
