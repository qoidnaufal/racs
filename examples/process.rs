use amico::*;

fn main() {
    let sample_rate = 48e3;
    let input_path = "./assets/input5.wav";
    let output_path = "./assets/rust5_rsd.wav";

    let mut p = mna::Mark2CP::new();

    p.set_sample_rate(sample_rate);
    p.set_volume(0.5);
    p.set_bass(0.25);
    p.set_mid(0.7);
    p.set_treble(0.5);
    p.set_gain(0.8);
    p.set_master(0.7);

    println!("--- Warming up ---");
    for _ in 0..100_000 { p.process(0.0); }

    // p.reset_stats();
    println!("--- Working on: {input_path:?} -> {output_path:?} ---");

    #[cfg(feature = "stats")] let now = std::time::Instant::now();
    // let mut min = 1.0;
    // let mut max = -1.0;
    match wav::process_wav_file(
        input_path, output_path, |v_in, pct| {
            let out = p.process(v_in);
            // if out > max { max = out }
            // if out < min { min = out }
            print!("\rprogress: {} {pct:.2} %", "#".repeat(pct as usize));
            out / 440.0
        })
    {
        Ok(_) => {
            #[cfg(feature = "stats")] let end = now.elapsed();

            println!("\n--- FINISHED: written to: {output_path} ---");

            #[cfg(feature = "stats")]
            {
                p.print_stats();

                let time_per_sample = end.div_f64(p.v1a.mna.stats.m_samples as f64);

                println!(" > samples: {}", p.v1a.mna.stats.m_samples);
                println!(" > time taken: {end:?}");
                println!(" > time per sample: {time_per_sample:?}");
                println!(" > time per cycle: {:.2?}", time_per_sample * 48000);
            }
            // println!("vmin: {min} vmax: {max}");
        },
        Err(err) => {
            println!("\n--- ERROR ENCOUTERED ---");
            println!(" > {err:?}");
        },
    }
}
