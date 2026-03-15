use amico::*;

fn main() {
    let mut v1a = v1a::V1AStage::new();
    let mut v1b = v1b::V1BStage::new();
    v1a.set_sample_rate(48e3); v1b.set_sample_rate(48e3);
    let file_path = "./assets/input0.wav";
    println!("--- WORKING: {} ---", file_path);
    let now = std::time::Instant::now();
    let mut v1a_min = 1.0; let mut v1a_max = -1.0;
    let mut v1b_min = 1.0; let mut v1b_max = -1.0;
    match crate::wav::test_wav_file(
        file_path, |v_in, pct| {
            let v1a_out = v1a.process(v_in);
            if v1a_out > v1a_max { v1a_max = v1a_out }
            if v1a_out < v1a_min { v1a_min = v1a_out }
            let out = v1b.process(v1a_out);
            if out > v1a_max { v1b_max = out }
            if out < v1a_min { v1b_min = out }
            print!("\rprogress: {} {pct:.2} %", "#".repeat(pct as usize));
        }
    ) {
        Ok(_) => {
            let end = now.elapsed();
            println!("\n--- FINISHED ---");
            v1a.mna.print_stats("v1a");
            v1b.mna.print_stats("v2a");
            println!("v1a_min: {v1a_min:.2} v1a_max: {v1a_max:.2}");
            println!("v1b_min: {v1b_min:.2} v1b_max: {v1b_max:.2}");
            println!("time taken: {end:?}");
            let time_per_sample = end.div_f64(v1b.mna.m_samples as f64);
            println!("time per sample: {time_per_sample:?}");
            println!("time per cycle: {:.2?}", time_per_sample * 48000)
        },
        Err(err) => println!("\n--- ERROR ENCOUTERED : {err:?}"),
    }
}
