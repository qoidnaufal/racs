use math::vector::VecF;
use crate::state::{MnaState, StampMode};

#[macro_export]
macro_rules! tonestack {
    ($name:ident, $inner:ident, $ns:ident, $vs:ident) => {
        pub type $name = ToneStack<$inner, $ns, { $ns + $vs }, { ($ns + $vs) * ($ns + $vs) }>;
    };
    ($name:ident, $inner:ident, $ns:literal, $vs:literal) => {
        pub type $name = ToneStack<$inner, $ns, { $ns + $vs }, { ($ns + $vs) * ($ns + $vs) }>;
    };
}

// ================================================================
// Block
// ================================================================

/// ELEM => (NODES + Voltage Sources)
/// LEN => ELEM * ELEM
pub trait Circuit<const NODES: usize, const ELEM: usize, const LEN: usize> {
    const INIT: Self;

    fn stamp_linear(&self, mna: &mut MnaState<NODES, ELEM, LEN>);
    fn stamp_dynamic(&self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64);
    fn stamp_non_linear(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>, mode: StampMode);
    fn process(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) -> f64;
}

// ================================================================
// ToneStack
// ================================================================

/// ELEM => (NODES + Voltage Sources)
/// LEN => ELEM * ELEM
pub struct ToneStack<T, const NODES: usize, const ELEM: usize, const LEN: usize> {
    pub circuit: T,
    pub mna: MnaState<NODES, ELEM, LEN>,
    pub is_bypassed: bool,
}

impl<T, const NODES: usize, const ELEM: usize, const LEN: usize>
ToneStack<T, NODES, ELEM, LEN>
where
    T: Circuit<NODES, ELEM, LEN>
{
    pub const fn new() -> Self {
        Self {
            circuit: T::INIT,
            mna: MnaState::DEFAULT,
            is_bypassed: false,
        }
    }

    pub const fn with_sample_rate(sample_rate: f64) -> Self {
        Self {
            circuit: T::INIT,
            mna: MnaState::new(sample_rate),
            is_bypassed: false,
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: f64, factor: f64) {
        self.mna.set_sample_rate(sample_rate * factor);
    }

    pub fn pre_process(&mut self) {
        self.circuit.stamp_linear(&mut self.mna);
        self.mna.factorize();
    }

    #[inline(always)]
    pub fn set_dirty(&mut self) {
        self.mna.is_dirty = true;
    }

    pub fn set_bypassed(&mut self, active: bool) {
        self.is_bypassed = !active
    }

    #[inline(always)]
    pub fn process(&mut self, input: f64) -> f64 {
        if self.is_bypassed { return input }
        self.circuit.process(&mut self.mna, input)
    }
}
