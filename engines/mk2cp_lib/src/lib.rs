pub mod coupling;
pub mod post_eq;
pub mod post_eq_2;

pub(crate) const VE: f64 = 405.0;
pub(crate) const VC: f64 = 410.0;

#[inline(always)]
pub fn remap(val: f64) -> f64 {
    let val = 2.0 * val - 1.0;
    let factor: f64 = 0.2;
    let val = val.signum() * ((factor.powf(val.abs()) - 1.0) / (factor - 1.0));
    0.5 * (val + 1.0)
}
