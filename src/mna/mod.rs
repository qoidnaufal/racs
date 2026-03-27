pub(crate) mod tonestack;
pub(crate) mod state;

pub mod v1a;
pub mod channel;
pub mod v2b;
pub mod v2a;
pub mod eq_section;

pub mod stage1;
pub mod stage2;
pub mod stage3;

use v1a::V1AStage;
use channel::ChannelStage;
use v2b::V2BStage;
use v2a::V2AStage;
use eq_section::PostEq;

use crate::TriodeModel;

pub mod version1 {
    use super::*;
    
    pub struct Mark2CP {
        pub v1a: V1AStage,
        pub v1b: ChannelStage,
        pub v2b: V2BStage,
        pub v2a: V2AStage,
        pub post_eq: PostEq,
        pub bypass_post_eq: bool,
    }

    impl Mark2CP {
        pub const fn new() -> Self {
            Self {
                v1a: V1AStage::new(),
                v1b: ChannelStage::new(),
                v2b: V2BStage::new(),
                v2a: V2AStage::new(),
                post_eq: PostEq::new(),
                bypass_post_eq: false,
            }
        }

        pub fn set_sample_rate(&mut self, sample_rate: f64) {
            self.v1a.set_sample_rate(sample_rate);
            self.v1b.set_sample_rate(sample_rate);
            self.v2b.set_sample_rate(sample_rate);
            self.v2a.set_sample_rate(sample_rate);
            self.post_eq.set_sample_rate(sample_rate);
        }

        pub fn set_triode_model(&mut self, model: TriodeModel) {
            self.v1a.block.triode_model = model;
            self.v1b.block.triode_model = model;
            self.v2b.block.triode_model = model;
            self.v2a.block.triode_model = model;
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
            self.v2a.block.set_master(val);
            self.v2a.set_dirty();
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
            let out_v1a = self.v1a.process(v_in);
            let out_v1b = self.v1b.process(out_v1a);
            let out_v2b = self.v2b.process(out_v1b);
            let out_v2a = self.v2a.process(out_v2b);

            if self.bypass_post_eq {
                out_v2a
            } else {
                self.post_eq.process(out_v2a)
            }
        }

        #[cfg(feature = "stats")]
        pub fn reset_stats(&mut self) {
            self.v1a.mna.reset_stats();
            self.v1b.mna.reset_stats();
            self.v2b.mna.reset_stats();
            self.v2a.mna.reset_stats();
            self.post_eq.mna.reset_stats();
        }

        #[cfg(feature = "stats")]
        pub fn print_stats(&self) {
            self.v1a.mna.print_stats("v1a");
            self.v1b.mna.print_stats("lead-and-mixer");
            self.v2b.mna.print_stats("v2b");
            self.v2a.mna.print_stats("v2a");
            if !self.bypass_post_eq {
                self.post_eq.mna.print_stats("post-eq");
            }
        }
    }
}

pub mod version2 {
    use super::*;

    pub struct Mark2CP {
        pub v1a: stage1::v1a::V1AStage,
        pub pre_eq: stage1::pre_gain_eq::PreGainEq,
        pub v1b: stage1::v1b::V1BStage,

        pub rhythm: stage2::rhythm::RhythmChannel,
        pub v3b: stage2::v3b::V3BStage,
        pub v4a: stage2::v4a::V4AStage,

        pub mixer: stage3::v2a::MixerStage,
        pub v2b: stage3::v2b::V2BStage,
        pub post_eq: eq_section::PostEq,

        pub bass_shift: bool,
        pub treble_shift: bool,
        pub bright: bool,

        pub lead_channel: bool,
        pub bright_lead: bool,
        pub lead_master: bool,
        pub deep: bool,
    }

    impl Mark2CP {
        pub const fn new() -> Self {
            Self {
                v1a: stage1::v1a::V1AStage::new(),
                pre_eq: stage1::pre_gain_eq::PreGainEq::new(),
                v1b: stage1::v1b::V1BStage::new(),
                rhythm: stage2::rhythm::RhythmChannel::new(),
                v3b: stage2::v3b::V3BStage::new(),
                v4a: stage2::v4a::V4AStage::new(),
                mixer: stage3::v2a::MixerStage::new(),
                v2b: stage3::v2b::V2BStage::new(),
                post_eq: eq_section::PostEq::new(),
                bass_shift: false,
                treble_shift: true,
                bright: true,
                lead_channel: true,
                bright_lead: true,
                lead_master: false,
                deep: true,
            }
        }

        pub fn set_sample_rate(&mut self, sample_rate: f64) {
            self.v1a.set_sample_rate(sample_rate);
            self.pre_eq.set_sample_rate(sample_rate);
            self.v1b.set_sample_rate(sample_rate);
            self.rhythm.set_sample_rate(sample_rate);
            self.v3b.set_sample_rate(sample_rate);
            self.v4a.set_sample_rate(sample_rate);
            self.mixer.set_sample_rate(sample_rate);
            self.v2b.set_sample_rate(sample_rate);
        }

        pub fn set_volume(&mut self, val: f64) {
            self.pre_eq.block.set_volume1(val);
            self.pre_eq.set_dirty();
        }

        pub fn set_treble(&mut self, val: f64) {
            self.pre_eq.block.set_treble(val);
            self.pre_eq.set_dirty();
        }

        pub fn set_bass(&mut self, val: f64) {
            self.pre_eq.block.set_bass(val);
            self.pre_eq.set_dirty();
        }

        pub fn set_mid(&mut self, val: f64) {
            self.pre_eq.block.set_middle(val);
            self.pre_eq.set_dirty();
        }

        pub fn set_gain(&mut self, val: f64) {
            self.v3b.block.set_gain(val);
            self.v3b.set_dirty();
        }

        pub fn set_lead_master(&mut self, val: f64) {
            self.mixer.block.lead_master(val);
            if self.lead_master {
                self.mixer.set_dirty();
            }
        }

        pub fn set_master(&mut self, val: f64) {
            self.v2b.block.set_master(val);
            self.v2b.set_dirty();
        }

        pub fn pull_lead_master(&mut self, active: bool) {
            if self.lead_master == active { return }
            self.lead_master = active;
            self.mixer.block.pull_lead_master(active);
            self.mixer.set_dirty();
        }

        pub fn bass_shift(&mut self, active: bool) {
            if self.bass_shift == active { return }
            self.bass_shift = active;
            self.v1a.block.bass_shift(active);
            self.v1a.set_dirty();
        }

        pub fn treble_shift(&mut self, active: bool) {
            if self.treble_shift == active { return }
            self.treble_shift = active;
            self.pre_eq.block.trebble_shift(active);
            self.pre_eq.set_dirty();
        }

        pub fn rhythm_bright(&mut self, active: bool) {
            if self.treble_shift == active { return }
            self.treble_shift = active;
            self.pre_eq.block.trebble_shift(active);
            self.pre_eq.set_dirty();
        }

        pub fn lead_bright(&mut self, active: bool) {
            if self.bright_lead == active { return }
            self.bright_lead = active;
            self.v4a.block.bright_lead(active);
            self.v4a.set_dirty();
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

        pub fn process(&mut self, input: f64) -> f64 {
            let input = self.v1a.process(input);
            let input = self.pre_eq.process(input);
            let v1b_out = self.v1b.process(input);
            let mix0 = self.rhythm.process(v1b_out);
            let input = self.v3b.process(v1b_out);
            let mix1 = self.v4a.process(input);
            let input = self.mixer.process(mix0 + mix1);
            let output = self.v2b.process(input);
            // let output = self.post_eq.process(output);
            output
        }

        #[cfg(feature = "stats")]
        pub fn reset_stats(&mut self) {
            self.v1a.mna.reset_stats();
            self.pre_eq.mna.reset_stats();
            self.v1b.mna.reset_stats();
            self.rhythm.mna.reset_stats();
            self.v3b.mna.reset_stats();
            self.v4a.mna.reset_stats();
            self.mixer.mna.reset_stats();
            self.v2b.mna.reset_stats();
            // self.post_eq.mna.reset_stats();
        }

        #[cfg(feature = "stats")]
        pub fn print_stats(&self) {
            self.v1a.mna.print_stats("v1a");
            self.pre_eq.mna.print_stats("pre-gain-eq");
            self.v1b.mna.print_stats("v1b");
            self.rhythm.mna.print_stats("rhythm");
            self.v3b.mna.print_stats("v3b");
            self.v4a.mna.print_stats("v4a");
            self.mixer.mna.print_stats("v2a");
            self.v2b.mna.print_stats("v2b");
            // self.post_eq.mna.print_stats("post-gain-eq");
        }
    }
}
