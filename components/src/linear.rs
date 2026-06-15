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

const CGK: f64 = 2.3e-12;
const CAG: f64 = 2.4e-12;
const CAK: f64 = 0.9e-12;

impl Capacitor {
    /// pass the capacitance (Farad) value
    pub const fn new(c: f64, sample_rate: f64) -> Self {
        Self {
            g: 2.0 * c * sample_rate,
            z_state: 0.0
        }
    }

    pub const fn cag_triode(sample_rate: f64) -> Self {
        Self::new(CAG, sample_rate)
    }

    pub const fn cak_triode(sample_rate: f64) -> Self {
        Self::new(CAK, sample_rate)
    }

    pub const fn cgk_triode(sample_rate: f64) -> Self {
        Self::new(CGK, sample_rate)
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
// Folded Resistor + Capacitor
// ================================================================

#[derive(Debug)]
pub struct FoldedRC {
    pub r: f64,
    pub g_c: f64,
    pub g: f64,
    pub z_state: f64,
}

impl FoldedRC {
    pub const fn new(r: f64, c: f64, sample_rate: f64) -> Self {
        let g_c = 2.0 * c * sample_rate;
        let g = g_c / (1.0 + r * g_c);
        Self {
            r,
            g_c,
            g,
            z_state: 0.0
        }
    }

    pub const fn update_sample_rate(&mut self, new: f64, old: f64) {
        self.g_c *= new/old;
        self.g = self.g_c / (1.0 + self.r * self.g_c);
    }

    pub const fn update_z_state(&mut self, v: f64) {
        // (2GcV + z(RGc - 1)) / (1 + RGc)
        let a = (2.0 * self.g_c * v) + (self.z_state * (self.r * self.g_c - 1.0));
        let b = 1.0 + self.r * self.g_c;
        self.z_state = a/b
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

// ================================================================
// Folded Resistor + Inductor
// ================================================================

#[derive(Debug)]
pub struct FoldedRL {
    pub r: f64,
    pub r_l: f64,
    pub g: f64,
    pub z_state: f64,
}

impl FoldedRL {
    pub const fn new(r: f64, l: f64, sample_rate: f64) -> Self {
        let r_l = 2.0 * l * sample_rate;
        let g = r_l.recip() + r.recip();
        // let g = 1.0 / (r_l + r);
        Self {
            r,
            r_l,
            g,
            z_state: 0.0
        }
    }

    pub const fn update_sample_rate(&mut self, new: f64, old: f64) {
        self.r_l *= new/old;
        self.g = self.r_l.recip() + self.r.recip();
        // self.g = 1.0 / (self.r_l + self.r);
    }

    pub const fn update_z_state(&mut self, v: f64) {
        // -(2V + z(Rl - R))/(R + Rl)
        let a = 2.0 * v + self.z_state * (self.r_l - self.r);
        let b = self.r + self.r_l;
        self.z_state = a/b;
    }
}
