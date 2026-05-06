use math::vector::VecF;
use crate::state::MnaState;

#[macro_export]
/// wrap the circuit into [`ToneStack`]
macro_rules! tonestack {
    ($name:ident, $inner:ident, $ns:ident, $vs:ident) => {
        pub type $name = ToneStack<$inner, $ns, { $ns + $vs }, { ($ns + $vs) * ($ns + $vs) }>;
    };
    ($name:ident, $inner:ident, $ns:literal, $vs:literal) => {
        pub type $name = ToneStack<$inner, $ns, { $ns + $vs }, { ($ns + $vs) * ($ns + $vs) }>;
    };
}

// ================================================================
// Circuit
// ================================================================

/// ELEM => (NODES + Voltage Sources)
/// LEN => ELEM * ELEM
pub trait Circuit<const NODES: usize, const ELEM: usize, const LEN: usize> {
    const INIT: Self;

    /// stamp the circuit topology
    fn stamp_linear(&self, mna: &mut MnaState<NODES, ELEM, LEN>);

    /// stamp the voltage input and capacitor & inductor z-state
    fn stamp_dynamic(&self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64);

    /// only stamp the current sources from non-linear components
    fn stamp_non_linear_b(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>);

    /// stamp the current sources and conductances from non-linear components
    /// this is used in backtracking line search
    fn stamp_non_linear_ab(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>);

    /// stamp non linear current & conductances, and update the remaining non-factorized lu
    fn stamp_non_linear_with_lu(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>);

    /// choose between [`MnaState::solve`] or [`MnaState::solve_newton_raphson`]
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
        }
    }

    pub const fn with_sample_rate(sample_rate: f64, oversampling: f64) -> Self {
        Self {
            circuit: T::INIT,
            mna: MnaState::new(sample_rate, oversampling),
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: f64, oversampling: f64) {
        self.mna.set_sample_rate(sample_rate, oversampling);
    }

    #[inline(always)]
    pub fn set_dirty(&mut self) {
        self.mna.is_dirty = true;
    }

    #[inline(always)]
    pub fn process(&mut self, input: f64) -> f64 {
        self.circuit.process(&mut self.mna, input)
    }
}
