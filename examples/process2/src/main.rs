use mk2cp_lib::pre_amp::Mark2CP;
use mk2cp_lib::OversamplingMode;

fn main() {
    let sample_rate = 48e3;
    let mode = OversamplingMode::X4;

    let input_path = "./assets/input5.wav";
    let output_path = "./assets/version2_5c.wav";

    let mut p = Mark2CP::new();
    p.set_oversampling(mode, sample_rate);
    p.set_80_hz(0.5 + 0.5 * 6.0 / 12.0);
    p.set_240_hz(0.5 + 0.5 * 5.0 / 12.0);
    p.set_750_hz(0.5 + 0.5 * -7.0 / 12.0);
    p.set_2200_hz(0.5 + 0.5 * 3.0 / 12.0);
    p.set_6600_hz(0.5 + 0.5 * 4.0 / 12.0);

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

                let sample_count = p.v1a.mna.stats.m_samples / mode.factor();
                let time_per_sample = end.div_f64(sample_count as f64);

                println!(" > samples: {sample_count}");
                println!(" > time taken: {end:?}");
                println!(" > time per sample: {time_per_sample:?}");
                println!(" > time per cycle: {:.2?}", time_per_sample * 48000);
            }
            println!("vmin: {min} vmax: {max}");
        },
        Err(err) => {
            println!("\n--- ERROR ENCOUTERED ---");
            println!(" > {err:?}");
        },
    }
}
