pub mod v1a;
pub mod lead_channel;
pub mod v2b;
pub mod v2a;

use v1a::V1AStage;
use lead_channel::Lead;
use v2a::V2AStage;
use v2b::V2BStage;
use crate::post_eq::PostEq;

use components::triode::TriodeModel;

pub mod version1 {
    use mna::block::OversamplingMode;

    use super::*;
    
    pub struct Mark2CP {
        pub v1a: V1AStage,
        pub v1b: Lead,
        pub v2a: V2AStage,
        pub v2b: V2BStage,
        pub post_eq: PostEq,
        pub bypass_post_eq: bool,
        pub oversampling: usize,
    }

    impl Mark2CP {
        pub const fn new() -> Self {
            Self {
                v1a: V1AStage::new(),
                v1b: Lead::new(),
                v2b: V2BStage::new(),
                v2a: V2AStage::new(),
                post_eq: PostEq::new(),
                bypass_post_eq: false,
                oversampling: 1,
            }
        }

        pub fn set_oversampling(&mut self, mode: OversamplingMode, sample_rate: f64) {
            self.v1a.set_oversampling(mode, sample_rate);
            self.v1b.set_oversampling(mode, sample_rate);
            self.v2a.set_oversampling(mode, sample_rate);
            self.v2b.set_oversampling(mode, sample_rate);
            self.post_eq.set_oversampling(mode, sample_rate);
        }

        // pub fn set_sample_rate(&mut self, sample_rate: f64) {
        //     self.v1a.set_sample_rate(sample_rate);
        //     self.v1b.set_sample_rate(sample_rate);
        //     self.v2a.set_sample_rate(sample_rate);
        //     self.v2b.set_sample_rate(sample_rate);
        //     self.post_eq.set_sample_rate(sample_rate);
        // }

        pub fn set_triode_model(&mut self, model: TriodeModel) {
            self.v1a.block.triode_model = model;
            self.v1b.block.triode_model = model;
            self.v2a.block.triode_model = model;
            self.v2b.block.triode_model = model;
        }

        pub fn set_volume(&mut self, val: f64) {
            self.v1a.block.set_volume1(val);
            self.v1a.set_dirty();
        }

        pub fn set_treble(&mut self, val: f64) {
            self.v1a.block.set_treble(val);
            self.v1a.set_dirty();
        }

        pub fn set_mid(&mut self, val: f64) {
            self.v1a.block.set_middle(val);
            self.v1a.set_dirty();
        }

        pub fn set_bass(&mut self, val: f64) {
            self.v1a.block.set_bass(val);
            self.v1a.set_dirty();
        }

        pub fn set_gain(&mut self, val: f64) {
            self.v1b.block.set_gain(val);
            self.v1b.set_dirty();
        }

        pub fn set_master(&mut self, val: f64) {
            self.v2b.block.set_master(val);
            self.v2b.set_dirty();
        }

        pub fn set_80_hz(&mut self, val: f64) {
            self.post_eq.block.set_80_hz(val);
            self.post_eq.set_dirty();
        }

        pub fn set_240_hz(&mut self, val: f64) {
            self.post_eq.block.set_240_hz(val);
            self.post_eq.set_dirty();
        }

        pub fn set_750_hz(&mut self, val: f64) {
            self.post_eq.block.set_750_hz(val);
            self.post_eq.set_dirty();
        }

        pub fn set_2200_hz(&mut self, val: f64) {
            self.post_eq.block.set_2200_hz(val);
            self.post_eq.set_dirty();
        }

        pub fn set_6600_hz(&mut self, val: f64) {
            self.post_eq.block.set_6600_hz(val);
            self.post_eq.set_dirty();
        }

        pub fn process(&mut self, v_in: f64) -> f64 {
            // unsafe {
                let out_v1a = self.v1a.process(v_in);
                let out_v1b = self.v1b.process(out_v1a);
                let out_v2a = self.v2a.process(out_v1b);
                let out_v2b = self.v2b.process(out_v2a);

                if self.bypass_post_eq {
                    out_v2b
                } else {
                    self.post_eq.process(out_v2b)
                }
            // }
        }

        #[cfg(feature = "stats")]
        pub fn reset_stats(&mut self) {
            self.v1a.mna.reset_stats();
            self.v1b.mna.reset_stats();
            self.v2a.mna.reset_stats();
            self.v2b.mna.reset_stats();
            self.post_eq.mna.reset_stats();
        }

        #[cfg(feature = "stats")]
        pub fn print_stats(&self) {
            self.v1a.mna.print_stats("v1a");
            self.v1b.mna.print_stats("lead");
            self.v2a.mna.print_stats("v2a");
            self.v2b.mna.print_stats("v2b");
            if !self.bypass_post_eq {
                self.post_eq.mna.print_stats("post-eq");
            }
        }
    }
}
