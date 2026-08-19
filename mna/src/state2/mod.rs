use math::vector::VecF;

mod non_linear;
mod linear;

pub use non_linear::NonLinearState2;
pub use linear::LinearState2;

// ================================================================
// Circuit Wrapper
// ================================================================

pub struct Circuit2<T: MnaCircuit> {
    pub model: T,
    pub state: T::State
}

impl<T: MnaCircuit>Circuit2<T> {
    pub fn new(sample_rate: f64) -> Self {
        let mut state = T::State::new();
        let model = T::new(sample_rate);
        model.stamp_linear_components(&mut state);
        model.register_constant_state(&mut state);

        Self {
            model,
            state,
        }
    }

    pub fn set_dirty(&mut self) {
        self.state.set_dirty();
    }

    pub fn switch_is_toggled(&mut self) {
        self.state.switch_is_toggled();
    }

    pub fn set_sample_rate(&mut self, new: f64, old: f64) {
        self.model.update_sample_rate(new, old, &mut self.state);
    }

    pub fn process(&mut self, input: f64) -> f64 {
        self.state.reset_rhs();
        self.state.set_input(input);
        self.model.stamp_reactive_state(&mut self.state);
        self.model.process(&mut self.state)
    }
}

pub trait MnaState2 {
    fn new() -> Self;
    fn voltages(&self) -> &[f64];
    fn reset_rhs(&mut self);
    fn set_dirty(&mut self);
    fn switch_is_toggled(&mut self);
    fn set_input(&mut self, input: f64);

    #[cfg(feature = "stats")]
    fn reset_stats(&mut self);

    #[cfg(feature = "stats")]
    fn print_stats(&self, name: &str, num_samples: f64);
}

impl<const ELEM: usize, const NODES: usize, const SWITCHES: usize, const NUM_NL: usize>
MnaState2 for NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL> {
    fn new() -> Self {
        Self::init()
    }

    fn voltages(&self) -> &[f64] {
        self.x.as_slice()
    }

    fn reset_rhs(&mut self) {
        unsafe {
            core::ptr::copy_nonoverlapping(
                [0f64; NODES].as_ptr(),
                self.b.ptr_mut(0),
                NODES
            );
        }
    }

    fn set_dirty(&mut self) {
        self.is_dirty = true;
    }

    fn switch_is_toggled(&mut self) {
        self.is_dirty = true;
    }

    fn set_input(&mut self, input: f64) {
        self.b[NODES + SWITCHES] = input;
    }

    #[cfg(feature = "stats")]
    fn reset_stats(&mut self) {
        self.stats.reset_stats();
    }

    #[cfg(feature = "stats")]
    fn print_stats(&self, name: &str, num_samples: f64) {
        self.stats.print_stats(name, num_samples);
    }
}

impl<const NODES: usize, const EXTRA: usize, const SWITCHES: usize>
MnaState2 for LinearState2<NODES, EXTRA, SWITCHES> {
    fn new() -> Self {
        Self::init()
    }

    fn voltages(&self) -> &[f64] {
        self.x.as_slice()
    }

    fn reset_rhs(&mut self) {
        self.p = math::vecf!();
    }

    fn set_dirty(&mut self) {
        self.is_dirty = true;
    }

    fn switch_is_toggled(&mut self) {
        self.switch_is_toggled = true;
    }

    fn set_input(&mut self, input: f64) {
        self.q[SWITCHES] = input;
    }

    #[cfg(feature = "stats")]
    fn reset_stats(&mut self) {
        self.stats.reset_stats();
    }

    #[cfg(feature = "stats")]
    fn print_stats(&self, name: &str, num_samples: f64) {
        self.stats.print_stats(name, num_samples);
    }
}

// ================================================================
// Mna Circuit
// ================================================================

pub trait MnaCircuit {
    type State: MnaState2;

    fn new(sample_rate: f64) -> Self;
    fn update_sample_rate(&mut self, new: f64, old: f64, state: &mut Self::State);
    fn stamp_linear_components(&self, state: &mut Self::State);
    fn register_constant_state(&self, state: &mut Self::State);
    fn stamp_potentiometers(&self, state: &mut Self::State);
    fn update_switches(&self, state: &mut Self::State);
    fn stamp_reactive_state(&self, state: &mut Self::State);
    fn stamp_non_linear(&self, state: &mut Self::State);
    fn process(&mut self, state: &mut Self::State) -> f64;
}
