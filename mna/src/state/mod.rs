pub(crate) mod non_linear;
pub(crate) mod linear;

pub use non_linear::NonLinearState;
pub use linear::LinearState;

pub trait MnaState {
    fn new() -> Self;
    fn reset_rhs_vec(&mut self);
    fn set_dirty(&mut self);
}
