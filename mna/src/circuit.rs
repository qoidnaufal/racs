use math::vector::VecF;
use math::matrix::Matrix;

#[macro_export]
/// wrap the circuit into [`Model`]
macro_rules! create_model {
    ($name:ident, $inner:ident, $ns:ident, $vs:ident) => {
        pub type $name = Model<$inner, $ns, { $ns + $vs }, { ($ns + $vs) * ($ns + $vs) }>;
    };
    ($name:ident, $inner:ident, $ns:literal, $vs:literal) => {
        pub type $name = Model<$inner, $ns, { $ns + $vs }, { ($ns + $vs) * ($ns + $vs) }>;
    };
}

pub trait MnaState {
    fn new() -> Self;
    fn set_dirty(&mut self);
}

// ================================================================
// Model
// ================================================================

/// ELEM => (NODES + Voltage Sources)
/// LEN => ELEM * ELEM
pub trait Circuit<const NODES: usize, const ELEM: usize, const LEN: usize> {
    type State: MnaState;

    const RESISTORS: Matrix<LEN, ELEM>;

    fn new(sample_rate: f64) -> Self;

    fn update_sample_rate(&mut self, new: f64, old: f64);

    /// stamp the circuit topology
    fn stamp_linear(&self, state: &mut Self::State);

    /// stamp the voltage input and reactive components (capacitor & inductor z-state)
    fn stamp_dynamic(&self, state: &mut Self::State, v_in: f64);

    /// stamp non linear contributions
    fn stamp_non_linear(&self, x: &VecF<ELEM>, state: &mut Self::State);

    /// process the sample
    fn process(&mut self, state: &mut Self::State, v_in: f64) -> f64;
}

// ================================================================
// Circuit
// ================================================================

/// ELEM => (NODES + Voltage Sources)
/// LEN => ELEM * ELEM
pub struct Model<T, const NODES: usize, const ELEM: usize, const LEN: usize>
where
    T: Circuit<NODES, ELEM, LEN>
{
    pub model: T,
    pub state: T::State,
}

impl<T, const NODES: usize, const ELEM: usize, const LEN: usize>
Model<T, NODES, ELEM, LEN>
where
    T: Circuit<NODES, ELEM, LEN>
{
    pub fn new(sample_rate: f64) -> Self {
        Self {
            model: T::new(sample_rate),
            state: T::State::new(),
        }
    }

    pub fn set_sample_rate(&mut self, new: f64, old: f64) {
        self.model.update_sample_rate(new, old);
    }

    pub fn set_dirty(&mut self) {
        self.state.set_dirty();
    }

    pub fn process(&mut self, input: f64) -> f64 {
        self.model.process(&mut self.state, input)
    }
}
