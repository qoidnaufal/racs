use amico::*;

fn main() {
    let mut v1a = mna::v1a::V1AStage::new();
    let mut v1b = mna::channel::ChannelStage::new();
    let mut v2b = mna::v2b::V2BStage::new();
    let mut v2a = mna::v2a::V2AStage::new();

    v1a.set_sample_rate(48e3); v1b.set_sample_rate(48e3);
    v2b.set_sample_rate(48e3); v2a.set_sample_rate(48e3);

    println!("--- Warming up ---");
    for _ in 0..100_000 {
        let out1 = v1a.process(0.0);
        let out2 = v1b.process(out1);
        let out3 = v2b.process(out2);
        let _ = v2a.process(out3);
    }

    #[cfg(feature = "stats")]
    {
        v1a.mna.reset_stats(); v1b.mna.reset_stats();
        v2b.mna.reset_stats(); v2a.mna.reset_stats();
    }

    let file_path = "./assets/input4.wav";
    println!("--- WORKING: {:?} ---", file_path);

    #[cfg(feature = "stats")]
    let now = std::time::Instant::now();

    let mut in_min = 1.0; let mut in_max = -1.0;
    let mut out_min = 1.0; let mut out_max = -1.0;

    match crate::wav::test_wav_file(
        file_path, |sample, pct| {
            if sample > in_max { in_max = sample }
            if sample < in_min { in_min = sample }

            let v1a_out = v1a.process(sample);
            let v1b_out = v1b.process(v1a_out);
            let v2b_out = v2b.process(v1b_out);
            let out = v2a.process(v2b_out);

            if out > out_max { out_max = out }
            if out < out_min { out_min = out }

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
                v1b.mna.print_stats("v1b");
                v2b.mna.print_stats("v2b");
                v2a.mna.print_stats("v2a");

                let time_per_sample = end.div_f64(v1a.mna.stats.m_samples as f64);

                println!(" > samples: {}", v1a.mna.stats.m_samples);
                println!(" > time taken: {end:?}");
                println!(" > time per sample: {time_per_sample:?}");
                println!(" > time per cycle: {:.2?}\n", time_per_sample * 48000);
            }

            println!("v1a_min: {in_min:.2} v1a_max: {in_max:.2}");
            println!("v2a_min: {out_min:.2} v2a_max: {out_max:.2}");
        },
        Err(err) => println!("\n--- ERROR ENCOUTERED : {err:?}"),
    }
}
