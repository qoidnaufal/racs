use crate::state::MnaState;

pub trait Mna {
    type State: MnaState;

    fn new(sample_rate: f64) -> Self;

    fn update_sample_rate(&mut self, new: f64, old: f64);

    /// stamp only the resistors
    fn stamp_resistors(&self, state: &mut Self::State);

    /// stamp the remaining linear & reactive components
    fn stamp_linear(&self, state: &mut Self::State);

    /// stamp the voltage input and the state of reactive components (capacitor & inductor z-state)
    fn stamp_reactive_state(&self, state: &mut Self::State);

    /// stamp non linear components
    fn stamp_non_linear(&self, state: &mut Self::State);

    fn set_input(&self, state: &mut Self::State, input: f64);

    /// process the sample, and update reactive components
    fn process(&mut self, state: &mut Self::State) -> f64;
}

// ================================================================
// Circuit
// ================================================================

pub struct Circuit<T: Mna> {
    pub model: T,
    pub state: Box<T::State>,
}

impl<T: Mna> Circuit<T> {
    pub fn new(sample_rate: f64) -> Self {
        let model = T::new(sample_rate);
        let mut state = Box::new(T::State::new());
        model.stamp_resistors(&mut state);
        Self {
            model,
            state,
        }
    }

    pub fn set_sample_rate(&mut self, new: f64, old: f64) {
        self.model.update_sample_rate(new, old);
    }

    pub fn set_dirty(&mut self) {
        self.state.set_dirty();
    }

    pub fn process(&mut self, input: f64) -> f64 {
        self.state.reset_rhs_vec();
        self.model.stamp_reactive_state(&mut self.state);
        self.model.set_input(&mut self.state, input);
        self.model.process(&mut self.state)
    }
}
