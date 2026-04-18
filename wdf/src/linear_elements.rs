//! Linear electircal components

use math::Sample;
use crate::tree::WdfPort;

// ================================================================
// Resistor
// ================================================================

pub struct Resistor {
    pub r: Sample,
    pub a: Sample,
}

impl Resistor {
    #[inline(always)]
    pub const fn new(r: Sample) -> Self {
        Self { r, a: 0.0 }
    }
}

impl WdfPort for Resistor {
    #[inline(always)]
    fn port_resistance(&self) -> Sample {
        self.r
    }

    #[inline(always)]
    fn reflected(&mut self) -> Sample {
        0.0
    }

    #[inline(always)]
    fn set_incident(&mut self, a_parent: Sample) {
        self.a = a_parent
    }

    #[inline(always)]
    fn update(&mut self) {}

    #[inline(always)]
    fn voltage(&self) -> Sample {
        self.a * 0.5
    }

    #[inline(always)]
    fn current(&self) -> Sample {
        self.a * (0.5 * self.r.recip())
    }
}

// ================================================================
// Capacitor
// ================================================================

pub struct Capacitor {
    pub c: Sample,
    pub r_port: Sample,
    pub a: Sample,
    pub b: Sample,
}

impl Capacitor {
    #[inline(always)]
    pub const fn new(c: Sample, sample_rate: Sample) -> Self {
        Self {
            c,
            r_port: (2.0 * sample_rate * c).recip(),
            a: 0.0,
            b: 0.0,
        }
    }

    #[inline(always)]
    pub fn set_sample_rate(&mut self, sample_rate: Sample) {
        self.r_port = (2.0 * sample_rate * self.c).recip();
    }
}

impl WdfPort for Capacitor {
    #[inline(always)]
    fn port_resistance(&self) -> Sample {
        self.r_port
    }

    #[inline(always)]
    fn reflected(&mut self) -> Sample {
        self.b = self.a;
        self.b
    }

    #[inline(always)]
    fn set_incident(&mut self, a_parent: Sample) {
        self.a = a_parent;
    }

    #[inline(always)]
    fn update(&mut self) {}

    #[inline(always)]
    fn voltage(&self) -> Sample {
        (self.a + self.b) * 0.5
    }

    #[inline(always)]
    fn current(&self) -> Sample {
        (self.a - self.b) * (0.5 * self.r_port.recip())
    }
}

// ================================================================
// Inductor
// ================================================================

pub struct Inductor {
    pub l: Sample,
    pub r_port: Sample,
    pub a: Sample,
    pub b: Sample,
}

impl Inductor {
    #[inline(always)]
    pub const fn new(l: Sample, sample_rate: Sample) -> Self {
        Self {
            l,
            r_port: 2.0 * sample_rate * l,
            a: 0.0,
            b: 0.0,
        }
    }

    #[inline(always)]
    pub fn set_sample_rate(&mut self, sample_rate: Sample) {
        self.r_port = 2.0 * sample_rate * self.l
    }
}

impl WdfPort for Inductor {
    #[inline(always)]
    fn port_resistance(&self) -> Sample {
        self.r_port
    }

    #[inline(always)]
    fn reflected(&mut self) -> Sample {
        self.b = -self.a;
        self.b
    }

    #[inline(always)]
    fn set_incident(&mut self, a_parent: Sample) {
        self.a = a_parent
    }

    #[inline(always)]
    fn update(&mut self) {}

    #[inline(always)]
    fn voltage(&self) -> Sample {
        (self.a + self.b) * 0.5
    }

    #[inline(always)]
    fn current(&self) -> Sample {
        (self.a - self.b) * (0.5 * self.r_port.recip())
    }
}

// ================================================================
// Voltage Source
// ================================================================

/// `b = 2 * Vs - a` where Vs is the source voltage
/// Port resistance set to a small value (near-ideal source)
pub struct VoltageSource {
    pub v: Sample,
    pub r_port: Sample,
    pub a: Sample,
    pub b: Sample,
}

impl VoltageSource {
    #[inline(always)]
    pub const fn new(r_port: Sample) -> Self {
        Self {
            v: 0.0,
            r_port,
            a: 0.0,
            b: 0.0,
        }
    }

    #[inline(always)]
    pub fn set_voltage(&mut self, v: Sample) {
        self.v = v;
    }
}

impl WdfPort for VoltageSource {
    #[inline(always)]
    fn port_resistance(&self) -> Sample {
        self.r_port
    }

    #[inline(always)]
    fn reflected(&mut self) -> Sample {
        self.b = self.v;
        self.b
    }

    #[inline(always)]
    fn set_incident(&mut self, a_parent: Sample) {
        self.a = a_parent
    }

    #[inline(always)]
    fn update(&mut self) {}

    #[inline(always)]
    fn voltage(&self) -> Sample {
        (self.a + self.b) * 0.5
    }
    
    #[inline(always)]
    fn current(&self) -> Sample {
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
    pub a: Sample,
    pub b: Sample,

    /// Nominal (no-load) supply voltage (V)
    pub nominal_voltage: Sample,

    /// Total supply output impedance (Ohm)
    pub impedance: Sample,

    /// Filter capacitance (F) - determines sag recovery time constant
    pub filter_cap: Sample,

    /// Current cap voltage - tracks the RC charge/discharge state
    pub cap_voltage: Sample,

    /// dt/C where dt = 1/fs
    pub dt_over_c: Sample,

    /// Rectifier type (affects static voltage drop model)
    pub rectifier: RectifierType,
}

impl PowerSupply {
    #[inline(always)]
    pub const fn new(
        nominal_voltage: Sample,
        impedance: Sample,
        filter_cap: Sample,
        rectifier: RectifierType,
        sample_rate: Sample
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
    pub fn tick(&mut self, current_draw: Sample) -> Sample {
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
    pub fn set_sample_rate(&mut self, sample_rate: Sample) {
        self.dt_over_c = (sample_rate * self.filter_cap).recip();
    }

    #[inline(always)]
    pub fn reset(&mut self) {
        self.cap_voltage = self.nominal_voltage
    }

    /// Use this to initialize `set_supply_voltage()` so the first audio
    /// sample sees the same voltage the PSU will produce at idle.
    #[inline(always)]
    pub fn steady_state_voltage(&self) -> Sample {
        let static_drop = match self.rectifier {
            RectifierType::Tube => 10.0,
            RectifierType::SolidState => 1.4,
        };
        (self.nominal_voltage - static_drop).max(0.0)
    }
}

impl WdfPort for PowerSupply {
    fn port_resistance(&self) -> Sample {
        self.impedance
    }

    fn reflected(&mut self) -> Sample {
        todo!()
    }

    fn set_incident(&mut self, _a_parent: Sample) {
        todo!()
    }

    fn update(&mut self) {
        todo!()
    }
}
