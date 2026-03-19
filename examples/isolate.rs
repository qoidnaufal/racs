use amico::*;

fn main() {
    let mut v1a = mna::v1a::V1AStage::new();
    let mut v1b = mna::v1b::LeadStage::new();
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

    let file_path = "./assets/input0.wav";
    println!("--- WORKING: {} ---", file_path);

    #[cfg(feature = "stats")]
    let now = std::time::Instant::now();

    // let mut v1a_min = 1.0; let mut v1a_max = -1.0;
    // let mut v1b_min = 1.0; let mut v1b_max = -1.0;
    // let mut v2b_min = 1.0; let mut v2b_max = -1.0;
    // let mut v2a_min = 1.0; let mut v2a_max = -1.0;

    match crate::wav::test_wav_file(
        file_path, |v_in, pct| {
            let v1a_out = v1a.process(v_in);
            // if v1a_out > v1a_max { v1a_max = v1a_out }
            // if v1a_out < v1a_min { v1a_min = v1a_out }

            let v1b_out = v1b.process(v1a_out);
            // if v1b_out > v1b_max { v1b_max = v1b_out }
            // if v1b_out < v1b_min { v1b_min = v1b_out }

            let v2b_out = v2b.process(v1b_out);
            // if v2b_out > v2b_max { v2b_max = v2b_out }
            // if v2b_out < v2b_min { v2b_min = v2b_out }

            let _ = v2a.process(v2b_out);
            // if v2a_out > v2a_max { v2a_max = v2a_out }
            // if v2a_out < v2a_min { v2a_min = v2a_out }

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
                println!(" > time per cycle: {:.2?}", time_per_sample * 48000);
            }

            // println!("v1a_min: {v1a_min:.2}\nv1a_max: {v1a_max:.2}\n");
            // println!("v1b_min: {v1b_min:.2}\nv1b_max: {v1b_max:.2}\n");
            // println!("v2b_min: {v2b_min:.2}\nv2b_max: {v2b_max:.2}\n");
            // println!("v2a_min: {v2a_min:.2}\nv2a_max: {v2a_max:.2}\n");
        },
        Err(err) => println!("\n--- ERROR ENCOUTERED : {err:?}"),
    }
}
