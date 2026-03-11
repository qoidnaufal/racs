#[derive(Default)]
pub struct State {
    pub x1: f64,
    pub x2: f64,
    pub y1: f64,
    pub y2: f64,
}

pub struct IIRBiquad {
    pub a1: f64,
    pub a2: f64,
    pub b0: f64,
    pub b1: f64,
    pub b2: f64,
    pub x1: f64,
    pub x2: f64,
    pub y1: f64,
    pub y2: f64,
}

impl IIRBiquad {
    pub const fn new() -> Self {
        Self {
            a1: 0.0,
            a2: 0.0,
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
        }
    }

    // Set coefficients for the transfer function:
    // H(z) = (b0 + b1*z^-1 + b2*z^-2) / (1 + a1*z^-1 + a2*z^-2)
    pub fn set_coefficients(
        &mut self,
        c_b0: f64,
        c_b1: f64,
        c_b2: f64,
        c_a0: f64,
        c_a1: f64,
        c_a2: f64
    ) {
        let a0_recip = c_a0.recip();
        self.b0 = c_b0 * a0_recip;
        self.b1 = c_b1 * a0_recip;
        self.b2 = c_b2 * a0_recip;
        self.a1 = c_a1 * a0_recip;
        self.a2 = c_a2 * a0_recip;
    }

    pub fn prime(&mut self, value: f64) {
        let dc_gain = (self.b0 + self.b1 + self.b2) / (1.0 + self.a1 + self.a2);
        self.x1 = value;
        self.x2 = value;
        self.y1 = value * dc_gain;
        self.y2 = value * dc_gain;
    }

    pub fn set_state(&mut self, state: State) {
        self.x1 = state.x1;
        self.y1 = state.y1;
        self.x2 = state.x2;
        self.y2 = state.y2;
    }

    pub const fn get_state(&self) -> State {
        State {
            x1: self.x1,
            x2: self.x2,
            y1: self.y1,
            y2: self.y2,
        }
    }

    pub fn process(&mut self, input: f64) -> f64 {
        let out = self.b0 * input
            + self.b1 * self.x1
            + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2;

        self.x2 = self.x1;
        self.x1 = input;
        self.y2 = self.y1;
        self.y1 = out;

        out
    }

    pub fn make_lpf(&mut self, sample_rate: f64, cutoff_freq: f64) {
        if cutoff_freq <= 0.0 { return }
        let k = (core::f64::consts::PI * cutoff_freq / sample_rate).tan();
        let norm = 1.0 / (1.0 + k);
        self.set_coefficients(k * norm, k * norm, 0.0, 1.0, (k - 1.0) * norm, 0.0);
    }

    pub fn make_hpf(&mut self, sample_rate: f64, cutoff_freq: f64) {
        if cutoff_freq <= 0.0 { return }
        let k = (core::f64::consts::PI * cutoff_freq / sample_rate).tan();
        let norm = 1.0 / (k + 1.0);
        self.set_coefficients(norm, -norm, 0.0, 1.0, (k - 1.0) * norm, 0.0);
    }
}
