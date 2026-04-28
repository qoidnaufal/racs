pub mod coupling;
pub mod post_eq;
pub mod post_eq_2;

pub(crate) const VE: f64 = 405.0;
pub(crate) const VC: f64 = 410.0;

#[inline(always)]
pub(crate) fn log_remap(val: f64) -> f64 {
    if val <= 0.5 {
        0.5 * (val * 2.0).powf(2.0)
    } else {
        0.5 + 0.5 * ((val - 0.5) * 2.0).powf(0.5)
    }
}

#[inline(always)]
pub const fn remap(val: f64) -> f64 {
    let x = 2.0 * val - 1.0;
    0.5 * (x * x * x + 1.0)
}
