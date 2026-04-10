//! Linear electircal components

use crate::tree::WdfPort;

// ================================================================
// Resistor
// ================================================================

pub struct Resistor {
    pub r: f64,
    pub a: f64,
}

impl Resistor {
    #[inline(always)]
    pub const fn new(r: f64) -> Self {
        Self { r, a: 0.0 }
    }
}

impl WdfPort for Resistor {
    #[inline(always)]
    fn port_resistance(&self) -> f64 {
        self.r
    }

    #[inline(always)]
    fn reflected(&mut self) -> f64 {
        0.0
    }

    #[inline(always)]
    fn set_incident(&mut self, a_parent: f64) {
        self.a = a_parent
    }

    #[inline(always)]
    fn update(&mut self) {}

    #[inline(always)]
    fn voltage(&self) -> f64 {
        self.a * 0.5
    }

    #[inline(always)]
    fn current(&self) -> f64 {
        self.a * (0.5 * self.r.recip())
    }
}

// ================================================================
// Capacitor
// ================================================================

pub struct Capacitor {
    pub c: f64,
    pub r_port: f64,
    pub a: f64,
    pub b: f64,
}

impl Capacitor {
    #[inline(always)]
    pub const fn new(c: f64, sample_rate: f64) -> Self {
        Self {
            c,
            r_port: (2.0 * sample_rate * c).recip(),
            a: 0.0,
            b: 0.0,
        }
    }

    #[inline(always)]
    pub fn set_sample_rate(&mut self, sample_rate: f64) {
        self.r_port = (2.0 * sample_rate * self.c).recip();
    }
}

impl WdfPort for Capacitor {
    #[inline(always)]
    fn port_resistance(&self) -> f64 {
        self.r_port
    }

    #[inline(always)]
    fn reflected(&mut self) -> f64 {
        self.b = self.a;
        self.b
    }

    #[inline(always)]
    fn set_incident(&mut self, a_parent: f64) {
        self.a = a_parent;
    }

    #[inline(always)]
    fn update(&mut self) {}

    #[inline(always)]
    fn voltage(&self) -> f64 {
        (self.a + self.b) * 0.5
    }

    #[inline(always)]
    fn current(&self) -> f64 {
        (self.a - self.b) * (0.5 * self.r_port.recip())
    }
}

// ================================================================
// Inductor
// ================================================================

pub struct Inductor {
    pub l: f64,
    pub r_port: f64,
    pub a: f64,
    pub b: f64,
}

impl Inductor {
    #[inline(always)]
    pub const fn new(l: f64, sample_rate: f64) -> Self {
        Self {
            l,
            r_port: 2.0 * sample_rate * l,
            a: 0.0,
            b: 0.0,
        }
    }

    #[inline(always)]
    pub fn set_sample_rate(&mut self, sample_rate: f64) {
        self.r_port = 2.0 * sample_rate * self.l
    }
}

impl WdfPort for Inductor {
    #[inline(always)]
    fn port_resistance(&self) -> f64 {
        self.r_port
    }

    #[inline(always)]
    fn reflected(&mut self) -> f64 {
        self.b = -self.a;
        self.b
    }

    #[inline(always)]
    fn set_incident(&mut self, a_parent: f64) {
        self.a = a_parent
    }

    #[inline(always)]
    fn update(&mut self) {}

    #[inline(always)]
    fn voltage(&self) -> f64 {
        (self.a + self.b) * 0.5
    }

    #[inline(always)]
    fn current(&self) -> f64 {
        (self.a - self.b) * (0.5 * self.r_port.recip())
    }
}

// ================================================================
// Voltage Source
// ================================================================

/// `b = 2 * Vs - a` where Vs is the source voltage
/// Port resistance set to a small value (near-ideal source)
pub struct VoltageSource {
    pub v: f64,
    pub r_port: f64,
    pub a: f64,
    pub b: f64,
}

impl VoltageSource {
    #[inline(always)]
    pub const fn new(r_port: f64) -> Self {
        Self {
            v: 0.0,
            r_port,
            a: 0.0,
            b: 0.0,
        }
    }

    #[inline(always)]
    pub fn set_voltage(&mut self, v: f64) {
        self.v = v;
    }
}

impl WdfPort for VoltageSource {
    #[inline(always)]
    fn port_resistance(&self) -> f64 {
        self.r_port
    }

    #[inline(always)]
    fn reflected(&mut self) -> f64 {
        self.b = 2.0 * self.v - self.a;
        self.b
    }

    #[inline(always)]
    fn set_incident(&mut self, a_parent: f64) {
        self.a = a_parent
    }

    #[inline(always)]
    fn update(&mut self) {}

    #[inline(always)]
    fn voltage(&self) -> f64 {
        (self.a + self.b) * 0.5
    }
    
    #[inline(always)]
    fn current(&self) -> f64 {
        (self.a - self.b) * (0.5 * self.r_port.recip())
    }
}

// ================================================================
// Power Supply
// ================================================================

pub enum RectifierType {
    Tube,
    SolidState
}

pub struct PowerSupply {
    pub a: f64,
    pub b: f64,

    /// Nominal (no-load) supply voltage (V)
    pub nominal_voltage: f64,

    /// Total supply output impedance (Ohm)
    pub impedance: f64,

    /// Filter capacitance (F) - determines sag recovery time constant
    pub filter_cap: f64,

    /// Current cap voltage - tracks the RC charge/discharge state
    pub cap_voltage: f64,

    /// dt/C where dt = 1/fs
    pub dt_over_c: f64,

    /// Rectifier type (affects static voltage drop model)
    pub rectifier: RectifierType,
}

impl PowerSupply {
    #[inline(always)]
    pub const fn new(
        nominal_voltage: f64,
        impedance: f64,
        filter_cap: f64,
        rectifier: RectifierType,
        sample_rate: f64
    ) -> Self {
        Self {
            a: 0.0,
            b: 0.0,
            nominal_voltage,
            impedance,
            filter_cap,
            cap_voltage: nominal_voltage,
            dt_over_c: (sample_rate * filter_cap).recip(),
            rectifier,
        }
    }

    /// Process one sample: given the instantaneous current draw (A),
    /// returns the sagged supply voltage.
    #[inline(always)]
    pub fn tick(&mut self, current_draw: f64) -> f64 {
        let charge_current = (self.nominal_voltage - self.cap_voltage) / self.impedance;
        let net_current = charge_current - current_draw;

        self.cap_voltage += net_current * self.dt_over_c;
        self.cap_voltage = self.cap_voltage.clamp(0.0, self.nominal_voltage);

        let static_drop = match self.rectifier {
            RectifierType::Tube => 10.0,
            RectifierType::SolidState => 1.4,
        };

        (self.cap_voltage - static_drop).max(0.0)
    }

    #[inline(always)]
    pub fn set_sample_rate(&mut self, sample_rate: f64) {
        self.dt_over_c = (sample_rate * self.filter_cap).recip();
    }

    #[inline(always)]
    pub fn reset(&mut self) {
        self.cap_voltage = self.nominal_voltage
    }

    /// Use this to initialize `set_supply_voltage()` so the first audio
    /// sample sees the same voltage the PSU will produce at idle.
    #[inline(always)]
    pub fn steady_state_voltage(&self) -> f64 {
        let static_drop = match self.rectifier {
            RectifierType::Tube => 10.0,
            RectifierType::SolidState => 1.4,
        };
        (self.nominal_voltage - static_drop).max(0.0)
    }
}

impl WdfPort for PowerSupply {
    #[inline(always)]
    fn port_resistance(&self) -> f64 {
        self.impedance
    }

    #[inline(always)]
    fn reflected(&mut self) -> f64 {
        let i_draw = (self.a - self.b) * (0.5 * self.impedance.recip());
        let vs = self.tick(i_draw.max(0.0));
        self.b = 2.0 * vs - self.a;
        self.b
    }

    #[inline(always)]
    fn set_incident(&mut self, a_parent: f64) {
        self.a = a_parent;
    }

    #[inline(always)]
    fn update(&mut self) {}

    
    #[inline(always)]
    fn voltage(&self) -> f64 {
        (self.a + self.b) * 0.5
    }

    #[inline(always)]
    fn current(&self) -> f64 {
        (self.a - self.b) * (0.5 * self.impedance.recip())
    }
}
