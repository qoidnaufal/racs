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
