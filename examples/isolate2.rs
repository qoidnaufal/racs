use amico::*;

use mna::stage1::{
    v1a::V1AStage,
    pre_gain_eq::PreGainEq,
    v1b::V1BStage,
};

use mna::stage2::{
    v3b::V3BStage,
    v4a::V4AStage,
    rhythm::RhythmChannel,
};

use mna::stage3::{
    v2a::MixerStage,
    v2b::V2BStage,
};

fn main() {
    let mut v1a = V1AStage::new();
    let mut pge = PreGainEq::new();
    let mut v1b = V1BStage::new();
    let mut v3b = V3BStage::new();
    let mut v4a = V4AStage::new();
    let mut rtm = RhythmChannel::new();
    let mut v2a = MixerStage::new();
    let mut v2b = V2BStage::new();

    let sample_rate: f64 = 48e3;

    v1a.set_sample_rate(sample_rate);
    pge.set_sample_rate(sample_rate);
    v1b.set_sample_rate(sample_rate);
    v3b.set_sample_rate(sample_rate);
    v4a.set_sample_rate(sample_rate);
    rtm.set_sample_rate(sample_rate);
    v2a.set_sample_rate(sample_rate);
    v2b.set_sample_rate(sample_rate);

    println!("--- Warming up ---");
    for _ in 0..100_000 {
        let out1 = v1a.process(0.0);
        let out2 = pge.process(out1);
        let out3 = v1b.process(out2);
        let out4 = v3b.process(out3);
        let mix0 = v4a.process(out4);
        let mix1 = rtm.process(out3);
        // let out5 = v2a.process((mix0 + mix1) / 2.0);
        let out5 = v2a.process(mix0 + mix1);
        let _ = v2b.process(out5);
    }

    #[cfg(feature = "stats")]
    {
        v1a.mna.reset_stats();
        pge.mna.reset_stats();
        v1b.mna.reset_stats();
        v3b.mna.reset_stats();
        v4a.mna.reset_stats();
        rtm.mna.reset_stats();
        v2a.mna.reset_stats();
        v2b.mna.reset_stats();
    }

    let file_path = "./assets/input0.wav";
    println!("--- WORKING: {:?} ---", file_path);

    #[cfg(feature = "stats")]
    let now = std::time::Instant::now();

    let mut in_min = 1.0; let mut in_max = -1.0;
    let mut v1a_min = 1.0; let mut v1a_max = -1.0;
    let mut pge_min = 1.0; let mut pge_max = -1.0;
    let mut v1b_min = 1.0; let mut v1b_max = -1.0;
    let mut v3b_min = 1.0; let mut v3b_max = -1.0;
    let mut v4a_min = 1.0; let mut v4a_max = -1.0;
    let mut rtm_min = 1.0; let mut rtm_max = -1.0;
    let mut v2a_min = 1.0; let mut v2a_max = -1.0;
    let mut v2b_min = 1.0; let mut v2b_max = -1.0;

    match crate::wav::test_wav_file(
        file_path, |sample, pct| {
            if sample > in_max { in_max = sample }
            if sample < in_min { in_min = sample }

            let v1a_out = v1a.process(sample);
            if v1a_out > v1a_max { v1a_max = v1a_out }
            if v1a_out < v1a_min { v1a_min = v1a_out }

            let pge_out = pge.process(v1a_out);
            if pge_out > pge_max { pge_max = pge_out }
            if pge_out < pge_min { pge_min = pge_out }

            let v1b_out = v1b.process(pge_out);
            if v1b_out > v1b_max { v1b_max = v1b_out }
            if v1b_out < v1b_min { v1b_min = v1b_out }

            let v3b_out = v3b.process(v1b_out);
            if v3b_out > v3b_max { v3b_max = v3b_out }
            if v3b_out < v3b_min { v3b_min = v3b_out }

            let v4a_out = v4a.process(v3b_out);
            if v4a_out > v4a_max { v4a_max = v4a_out }
            if v4a_out < v4a_min { v4a_min = v4a_out }

            let rtm_out = rtm.process(v1b_out);
            if rtm_out > rtm_max { rtm_max = rtm_out }
            if rtm_out < rtm_min { rtm_min = rtm_out }

            let v2a_out = v2a.process(v4a_out + rtm_out);
            // let v2a_out = v2a.process((v4a_out + rtm_out) / 2.0);
            if v2a_out > v2a_max { v2a_max = v2a_out }
            if v2a_out < v2a_min { v2a_min = v2a_out }

            let v2b_out = v2b.process(v2a_out);
            if v2b_out > v2b_max { v2b_max = v2b_out }
            if v2b_out < v2b_min { v2b_min = v2b_out }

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
                pge.mna.print_stats("pre");
                v1b.mna.print_stats("v1b");
                v3b.mna.print_stats("v3b");
                v4a.mna.print_stats("v4a");
                rtm.mna.print_stats("rtm");
                v2a.mna.print_stats("v2a");
                v2b.mna.print_stats("v2b");

                let time_per_sample = end.div_f64(v1a.mna.stats.m_samples as f64);

                println!(" > samples: {}", v1a.mna.stats.m_samples);
                println!(" > time taken: {end:?}");
                println!(" > time per sample: {time_per_sample:?}");
                println!(" > time per cycle: {:.2?}\n", time_per_sample * 48000);
            }

            println!("input_min: {in_min:.2} input_max: {in_max:.2}");
            println!("v1a_min: {v1a_min:.2} v1a_max: {v1a_max:.2}");
            println!("pge_min: {pge_min:.2} pge_max: {pge_max:.2}");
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
