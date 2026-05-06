use mk2cp_lib::stage1::Stage1;
use mk2cp_lib::stage2::Stage2;
use mk2cp_lib::stage3::Stage3;
use mk2cp_lib::post_eq_2::PostEq;
use components::triode::*;

pub struct Preamp {
    stage1: Stage1,
    stage2: Stage2,
    stage3: Stage3,
    post_eq: PostEq,
}

pub struct TriodeTable {
    pub ip: Vec<f64>,
    pub ig: Vec<f64>,
    pub rows: usize,
    pub cols: usize,
    pub vpk_max: f64,
    pub vgk_min: f64,
    pub vgk_max: f64,
}

impl TriodeTable {
    pub fn new(model: TriodeModel, rows: usize, cols: usize, vgk_min: f64, vgk_max: f64, vpk_max: f64) -> Self {
        let mut ip = Vec::with_capacity(rows * cols);
        let mut ig = Vec::with_capacity(rows * cols);

        for r in 0..rows {
            for c in 0..cols {
                let vpk = (r as f64 / (rows - 1) as f64) * vpk_max;
                let vgk = vgk_min + (c as f64 / (cols - 1) as f64) * (vgk_max - vgk_min);
                
                let state = model.calc(vpk as f64, vgk as f64);
                ip.push(state.ip as f64);
                ig.push(state.ig as f64);
            }
        }
        Self { ip, ig, rows, cols, vpk_max, vgk_min, vgk_max }
    }

    #[inline(always)]
    pub fn lookup(&self, vpk: f64, vgk: f64) -> (f64, f64) {
        // Clamp inputs to table bounds to prevent out-of-bounds panics
        let vgk_clamped = vgk.clamp(self.vgk_min, self.vgk_max);
        let vpk_clamped = vpk.clamp(0.0, self.vpk_max);

        // Normalize to 0.0 - 1.0 range
        let norm_vgk = (vgk_clamped - self.vgk_min) / (self.vgk_max - self.vgk_min);
        let norm_vpk = vpk_clamped / self.vpk_max;

        // Scale to grid dimensions
        let fx = norm_vpk * (self.rows - 1) as f64;
        let fy = norm_vgk * (self.cols - 1) as f64;

        let x0 = fx.floor() as usize;
        let x1 = (x0 + 1).min(self.rows - 1);
        let y0 = fy.floor() as usize;
        let y1 = (y0 + 1).min(self.cols - 1);

        let dx = fx - x0 as f64;
        let dy = fy - y0 as f64;

        // Flat array indexing: index = x * cols + y
        let i00 = x0 * self.cols + y0;
        let i01 = x0 * self.cols + y1;
        let i10 = x1 * self.cols + y0;
        let i11 = x1 * self.cols + y1;

        // Bilinear interpolation for Plate Current (Ip)
        let ip_y0 = self.ip[i00] * (1.0 - dx) + self.ip[i10] * dx;
        let ip_y1 = self.ip[i01] * (1.0 - dx) + self.ip[i11] * dx;
        let ip = ip_y0 * (1.0 - dy) + ip_y1 * dy;

        // Bilinear interpolation for Grid Current (Ig)
        let ig_y0 = self.ig[i00] * (1.0 - dx) + self.ig[i10] * dx;
        let ig_y1 = self.ig[i01] * (1.0 - dx) + self.ig[i11] * dx;
        let ig = ig_y0 * (1.0 - dy) + ig_y1 * dy;

        (ip, ig)
    }
}

impl Preamp {
    fn new(sample_rate: f64) -> Self {
        Self {
            stage1: Stage1::with_sample_rate(sample_rate, 1.0),
            stage2: Stage2::with_sample_rate(sample_rate, 1.0),
            stage3: Stage3::with_sample_rate(sample_rate, 1.0),
            post_eq: PostEq::with_sample_rate(sample_rate, 1.0),
        }
    }

    fn process(&mut self, input: f64) -> f64 {
        let v_in = self.stage1.process(input);
        let v_in = self.stage2.process(v_in);
        let v_in = self.stage3.process(v_in);
        self.post_eq.process(v_in)
    }

    #[cfg(feature = "stats")]
    pub fn print_stats(&self, num_samples: f64) {
        self.stage1.mna.print_stats("stage1", num_samples);
        self.stage2.mna.print_stats("stage2", num_samples);
        self.stage3.mna.print_stats("stage3", num_samples);
        self.post_eq.mna.print_stats("post-eq", num_samples);
    }
}

fn main() {
    let sample_rate = 48e3;
    let mut p = Preamp::new(sample_rate);

    let num_samples = 48000;

    let mut vgk1a_max = -9999.0; let mut vgk1a_min = 9999.0; let mut vpk1a_max = -9999.0;
    let mut vgk1b_max = -9999.0; let mut vgk1b_min = 9999.0; let mut vpk1b_max = -9999.0;
    let mut vgk3b_max = -9999.0; let mut vgk3b_min = 9999.0; let mut vpk3b_max = -9999.0;
    let mut vgk4a_max = -9999.0; let mut vgk4a_min = 9999.0; let mut vpk4a_max = -9999.0;
    let mut vgk2a_max = -9999.0; let mut vgk2a_min = 9999.0; let mut vpk2a_max = -9999.0;
    let mut vgk2b_max = -9999.0; let mut vgk2b_min = 9999.0; let mut vpk2b_max = -9999.0;

    let mut input_max = -1.0; let mut input_min = 1.0;
    let mut out_max = -1.0; let mut out_min = 1.0;

    #[cfg(feature = "stats")] let now = std::time::Instant::now();

    for i in 0..num_samples {
        let t = i as f64 / sample_rate;
        let input = (2.0 * core::f64::consts::PI * 440.0 * t).sin() * 0.7;

        let out = p.process(input);

        if input > input_max { input_max = input }
        if input < input_min { input_min = input }
        if out > out_max { out_max = out }
        if out < out_min { out_min = out }

        let vgk1a = p.stage1.mna.x[9] - p.stage1.mna.x[11];
        let vpk1a = p.stage1.mna.x[10] - p.stage1.mna.x[11];
        if vgk1a > vgk1a_max { vgk1a_max = vgk1a }
        if vgk1a < vgk1a_min { vgk1a_min = vgk1a }
        if vpk1a > vpk1a_max { vpk1a_max = vpk1a }

        let vgk1b = p.stage1.mna.x[12] - p.stage1.mna.x[14];
        let vpk1b = p.stage1.mna.x[13] - p.stage1.mna.x[14];
        if vgk1b > vgk1b_max { vgk1b_max = vgk1b }
        if vgk1b < vgk1b_min { vgk1b_min = vgk1b }
        if vpk1b > vpk1b_max { vpk1b_max = vpk1b }

        let vgk3b = p.stage2.mna.x[10] - p.stage2.mna.x[12];
        let vpk3b = p.stage2.mna.x[11] - p.stage2.mna.x[12];
        if vgk3b > vgk3b_max { vgk3b_max = vgk3b }
        if vgk3b < vgk3b_min { vgk3b_min = vgk3b }
        if vpk3b > vpk3b_max { vpk3b_max = vpk3b }

        let vgk4a = p.stage2.mna.x[13] - p.stage2.mna.x[15];
        let vpk4a = p.stage2.mna.x[14] - p.stage2.mna.x[15];
        if vgk4a > vgk4a_max { vgk4a_max = vgk4a }
        if vgk4a < vgk4a_min { vgk4a_min = vgk4a }
        if vpk4a > vpk4a_max { vpk4a_max = vpk4a }

        let vgk2a = p.stage3.mna.x[11] - p.stage3.mna.x[12];
        let vpk2a = p.stage3.mna.x[10] - p.stage3.mna.x[12];
        if vgk2a > vgk2a_max { vgk2a_max = vgk2a }
        if vgk2a < vgk2a_min { vgk2a_min = vgk2a }
        if vpk2a > vpk2a_max { vpk2a_max = vpk2a }

        let vgk2b = p.stage3.mna.x[14] - p.stage3.mna.x[15];
        let vpk2b = p.stage3.mna.x[13] - p.stage3.mna.x[15];
        if vgk2b > vgk2b_max { vgk2b_max = vgk2b }
        if vgk2b < vgk2b_min { vgk2b_min = vgk2b }
        if vpk2b > vpk2b_max { vpk2b_max = vpk2b }

        let pct = (i as f64 / num_samples as f64) * 100.0;
        print!("\rprogress: {} {pct:.2} %", "#".repeat(pct as usize));
    }

    #[cfg(feature = "stats")]
    {
        let end = now.elapsed();

        p.print_stats(num_samples as f64);

        let time_per_sample = end.div_f64(num_samples as f64);

        println!(" > samples: {num_samples}");
        println!(" > time taken: {end:?}");
        println!(" > time per sample: {time_per_sample:?}");
        println!(" > time per cycle: {:.2?}\n", time_per_sample * sample_rate as u32);
    }

    println!("--- input-output ---");
    println!("input_min: {input_min}, input_max: {input_max}");
    println!("out_min: {out_min}, out_max: {out_max}");
    let table_1a = TriodeTable::new(TriodeModel::Rsd1, 256, 256, vgk1a_min, vgk1a_max, vpk1a_max);
    println!("--- v1a ---");
    println!("vgk1a_max: {vgk1a_max}");
    println!("vgk1a_min: {vgk1a_min}");
    println!("vpk1a_max: {vpk1a_max}");
    println!("{:?}", &table_1a.ip[32..40]);
    println!("{:?}", &table_1a.ig[32..40]);
    let table_1b = TriodeTable::new(TriodeModel::Rsd1, 256, 256, vgk1b_min, vgk1b_max, vpk1b_max);
    println!("--- v1b ---");
    println!("vgk1b_max: {vgk1b_max}");
    println!("vgk1b_min: {vgk1b_min}");
    println!("vpk1b_max: {vpk1b_max}");
    println!("{:?}", &table_1b.ip[32..40]);
    println!("{:?}", &table_1b.ig[32..40]);
    let table_3b = TriodeTable::new(TriodeModel::Rsd1, 256, 256, vgk3b_min, vgk3b_max, vpk3b_max);
    println!("--- v3b ---");
    println!("vgk3b_max: {vgk3b_max}");
    println!("vgk3b_min: {vgk3b_min}");
    println!("vpk3b_max: {vpk3b_max}");
    println!("{:?}", &table_3b.ip[32..40]);
    println!("{:?}", &table_3b.ig[32..40]);
    let table_4a = TriodeTable::new(TriodeModel::Rsd1, 256, 256, vgk4a_min, vgk4a_max, vpk4a_max);
    println!("--- v4a ---");
    println!("vgk4a_max: {vgk4a_max}");
    println!("vgk4a_min: {vgk4a_min}");
    println!("vpk4a_max: {vpk4a_max}");
    println!("{:?}", &table_4a.ip[32..40]);
    println!("{:?}", &table_4a.ig[32..40]);
    let table_2a = TriodeTable::new(TriodeModel::Rsd1, 256, 256, vgk2a_min, vgk2a_max, vpk2a_max);
    println!("--- v2a ---");
    println!("vgk2a_max: {vgk2a_max}");
    println!("vgk2a_min: {vgk2a_min}");
    println!("vpk2a_max: {vpk2a_max}");
    println!("{:?}", &table_2a.ip[32..40]);
    println!("{:?}", &table_2a.ig[32..40]);
    let table_2b = TriodeTable::new(TriodeModel::Rsd1, 256, 256, vgk2b_min, vgk2b_max, vpk2b_max);
    println!("--- v2b ---");
    println!("vgk2b_max: {vgk2b_max}");
    println!("vgk2b_min: {vgk2b_min}");
    println!("vpk2b_max: {vpk2b_max}");
    println!("{:?}", &table_2b.ip[32..40]);
    println!("{:?}", &table_2b.ig[32..40]);
}
