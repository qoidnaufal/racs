use mk2cp_lib::{
    stage1::{v1a::*, pre_eq::*, v1b::*},
    stage2::{v3b::*, v4a::*},
    stage3::{v2a::*, v2b::*},
};

use oversampling::*;

fn main() {
    let file_path = "./assets/input5.wav";
    let sample_rate: f64 = 48e3;
    let mode = OversamplingMode::X4;
    let factor = mode.factor_f();

    let mut oversampler = FixedOversampler::new(mode);

    let mut v1a = V1AStage::new();
    let mut pre = PreGainEq::new();
    let mut v1b = V1BStage::new();
    let mut v3b = V3BStage::new();
    let mut v4a = V4AStage::new();
    let mut v2a = MixerStage::new();
    let mut v2b = V2BStage::new();

    v1a.set_sample_rate(sample_rate, factor);
    pre.set_sample_rate(sample_rate, factor);
    v1b.set_sample_rate(sample_rate, factor);
    v3b.set_sample_rate(sample_rate, factor);
    v4a.set_sample_rate(sample_rate, factor);
    v2a.set_sample_rate(sample_rate, factor);
    v2b.set_sample_rate(sample_rate, factor);

    println!("--- Warming up ---");
    for _ in 0..100 {
        oversampler.process(0.0, |v_in| {
            let out1 = v1a.process(v_in);
            let out2 = pre.process(out1);
            let out3 = v1b.process(out2);
            let out4 = v3b.process(out3);
            let v4a_out = v4a.process(out4);
            let rtm_out = v1b.mna.x[5] + v3b.mna.x[8];
            let out5 = v2a.process(v4a_out + rtm_out);
            v2b.process(out5)
        });
    }

    #[cfg(feature = "stats")]
    {
        v1a.mna.reset_stats();
        pre.mna.reset_stats();
        v1b.mna.reset_stats();
        v3b.mna.reset_stats();
        v4a.mna.reset_stats();
        v2a.mna.reset_stats();
        v2b.mna.reset_stats();
    }

    println!("--- WORKING: {:?} ---", file_path);

    #[cfg(feature = "stats")]
    let now = std::time::Instant::now();

    let mut in_min = 1.0; let mut in_max = -1.0;
    let mut v1a_min = 1.0; let mut v1a_max = -1.0;
    let mut pre_min = 1.0; let mut pre_max = -1.0;
    let mut v1b_min = 1.0; let mut v1b_max = -1.0;
    let mut v3b_min = 1.0; let mut v3b_max = -1.0;
    let mut v4a_min = 1.0; let mut v4a_max = -1.0;
    let mut rtm_min = 1.0; let mut rtm_max = -1.0;
    let mut v2a_min = 1.0; let mut v2a_max = -1.0;
    let mut v2b_min = 1.0; let mut v2b_max = -1.0;

    match wav::test_wav_file(
        file_path, |sample, pct| {
            if sample > in_max { in_max = sample }
            if sample < in_min { in_min = sample }

            oversampler.process(sample, |v_in| {
                let v1a_out = v1a.process(v_in);
                if v1a_out > v1a_max { v1a_max = v1a_out }
                if v1a_out < v1a_min { v1a_min = v1a_out }

                let pre_out = pre.process(v1a_out);
                if pre_out > pre_max { pre_max = pre_out }
                if pre_out < pre_min { pre_min = pre_out }

                let v1b_out = v1b.process(pre_out);
                if v1b_out > v1b_max { v1b_max = v1b_out }
                if v1b_out < v1b_min { v1b_min = v1b_out }

                let v3b_out = v3b.process(v1b_out);
                if v3b_out > v3b_max { v3b_max = v3b_out }
                if v3b_out < v3b_min { v3b_min = v3b_out }

                let v4a_out = v4a.process(v3b_out);
                if v4a_out > v4a_max { v4a_max = v4a_out }
                if v4a_out < v4a_min { v4a_min = v4a_out }

                let rtm_out = v1b.mna.x[5] + v3b.mna.x[8];
                if rtm_out > rtm_max { rtm_max = rtm_out }
                if rtm_out < rtm_min { rtm_min = rtm_out }

                let v2a_out = v2a.process(v4a_out + rtm_out);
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
                v1a.mna.print_stats("v1a");
                pre.mna.print_stats("pre");
                v1b.mna.print_stats("v1b");
                v3b.mna.print_stats("v3b");
                v4a.mna.print_stats("v4a");
                // rtm.mna.print_stats("rtm");
                v2a.mna.print_stats("v2a");
                v2b.mna.print_stats("v2b");

                let sample_count = v1a.mna.stats.m_samples / mode.factor_u();
                let time_per_sample = end.div_f64(sample_count as f64);

                println!(" > samples: {}", sample_count);
                println!(" > time taken: {end:?}");
                println!(" > time per sample: {time_per_sample:?}");
                println!(" > time per cycle: {:.2?}\n", time_per_sample * 48000);
            }

            println!("input_min: {in_min:.2} input_max: {in_max:.2}");
            println!("v1a_min: {v1a_min:.2} v1a_max: {v1a_max:.2}");
            println!("pre_min: {pre_min:.2} pre_max: {pre_max:.2}");
            println!("v1b_min: {v1b_min:.2} v1b_max: {v1b_max:.2}");
            println!("v3b_min: {v3b_min:.2} v3b_max: {v3b_max:.2}");
            println!("v4a_min: {v4a_min:.2} v4a_max: {v4a_max:.2}");
            println!("rtm_min: {rtm_min:.2} rtm_max: {rtm_max:.2}");
            println!("v2a_min: {v2a_min:.2} v2a_max: {v2a_max:.2}");
            println!("v2b_min: {v2b_min:.2} v2b_max: {v2b_max:.2}");
        },
        Err(err) => println!("\n--- ERROR ENCOUTERED : {err:?}"),
    }
}
