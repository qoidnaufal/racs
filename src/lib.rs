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

    pub fn set_sample_rate(&mut self, sample_rate: f64) {
        self.v1a.set_sample_rate(sample_rate);
        self.v1b.set_sample_rate(sample_rate);
        self.v2b.set_sample_rate(sample_rate);
        self.v2a.set_sample_rate(sample_rate);
    }

    pub fn set_volume(&mut self, val: f64) {
        self.v1a.tone_stack.set_volume1(val);
        self.v1a.set_dirty();
    }

    pub fn set_treble(&mut self, val: f64) {
        self.v1a.tone_stack.set_treble(val);
        self.v1a.set_dirty();
    }

    pub fn set_mid(&mut self, val: f64) {
        self.v1a.tone_stack.set_middle(val);
        self.v1a.set_dirty();
    }

    pub fn set_bass(&mut self, val: f64) {
        self.v1a.tone_stack.set_bass(val);
        self.v1a.set_dirty();
    }

    pub fn set_gain(&mut self, val: f64) {
        self.v1b.tone_stack.set_gain(val);
        self.v1b.set_dirty();
    }

    pub fn set_master(&mut self, val: f64) {
        self.v2a.tone_stack.set_master(val);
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
