use math::vector::VecF;

use crate::state::{MnaState, StampMode};
use crate::Sample;

#[macro_export]
macro_rules! tonestack {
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

pub trait Circuit<const NS: usize, const VS: usize, const M: usize, const LEN: usize> {
    const INIT: Self;

    fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>);
    fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: Sample);
    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode);
    fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: Sample) -> Sample;
}

// ================================================================
// ToneStack
// ================================================================

pub struct ToneStack<T, const NS: usize, const VS: usize, const M: usize, const LEN: usize> {
    pub circuit: T,
    pub mna: MnaState<NS, VS, M, LEN>,
    pub bypassed: bool,
}

impl<T, const NS: usize, const VS: usize, const M: usize, const LEN: usize>
ToneStack<T, NS, VS, M, LEN>
where
    T: Circuit<NS, VS, M, LEN>
{
    pub const fn new() -> Self {
        Self {
            circuit: T::INIT,
            mna: MnaState::DEFAULT,
            bypassed: false,
        }
    }

    pub const fn with_sample_rate(sample_rate: Sample) -> Self {
        Self {
            circuit: T::INIT,
            mna: MnaState::new(sample_rate),
            bypassed: false,
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: Sample, factor: Sample) {
        self.mna.set_sample_rate(sample_rate * factor);
    }

    #[inline(always)]
    pub fn set_dirty(&mut self) {
        self.mna.is_dirty = true;
    }

    pub fn set_bypassed(&mut self, bypass: bool) {
        self.bypassed = bypass
    }

    #[inline(always)]
    pub fn process(&mut self, input: Sample) -> Sample {
        self.circuit.process(&mut self.mna, input)
    }
}
