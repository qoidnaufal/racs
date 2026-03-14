use ampitheater::*;

fn main() {
    let mut v1a = v1a::V1AStage::new();
    let mut v1b = v1b::V1BStage::new();
    v1a.prepare(48e3); v1b.prepare(48e3);
    let now = std::time::Instant::now();
    let mut min = 1.0; let mut max = -1.0;
    match crate::wav::test_wav_file(
        "./assets/input4.wav", |v_in, pct| {
            let v1a_out = v1a.process(v_in);
            let out = v1b.process(v1a_out);
            if out > max { max = out }
            if out < min { min = out }
            print!("\rprogress: {} {pct:.2} %", "#".repeat(pct as usize));
        }
    ) {
        Ok(_) => {
            let end = now.elapsed();
            println!("\n--- FINISHED");
            v1a.mna.print_stats("v1a");
            v1b.mna.print_stats("v2a");
            println!("vmin: {min} vmax: {max}");
            println!("time taken: {end:?}");
            println!("time per sample: {:?}", end.div_f64(v1b.mna.m_samples as f64))
        },
        Err(err) => println!("\n--- ERROR ENCOUTERED : {err:?}"),
    }
}
