pub mod mna;
// pub mod matrix;
mod macros;
pub mod triode;
pub mod unit;
pub mod vector;
pub mod v1a;
pub mod matrix;
pub mod tonestack;

use crate::tonestack::ToneStack;
use crate::v1a::V1AStage;

pub const GND: usize = usize::MAX;

pub struct PreAmp {
    // size: 1736
    pub v1a: V1AStage,
}

impl PreAmp {
    pub fn new() -> Self {
        Self {
            v1a: ToneStack::new(),
        }
    }

    pub fn prepare(&mut self, sample_rate: f64) {
        self.v1a.prepare(sample_rate);
    }

    pub fn process(&mut self, v_in: f64) {
        self.v1a.process(v_in);
    }
}

#[cfg(test)]
mod preamp_test {
    use super::*;

    #[test]
    fn mk2c() {
        let mut p = PreAmp::new();
        p.prepare(48e3);
        println!(" --- Initializing: {} => {} ---", std::any::type_name_of_val(&p.v1a), size_of_val(&p.v1a));
        let now = std::time::Instant::now();
        (-50..=50).map(|v| v as f64 * 0.1).for_each(|v_in| p.process(v_in));
        let end = now.elapsed();
        println!(" --- Finished in {:?} ---", end);
        println!("{:?}", p.v1a.mna.x);
        println!("{:?}", p.v1a.mna.a);
    }
}
