use math::vector::VecF;
use crate::state::{MnaState, StampMode};

#[macro_export]
macro_rules! tonestack {
    ($name:ident, $inner:ident, $ns:ident, $vs:ident, $s:ident) => {
        pub type $name = ToneStack<$inner, $ns, $s, { $ns + $vs + $s }, { ($ns + $vs + $s) * ($ns + $vs + $s) }>;
    };
    ($name:ident, $inner:ident, $ns:literal, $vs:literal, $s:literal) => {
        pub type $name = ToneStack<$inner, $ns, $s, { $ns + $vs + $s }, { ($ns + $vs + $s) * ($ns + $vs + $s) }>;
    };
}

// ================================================================
// Block
// ================================================================

/// ELEM => (NODES + Voltage Sources + SWITCHES)
/// LEN => ELEM * ELEM
pub trait Circuit<const NODES: usize, const SWITCHES: usize, const ELEM: usize, const LEN: usize> {
    const INIT: Self;

    fn stamp_linear(&self, mna: &mut MnaState<NODES, SWITCHES, ELEM, LEN>);
    fn stamp_dynamic(&self, mna: &mut MnaState<NODES, SWITCHES, ELEM, LEN>, v_in: f64);
    fn stamp_non_linear(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, SWITCHES, ELEM, LEN>, mode: StampMode);
    fn process(&mut self, mna: &mut MnaState<NODES, SWITCHES, ELEM, LEN>, v_in: f64) -> f64;
}

// ================================================================
// ToneStack
// ================================================================

/// ELEM => (NODES + Voltage Sources + SWITCHES)
/// LEN => ELEM * ELEM
pub struct ToneStack<T, const NODES: usize, const SWITCHES: usize, const ELEM: usize, const LEN: usize> {
    pub circuit: T,
    pub mna: MnaState<NODES, SWITCHES, ELEM, LEN>,
    pub bypassed: bool,
}

impl<T, const NODES: usize, const SWITCHES: usize, const ELEM: usize, const LEN: usize>
ToneStack<T, NODES, SWITCHES, ELEM, LEN>
where
    T: Circuit<NODES, SWITCHES, ELEM, LEN>
{
    pub const fn new() -> Self {
        Self {
            circuit: T::INIT,
            mna: MnaState::DEFAULT,
            bypassed: false,
        }
    }

    pub const fn with_sample_rate(sample_rate: f64) -> Self {
        Self {
            circuit: T::INIT,
            mna: MnaState::new(sample_rate),
            bypassed: false,
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: f64, factor: f64) {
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
    pub fn process(&mut self, input: f64) -> f64 {
        self.circuit.process(&mut self.mna, input)
    }
}
