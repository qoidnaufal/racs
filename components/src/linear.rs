// ================================================================
// Resistor
// ================================================================

#[derive(Debug)]
pub struct Resistor {
    pub g: f64,
}

impl Resistor {
    /// pass the impedance (Ohm) value
    pub const fn new(r: f64) -> Self {
        Self { g: r.recip() }
    }
}

// ================================================================
// Variable Resistor
// ================================================================

#[derive(Debug)]
pub struct VariResistor {
    pub g: f64,
}

impl VariResistor {
    pub const fn new(r: f64, scale: f64) -> Self {
        Self { g: (r * scale).max(1e-3).recip() }
    }

    pub fn update(&mut self, r: f64, scale: f64) {
        self.g = (r * scale).max(1e-3).recip()
    }
}

// ================================================================
// Potentiometer
// ================================================================

#[derive(Debug)]
pub struct Potentiometer {
    pub g_top: f64,
    pub g_bot: f64,
}

impl Potentiometer {
    pub const fn new(r: f64, scale: f64) -> Self {
        Self {
            g_top: (r * (1.0 - scale)).max(1e-3).recip(),
            g_bot: (r * scale).max(1e-3).recip(),
        }
    }

    pub const fn update(&mut self, r: f64, scale: f64) {
        self.g_top = (r * (1.0 - scale)).max(1e-3).recip();
        self.g_bot = (r * scale).max(1e-3).recip();
    }
}

// ================================================================
// Capacitor
// ================================================================

#[derive(Debug)]
pub struct Capacitor {
    /// get conductance: g * sample_rate
    pub g0: f64,
    pub z_state: f64,
}

impl Capacitor {
    /// pass the capacitance (Farad) value
    pub const fn new(c: f64) -> Self {
        Self {
            g0: 2.0 * c,
            z_state: 0.0
        }
    }

    // pub fn set_sample_rate(&mut self, new: f64, old: f64) {
    //     self.g0 *= new/old
    // }

    pub const fn get_conductance(&self, sample_rate: f64) -> f64 {
        // 2C/T
        self.g0 * sample_rate
    }

    pub const fn update_z_state(&mut self, sample_rate: f64, v: f64) {
        // 2(2C/T) - z_prev
        self.z_state = 2.0 * self.g0 * sample_rate * v - self.z_state;
    }
}

// ================================================================
// Folded Resistor + Capacitor
// ================================================================

#[derive(Debug)]
pub struct RCapacitor {
    pub r: f64,
    pub gc0: f64,
    pub z_state: f64,
}

impl RCapacitor {
    pub const fn new(r: f64, c: f64) -> Self {
        Self {
            r, gc0: 2.0 * c,
            z_state: 0.0
        }
    }

    pub const fn get_conductance(&self, sample_rate: f64) -> f64 {
        let gc = self.gc0 * sample_rate;
        gc / (1.0 + self.r * gc)
    }

    pub const fn get_z_state(&self, sample_rate: f64) -> f64 {
        let gc = self.gc0 * sample_rate;
        self.z_state / (1.0 + self.r * gc)
    }

    pub const fn update_z_state(&mut self, sample_rate: f64, v: f64) {
        let gc = self.gc0 * sample_rate;
        let denom = 1.0 + self.r * gc;
        let v_c = (v + self.z_state * self.r) / denom;

        self.z_state = 2.0 * gc * v_c - self.z_state
    }
}

// ================================================================
// Inductor
// ================================================================

#[derive(Debug)]
pub struct Inductor {
    /// get conductance: g / sample_rate
    pub g0: f64,
    pub z_state: f64,
}

impl Inductor {
    /// pass the inductance (Henry) value
    pub const fn new(l: f64) -> Self {
        Self {
            g0: 1.0 / (2.0 * l),
            z_state: 0.0,
        }
    }

    pub const fn get_conductance(&self, sample_rate: f64) -> f64 {
        // T/2L
        self.g0 / sample_rate
    }

    pub const fn update_z_state(&mut self, sample_rate: f64, v: f64) {
        // -2(T/2L) + z_prev
        self.z_state += 2.0 * self.g0 / sample_rate * v
    }
}

// ================================================================
// Folded Resistor + Inductor
// ================================================================

#[derive(Debug)]
pub struct RInductor {
    pub r: f64,
    pub gl0: f64,
    pub z_state: f64,
}

impl RInductor {
    pub const fn new(r: f64, l: f64) -> Self {
        Self {
            r, gl0: 2.0 * l,
            z_state: 0.0
        }
    }

    pub const fn get_conductance(&self, sample_rate: f64) -> f64 {
        // t = 1.0 / sample_rate;
        // grl = t / (2.0 * l + r * t);
        // 1.0 / (sample_rate * (2.0 * l + self.r / sample_rate))
        // 1.0 / ((sample_rate * (2.0 * self.l)) + self.r)
        // 1.0 / (sample_rate * gl + self.r)
        1.0 / (sample_rate * self.gl0 + self.r)
    }

    pub const fn update_z_state(&mut self, sample_rate: f64, v: f64) {
        let t = 1.0 / sample_rate;
        let rt = self.r * t;
        let g_rl = 1.0 / (sample_rate * self.gl0 + self.r);
        let beta = (self.gl0 - rt) / (self.gl0 + rt);
        let i_n = g_rl * v + self.z_state;
        self.z_state = beta * i_n + g_rl * v
    }
}
