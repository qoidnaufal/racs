// ================================================================
// Envelope
// ================================================================

pub struct Envelope {
    envelope: f64,
    attack: f64,
    release: f64,
}

fn coeff_from_ms(t: f64, sample_rate: f64) -> f64 {
    1.0 - (-1.0 / sample_rate * t * 1e-3).exp()
}

impl Envelope {
    pub fn from_ms(attack: f64, release: f64, sample_rate: f64) -> Self {
        Self {
            envelope: 0.0,
            attack: coeff_from_ms(attack, sample_rate),
            release: coeff_from_ms(release, sample_rate)
        }
    }

    pub fn process(&mut self, input: f64) -> f64 {
        let abs = input.abs();
        let factor = if abs > self.envelope { self.attack } else { self.release };
        self.envelope = factor.mul_add(self.envelope, (1.0 - factor) * abs);

        self.envelope
    }

    pub fn reset(&mut self) {
        self.envelope = 0.0;
    }
}

// ================================================================
// High Pass
// ================================================================

pub struct HiPass {
    x_prev: f64,
    y_prev: f64,
    coeff: f64,
}

impl HiPass {
    pub fn new(cutoff: f64, sample_rate: f64) -> Self {
        use core::f64::consts::PI;
        Self {
            x_prev: 0.0,
            y_prev: 0.0,
            coeff: (-2.0 * PI * cutoff / sample_rate).exp(),
        }
    }

    pub fn process(&mut self, input: f64) -> f64 {
        let output = self.coeff.mul_add(self.y_prev, input - self.x_prev);
        self.x_prev = input;
        self.y_prev = output;
        output
    }
}

// ================================================================
// Sag Simulator
// ================================================================

pub struct SagSimulator {
    sag: f64,
    envelope: Envelope,
    dc_blocker: HiPass,
}

impl SagSimulator {
    /// sag: 0-1
    /// cut_off: freq to cut-off
    pub fn new(sag: f64, cut_off: f64, sample_rate: f64) -> Self {
        let sag = sag.clamp(0.0, 1.0);
        Self {
            sag,
            envelope: Envelope::from_ms(15.0, 150.0, sample_rate),
            dc_blocker: HiPass::new(cut_off, sample_rate),
        }
    }

    pub fn process(&mut self, input: f64) -> f64 {
        // input * gain.mul_add(3.0, 1.0);
        let input = input * 4.0;
        let input_sq = input * input;
        let filter_output = self.envelope.process(input);

        if filter_output.abs() < 1e-20 {
            self.envelope.reset();
        }

        let ceiling = (self.sag * filter_output)
            .mul_add(-0.5, 1.0)
            .max(0.1);

        let x = input * input_sq / 0.1f64.mul_add(0.1, input_sq);
        let clipped = (x / ceiling).tanh() * ceiling;
        self.dc_blocker.process(clipped)
    }
}

// ================================================================
// FIR
// ================================================================

pub struct FIRFilter {
    coeffs: Box<[f64]>,
    buffer: Box<[f64]>,
    pos: usize,
}

impl FIRFilter {
    pub fn new(coeffs: Vec<f64>) -> Self {
        let len = coeffs.len();
        Self {
            coeffs: coeffs.into_boxed_slice(),
            buffer: vec![0f64; len].into_boxed_slice(),
            pos: 0,
        }
    }

    pub fn process(&mut self, input: f64) -> f64 {
        self.buffer[self.pos] = input;
        let mut output = 0f64;
        let len = self.buffer.len();

        for i in 0..len {
            let idx = (self.pos + len - i) % len;
            output += self.buffer[idx] * self.coeffs[idx];
        }

        self.pos = (self.pos + 1) % len;
        output
    }
}
