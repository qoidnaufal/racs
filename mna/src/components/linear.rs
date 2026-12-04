const MIN: f64 = 1e-3;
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
// Variable Resistor
// ================================================================

#[derive(Debug)]
pub struct InvertedVariResistor {
    pub g: f64,
}

impl InvertedVariResistor {
    pub const fn new(r: f64, scale: f64) -> Self {
        let scale = scale.clamp(MIN, MAX);
        Self { g: (r * (1.0 - scale)).recip() }
    }

    pub fn update(&mut self, r: f64, scale: f64) {
        let scale = scale.clamp(MIN, MAX);
        self.g = (r * (1.0 - scale)).recip()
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
// Transformer
// ================================================================

pub struct Transformer {
    pub gl1: f64,
    pub gl2: f64,
    pub gl12: f64,
    pub l1_z_state: f64,
    pub l2_z_state: f64,
    pub m12: f64,
}

impl Transformer {
    /// L2  = Lprimary/N^2
    /// Q   = Lprimary/Lleak
    /// M12 = sqrt(1-1/Q) * sqrt(L1*L2)
    pub fn new(l1: f64, l_leak: f64, n: f64, sample_rate: f64) -> Self {
        let l2 = l1 / (n * n);
        let q = l1 / l_leak;
        let m12 = (1.0 - 1.0/q).sqrt() * (l1 * l2).sqrt();
        Self {
            gl1: 1.0 / (2.0 * l1 * sample_rate),
            gl2: 1.0 / (2.0 * l2 * sample_rate),
            gl12: -1.0 / (2.0 * m12 * sample_rate),
            l1_z_state: 0.0,
            l2_z_state: 0.0,
            m12,
        }
    }

    /// Based on Plitron PAT-3050-SE-02
    pub fn pat_3050se02(sample_rate: f64) -> Self {
        Self::new(40.0, 10e-2, 35.551, sample_rate)
    }

    pub fn update_z_state(&mut self, v1a: f64, v1b: f64, v2a: f64, v2b: f64) {
        let v1 = v1a - v1b;
        let v2 = v2a - v2b;
        self.l1_z_state += 2.0 * (self.gl1 * v1 + self.gl12 * v2);
        self.l2_z_state += 2.0 * (self.gl2 * v2 + self.gl12 * v1);
    }
}

// macro_rules! build_transformer {
//     (
//         $(#[doc = $doc:literal])?
//         $name:ident, $state:ty, $stride:expr, $nodes:expr, $n:literal, {
//             $field1:ident: $l1:expr => ($n1a:expr, $($n1b:expr)?),
//             $field2:ident: $l2:expr => ($n2a:expr, $($n2b:expr)?),
//             $field3:ident: $leak:expr => ($n3a:expr, $($n3b:expr)?),
//         }
//     ) => {
//         $(#[doc = $doc])?
//         struct $name {
//             $($field: (f64, f64),)*
//         }

//         impl $name {
//             fn new(n: f64, sample_rate: f64) -> Self {
//                 let l2 = $l1 / (n * n);
//                 let q = l1 / l_leak;
//                 let m12 = (1.0 - 1.0/q).sqrt() * (l1 * l2).sqrt();
//                 Self {
//                     $field1: 1.0 / (2.0 * l1 * sample_rate),
//                     $field2: 1.0 / (2.0 * l2 * sample_rate),
//                     $field3: -1.0 / (2.0 * m12 * sample_rate),
//                     l1_z_state: 0.0,
//                     l2_z_state: 0.0,
//                     l3_z_state: 0.0,
//                     m12,
//                 }
//             }
//         }
//     };
// }
