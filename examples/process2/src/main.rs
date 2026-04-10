use mk2cp_lib::pre_amp::Mark2CP;
use oversampling::*;

fn main() {
    let input_path = "./assets/input7.wav";
    let output_path = "./assets/v2_i7_x1.wav";

    let sample_rate = 48e3;
    let mode = OversamplingMode::None;
    let mut p = Mark2CP::new();

    p.set_sample_rate(sample_rate, mode);
    p.set_80_hz(0.5 * (1.0 + 6.0 / 12.0));
    p.set_240_hz(0.5 * (1.0 + 5.0 / 12.0));
    p.set_750_hz(0.5 * (1.0 + -7.0 / 12.0));
    p.set_2200_hz(0.5 * (1.0 + 3.0 / 12.0));
    p.set_6600_hz(0.5 * (1.0 + 4.0 / 12.0));

    println!("--- Warming up ---");
    for _ in 0..100_000 { p.process(0.0); }

    #[cfg(feature = "stats")] p.reset_stats();
    println!("--- Working on: {input_path:?} -> {output_path:?} ---");

    #[cfg(feature = "stats")] let now = std::time::Instant::now();
    let mut min = 1.0;
    let mut max = -1.0;
    let freq = 410f64.recip();
    match wav::process_wav_file(
        input_path, output_path, |v_in, pct| {
            let out = p.process(v_in);
            if out > max { max = out }
            if out < min { min = out }
            print!("\rprogress: {} {pct:.2} %", "#".repeat(pct as usize));
            out * freq
        })
    {
        Ok(num_samples) => {
            #[cfg(feature = "stats")] let end = now.elapsed();

            println!("\n--- FINISHED: written to: {output_path} ---");
            let _ = num_samples;

            #[cfg(feature = "stats")]
            {
                p.print_stats();

                let time_per_sample = end.div_f64(num_samples as f64);

                println!(" > samples: {num_samples}");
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
