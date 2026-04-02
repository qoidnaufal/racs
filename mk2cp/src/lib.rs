pub mod stage1;
pub mod stage2;
pub mod stage3;
pub mod post_eq;
pub mod pre_amp;

pub mod version1;
pub mod version3;

pub mod wdf;

pub use mna::block::OversamplingMode;

pub(crate) const VE: f64 = 405.0;
pub(crate) const VC: f64 = 410.0;
