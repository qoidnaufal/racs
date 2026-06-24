pub(crate) mod non_linear;
pub(crate) mod linear;

pub use non_linear::NonLinearState;
pub use linear::LinearState;

use math::vector::VecF;

pub(crate) mod sealed {
    pub trait Sealed {}
}

pub trait MnaState: sealed::Sealed {
    fn new() -> Self;
    fn reset_rhs_vec(&mut self);
    fn set_dirty(&mut self);
}

impl<const NODES: usize, const ELEM: usize, const LEN: usize> sealed::Sealed
for LinearState<NODES, ELEM, LEN> {}

impl<const NODES: usize, const ELEM: usize, const LEN: usize> sealed::Sealed
for NonLinearState<NODES, ELEM, LEN> {}

impl<const NODES: usize, const ELEM: usize, const LEN: usize> MnaState
for LinearState<NODES, ELEM, LEN> {
    fn new() -> Self {
        Self::new()
    }

    fn reset_rhs_vec(&mut self) {
        self.b = math::vecf!();
    }

    fn set_dirty(&mut self) {
        self.is_dirty = true
    }
}

impl<const NODES: usize, const ELEM: usize, const LEN: usize> MnaState
for NonLinearState<NODES, ELEM, LEN> {
    fn new() -> Self {
        Self::new()
    }

    fn reset_rhs_vec(&mut self) {
        self.b_linear = math::vecf!();
    }

    fn set_dirty(&mut self) {
        self.is_dirty = true
    }
}
