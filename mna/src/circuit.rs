use math::vector::VecF;
use math::matrix::Matrix;
use crate::state::MnaState;

#[macro_export]
/// wrap the circuit into [`ToneStack`]
macro_rules! tonestack {
    ($name:ident, $inner:ident, $ns:ident, $vs:ident) => {
        pub type $name = Circuit<$inner, $ns, { $ns + $vs }, { ($ns + $vs) * ($ns + $vs) }>;
    };
    ($name:ident, $inner:ident, $ns:literal, $vs:literal) => {
        pub type $name = Circuit<$inner, $ns, { $ns + $vs }, { ($ns + $vs) * ($ns + $vs) }>;
    };
}

// ================================================================
// Model
// ================================================================

/// ELEM => (NODES + Voltage Sources)
/// LEN => ELEM * ELEM
pub trait Model<const NODES: usize, const ELEM: usize, const LEN: usize> {
    // const INIT: Self;
    const RESISTORS: Matrix<LEN, ELEM>;

    fn new(sample_rate: f64) -> Self;

    fn update_sample_rate(&mut self, new: f64, old: f64);

    /// stamp the circuit topology
    fn stamp_linear(&self, mna: &mut MnaState<NODES, ELEM, LEN>);

    /// stamp the voltage input and reactive components (capacitor & inductor z-state)
    fn stamp_dynamic(&self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64);

    /// stamp non linear contributions, and update the remaining non-factorized nodes
    fn stamp_non_linear(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>);

    /// process the sample
    fn process(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) -> f64;
}

// ================================================================
// ToneStack
// ================================================================

/// ELEM => (NODES + Voltage Sources)
/// LEN => ELEM * ELEM
pub struct Circuit<T, const NODES: usize, const ELEM: usize, const LEN: usize> {
    pub model: T,
    pub mna: MnaState<NODES, ELEM, LEN>,
}

impl<T, const NODES: usize, const ELEM: usize, const LEN: usize>
Circuit<T, NODES, ELEM, LEN>
where
    T: Model<NODES, ELEM, LEN>
{
    pub fn new(sample_rate: f64, oversampling: f64) -> Self {
        let mna = MnaState::new(sample_rate, oversampling);
        let model = T::new(mna.sample_rate);
        Self {
            model,
            mna,
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: f64, oversampling: f64) {
        let old = self.mna.sample_rate;
        self.mna.set_sample_rate(sample_rate, oversampling);
        self.model.update_sample_rate(self.mna.sample_rate, old);
    }

    pub fn set_dirty(&mut self) {
        self.mna.is_dirty = true;
    }

    pub fn process(&mut self, input: f64) -> f64 {
        self.model.process(&mut self.mna, input)
    }
}
