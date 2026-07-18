pub mod stage1;
pub mod stage2;
pub mod stage2b;
pub mod stage3;
pub mod post_eq;
pub mod post_eq_2;
pub mod post_eq_3;

pub mod preamp;
pub mod preamp2;
pub mod power_amp;

pub const VA: f64 = 448.0;
pub const VB: f64 = 445.0;

// pub const VC: f64 = 397.0;
// pub const VE: f64 = VC - 5.0;

pub const VC: f64 = 67.0;
pub const VE: f64 = VC - 5.0;

pub const VCC: f64 = 42.0;
pub(crate) const VCC_SCALE: f64 = 1.0 / (VCC / 2.0);
