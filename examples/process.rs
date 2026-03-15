use amico::*;

fn main() {
    let mut p = Mark2CP::new();
    p.set_sample_rate(48000.0);
    p.set_volume(0.5);
    p.set_bass(0.25);
    p.set_mid(0.6);
    p.set_treble(0.6);
    p.set_gain(0.8);
    p.set_master(0.7);

    // warm up
    println!("--- Warming up ---");
    for _ in 0..100_000 { p.process(0.0); }

    p.reset_stats();
    println!("--- Start ---");

    let now = std::time::Instant::now();
    let mut min = 1.0;
    let mut max = -1.0;
    match process_wav_file(
        "./assets/input4.wav",
        "./assets/rust4.wav", |v_in, pct| {
            let out = p.process(v_in);
            if out > max { max = out }
            if out < min { min = out }
            print!("\rprogress: {} {pct:.2} %", "#".repeat(pct as usize));
            // if i % 48000 == 0 { println!("\n -> vmin: {min}, vmax: {max}") }
            out / 410.0
        })
    {
        Ok(_) => {
            let end = now.elapsed();
            println!("\n--- SUCESS ---");
            p.print_stats();
            println!("vmin: {min} vmax: {max}");
            println!("time taken: {end:?}");
        },
        Err(err) => {
            println!("\n--- ERROR ENCOUTERED ---");
            println!(" > {err:?}");
        },
    }
}
