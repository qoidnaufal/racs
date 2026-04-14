use math::vector::VecF;

use crate::state::{MnaState, StampMode};

#[macro_export]
macro_rules! sub_circuit {
    ($name:ident, $inner:ident, $ns:ident, $vs:ident) => {
        pub type $name = ToneStack<$inner, $ns, $vs, { $ns + $vs }, { ($ns + $vs) * ($ns + $vs) }>;
    };
    ($name:ident, $inner:ident, $ns:literal, $vs:literal) => {
        pub type $name = ToneStack<$inner, $ns, $vs, { $ns + $vs }, { ($ns + $vs) * ($ns + $vs) }>;
    };
}

// ================================================================
// Block
// ================================================================

pub trait Block<const NS: usize, const VS: usize, const M: usize, const LEN: usize> {
    const INIT: Self;

    /// stamp only the linear components (eg: resistor, capacitor)
    fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>);

    /// stamp the cap-z-state & parasitic capacitance (always change)
    fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64);

    /// stamp the non-linear components (eg: triodes)
    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode);

    /// solve using Newton-Raphson method, and update the cap-z-state
    fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) -> f64;
}

// ================================================================
// ToneStack
// ================================================================

pub struct ToneStack<T, const NS: usize, const VS: usize, const M: usize, const LEN: usize> {
    pub block: T,
    pub mna: MnaState<NS, VS, M, LEN>,
    pub sample_rate: f64,
}

impl<T, const NS: usize, const VS: usize, const M: usize, const LEN: usize>
ToneStack<T, NS, VS, M, LEN>
where
    T: Block<NS, VS, M, LEN>
{
    pub const fn new() -> Self {
        Self {
            block: T::INIT,
            mna: MnaState::DEFAULT,
            sample_rate: 48e3,
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: f64, factor: f64) {
        self.sample_rate = sample_rate;
        self.mna.set_sample_rate(sample_rate * factor);
    }

    #[inline(always)]
    pub fn set_dirty(&mut self) {
        self.mna.is_dirty = true;
    }

    #[inline(always)]
    pub fn process(&mut self, input: f64) -> f64 {
        self.block.process(&mut self.mna, input)
    }
}
