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
    pub g: f64,
    pub z_state: f64,
}

impl Capacitor {
    /// pass the capacitance (Farad) value
    pub const fn new(c: f64, sample_rate: f64) -> Self {
        Self {
            g: 2.0 * c * sample_rate,
            z_state: 0.0
        }
    }

    pub const fn cag_triode(sample_rate: f64) -> Self {
        Self::new(crate::triode::CAG, sample_rate)
    }

    pub const fn cak_triode(sample_rate: f64) -> Self {
        Self::new(crate::triode::CAK, sample_rate)
    }

    pub const fn cgk_triode(sample_rate: f64) -> Self {
        Self::new(crate::triode::CGK, sample_rate)
    }

    pub fn update_sample_rate(&mut self, new: f64, old: f64) {
        self.g *= new/old
    }

    pub const fn update_z_state(&mut self, v: f64) {
        // 2(2C/T)V - z_prev
        self.z_state = 2.0 * self.g * v - self.z_state;
    }
}

// ================================================================
// Inductor
// ================================================================

#[derive(Debug)]
pub struct Inductor {
    /// get conductance: g / sample_rate
    pub g: f64,
    pub z_state: f64,
}

impl Inductor {
    /// pass the inductance (Henry) value
    pub const fn new(l: f64, sample_rate: f64) -> Self {
        Self {
            g: 1.0 / (2.0 * l * sample_rate),
            z_state: 0.0,
        }
    }

    pub const fn update_sample_rate(&mut self, new: f64, old: f64) {
        self.g *= old/new;
    }

    pub const fn update_z_state(&mut self, v: f64) {
        // -(2(T/2L) + z_prev)
        self.z_state += 2.0 * self.g * v
    }
}
