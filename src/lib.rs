pub mod mna;
mod macros;
pub mod triode;
pub mod vector;
pub mod matrix;
pub mod tonestack;
pub mod wav;

pub mod v1a;
pub mod v1b;
pub mod v2b;
pub mod v2a;

pub use wav::process_wav_file;

use crate::v1a::V1AStage;
use crate::v1b::V1BStage;
use crate::v2b::V2BStage;
use crate::v2a::V2AStage;

pub const GND: usize = usize::MAX;

pub struct Mark2CP {
    pub v1a: V1AStage,
    pub v1b: V1BStage,
    pub v2b: V2BStage,
    pub v2a: V2AStage,
}

impl Mark2CP {
    pub const fn new() -> Self {
        Self {
            v1a: V1AStage::new(),
            v1b: V1BStage::new(),
            v2b: V2BStage::new(),
            v2a: V2AStage::new(),
        }
    }

    pub fn prepare(&mut self, sample_rate: f64) {
        self.v1a.prepare(sample_rate);
        self.v1b.prepare(sample_rate);
        self.v2b.prepare(sample_rate);
        self.v2a.prepare(sample_rate);
    }

    pub fn set_volume(&mut self, val: f64) {
        self.v1a.sub_circuit.set_volume1(val);
        self.v1a.set_dirty();
    }

    pub fn set_treble(&mut self, val: f64) {
        self.v1a.sub_circuit.set_treble(val);
        self.v1a.set_dirty();
    }

    pub fn set_mid(&mut self, val: f64) {
        self.v1a.sub_circuit.set_middle(val);
        self.v1a.set_dirty();
    }

    pub fn set_bass(&mut self, val: f64) {
        self.v1a.sub_circuit.set_bass(val);
        self.v1a.set_dirty();
    }

    pub fn set_gain(&mut self, val: f64) {
        self.v1b.sub_circuit.set_gain(val);
        self.v1b.set_dirty();
    }

    pub fn set_master(&mut self, val: f64) {
        self.v2a.sub_circuit.set_master(val);
        self.v2a.set_dirty();
    }

    pub fn process(&mut self, v_in: f64) -> f64 {
        let out_v1a = self.v1a.process(v_in);
        let out_v1b = self.v1b.process(out_v1a);
        let out_v2b = self.v2b.process(out_v1b);
        let out_v2a = self.v2a.process(out_v2b);

        out_v2a
    }

    pub fn reset_stats(&mut self) {
        self.v1a.mna.reset_stats();
        self.v1b.mna.reset_stats();
        self.v2b.mna.reset_stats();
        self.v2a.mna.reset_stats();
    }

    pub fn print_stats(&self) {
        self.v1a.mna.print_stats("v1a");
        self.v1b.mna.print_stats("v1b");
        self.v2b.mna.print_stats("v2b");
        self.v2a.mna.print_stats("v2a");
    }
}

#[cfg(test)]
mod preamp_test {
    use super::*;

    #[test]
    fn mk2c() {
        let sample_rate = 48e3f64;
        let mut p = Mark2CP::new();
        p.prepare(sample_rate);
        p.set_volume(10.);
        p.set_bass(2.5);
        p.set_mid(6.);
        p.set_treble(6.);
        p.set_gain(7.);

        println!(" --- Initializing: {} => {} ---", std::any::type_name_of_val(&p), size_of_val(&p));
        let n_sample = 128;
        println!(" --- Running {n_sample} samples ---");

        let now = std::time::Instant::now();
        for _ in 0..n_sample { p.process(3.0); }
        let end = now.elapsed();

        println!(" --- Finished in {:?} ---", end);
        println!();
        p.v1a.mna.print_stats("v1a");
        p.v1b.mna.print_stats("v1b");
    }
}

#[cfg(test)]
mod v1a_test {
    use super::*;

    #[test]
    fn v1a() {
        let mut v1a = V1AStage::new();
        v1a.prepare(48e3);
        let now = std::time::Instant::now();
        let mut min = 1.0; let mut max = -1.0;
        match crate::wav::test_wav_file(
            "./assets/input4.wav", |v_in, pct| {
                let out = v1a.process(v_in);
                if out > max { max = out }
                if out < min { min = out }
                print!("\rprogress: {} {pct:.2} %", "#".repeat(pct as usize));
            }
        ) {
            Ok(_) => {
                let end = now.elapsed();
                println!("\n--- FINISHED");
                v1a.mna.print_stats("v1a");
                println!("vmin: {min} vmax: {max}");
                println!("time taken: {end:?}");
                println!("time per sample: {:?}", end.div_f64(v1a.mna.m_samples as f64))
            },
            Err(err) => {
                println!("\n--- ERROR ENCOUTERED : {err:?}");
            },
        }
    }
}
