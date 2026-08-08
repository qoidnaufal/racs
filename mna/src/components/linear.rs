const MIN: f64 = 1e-2;
const MAX: f64 = 1.0 - MIN;

// ================================================================
// Variable Resistor
// ================================================================

#[derive(Debug)]
pub struct VariResistor {
    pub g: f64,
}

impl VariResistor {
    pub const fn new(r: f64, scale: f64) -> Self {
        let scale = scale.clamp(MIN, MAX);
        Self { g: (r * scale).recip() }
    }

    pub fn update(&mut self, r: f64, scale: f64) {
        let scale = scale.clamp(MIN, MAX);
        self.g = (r * scale).recip()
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
        let scale = scale.clamp(MIN, MAX);
        Self {
            g_top: (r * (1.0 - scale)).recip(),
            g_bot: (r * scale).recip(),
        }
    }

    pub const fn update(&mut self, r: f64, scale: f64) {
        let scale = scale.clamp(MIN, MAX);
        self.g_top = (r * (1.0 - scale)).recip();
        self.g_bot = (r * scale).recip();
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
        Self::new(super::triode::CAG, sample_rate)
    }

    pub const fn cak_triode(sample_rate: f64) -> Self {
        Self::new(super::triode::CAK, sample_rate)
    }

    pub const fn cgk_triode(sample_rate: f64) -> Self {
        Self::new(super::triode::CGK, sample_rate)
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

// ================================================================
// Switch
// ================================================================

// pub struct Switch {
//     closed: bool,
//     idx: core::cell::Cell<usize>,
// }

// impl Switch {
//     pub fn new(closed: bool) -> Self {
//         Self {
//             closed,
//             idx: core::cell::Cell::new(0),
//         }
//     }

//     pub(crate) fn set_idx(&self, idx: usize) {
//         self.idx.set(idx);
//     }

//     #[inline]
//     pub(crate) const fn get_idx(&self) -> usize {
//         self.idx.get()
//     }

//     #[inline]
//     pub const fn is_closed(&self) -> bool {
//         self.closed
//     }

//     #[inline]
//     pub const fn is_closed_f64(&self) -> f64 {
//         self.closed as u8 as f64
//     }

//     pub fn set(&mut self, closed: bool) {
//         self.closed = closed
//     }
// }

// impl PartialEq<bool> for Switch {
//     fn eq(&self, other: &bool) -> bool {
//         self.closed.eq(other)
//     }
// }

// impl PartialEq<Switch> for bool {
//     fn eq(&self, other: &Switch) -> bool {
//         self.eq(&other.closed)
//     }
// }

// impl From<bool> for Switch {
//     fn from(value: bool) -> Self {
//         Self::new(value)
//     }
// }
