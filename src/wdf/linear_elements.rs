// --- Resistor ---

pub struct Resistor {
    pub r: f64
}

impl Resistor {
    #[inline(always)]
    pub const fn new(r: f64) -> Self {
        Self { r }
    }

    #[inline(always)]
    pub const fn reflected(&self) -> f64 {
        0.0
    }
}

// --- Capacitor ---

/// `b[n] = z^(-1) a[n]` (prev incident wave becomes current reflected)
/// `Rp = 1 / (2 * fs * C)`
pub struct Capacitor {
    pub c: f64,
    pub r_port: f64,
    /// reflected wave: z^(-1) of incident wave
    pub state: f64,
}

impl Capacitor {
    #[inline(always)]
    pub const fn new(c: f64, sample_rate: f64) -> Self {
        Self {
            c,
            r_port: (2.0 * sample_rate * c).recip(),
            state: 0.0,
        }
    }

    #[inline(always)]
    pub fn set_sample_rate(&mut self, sample_rate: f64) {
        self.r_port = (2.0 * sample_rate * self.c).recip();
    }

    #[inline(always)]
    pub fn set_incident(&mut self, a: f64) {
        self.state = a;
    }

    #[inline(always)]
    pub const fn reflected(&self) -> f64 {
        self.state
    }
}

// --- Inductor ---

/// `b[n] = z^(-1) a[n]`
/// `Rp = 2 * fs * L`
pub struct Inductor {
    pub l: f64,
    pub r_port: f64,
    pub state: f64,
}

impl Inductor {
    #[inline(always)]
    pub const fn new(l: f64, sample_rate: f64) -> Self {
        Self {
            l,
            r_port: 2.0 * sample_rate * l,
            state: 0.0,
        }
    }

    #[inline(always)]
    pub fn set_sample_rate(&mut self, sample_rate: f64) {
        self.r_port = 2.0 * sample_rate * self.l
    }

    #[inline(always)]
    pub fn set_incident(&mut self, a: f64) {
        self.state = a;
    }

    #[inline(always)]
    pub const fn reflected(&self) -> f64 {
        -self.state
    }
}

// --- Voltage Source ---

/// `b = 2 * Vs - a` where Vs is the source voltage
/// Port resistance set to a small value (near-ideal source)
pub struct VoltageSource {
    pub v: f64,
    pub r_port: f64,
}

impl VoltageSource {
    pub fn new(r_port: f64) -> Self {
        Self {
            v: 0.0,
            r_port,
        }
    }

    #[inline(always)]
    pub const fn reflected(&self) -> f64 {
        2.0 * self.v
    }
}

// --- Power Supply ---

pub enum RectifierType {
    Tube,
    SolidState
}

/// Models the real electrical phenomenon, where the B+ supply voltage drops ("sags")
/// when the output stage draws more current than the supply can deliver instantly.
/// The power supply has output impedance from:
/// - Rectifier forward voltage drop (tube: ~40-80 V, solid-state: ~1-2 V)
/// - Transformer winding resistance
/// - Filter capacitor ESR (equivalent series resistance)
///
/// The instantaneous sagged voltage is:
///    `V_sagged = V_nominal - I_draw * Z_output`
///
/// The filter capacitor provides energy storage that smooths the sag,
/// creating the characteristic "spongy" compression feel. The RC time
/// constant (Z_output * C_filter) determines how quickly the voltage
/// recovers after a transient
///
/// This is what distinguishes a Marshall Plexi (tube rectifier, high sag, spongy feel)
/// from a Mesa Boogie (solid-state rectifier, stiff response)
pub struct PowerSupply {
    /// Nominal (no-load) supply voltage (V)
    pub nominal_voltage: f64,

    /// Total supply output impedance (Ohm): rectifier + transformer + ESR
    pub impedance: f64,

    /// Filter capacitance (F) - determines sag recovery time constant
    pub filter_cap: f64,

    /// Current cap voltage - trancks the RC charge/discharge state
    pub cap_voltage: f64,

    /// Reciprocal of sample rate * capacitance (precomputed for efficiency)
    /// This is dt/C where dt = 1/fs
    pub dt_over_c: f64,

    /// Sample rate (Hz)
    pub sample_rate: f64,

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
            nominal_voltage,
            impedance,
            filter_cap,
            cap_voltage: nominal_voltage,
            dt_over_c: (sample_rate * filter_cap).recip(),
            sample_rate,
            rectifier,
        }
    }

    /// Process one sample: given the instantaneous current draw (A),
    /// returns the sagged supply voltage.
    ///
    /// The model works as follows:
    /// 1. The rectifier charges the filter cap toward V_nominal through Z_output.
    /// 2. The load draws current from the cap, discharging it.
    /// 3. The cap voltage is the actual supply voltage seen by the circuit.
    ///
    /// The differential equation is:
    ///   `C * dVcap/dt = (V_nominal - V_cap) / Z_output - I_load`
    ///
    /// Discretized (forward Euler):
    ///   `V_cap[n+1] = V_cap[n] + dt/C * ((V_nominal - V_cap[n]) / Z_output - I_load)`
    /// 
    #[inline(always)]
    pub fn tick(&mut self, current_draw: f64) -> f64 {
        // Rectifier charging current: (V_nominal - V_cap) / Z_output
        // This is the current flowing from the rectifier into the filter cap.
        // When V_cap < V_nominal, current flows in to recharge
        let charge_current = (self.nominal_voltage - self.cap_voltage) / self.impedance;
        let net_current = charge_current - current_draw;

        // Update cap voltage: dV = I * dt/C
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
        self.sample_rate = sample_rate;
        self.dt_over_c = (sample_rate * self.filter_cap).recip();
    }

    /// Get the steady-state output voltage at no load
    ///
    /// This accounts for the rectifier static voltage drop
    /// that is always preset, even with zero current draw.
    /// The cap charges to nominal voltage, but the output
    /// seen by the circuit is always reduced by the rectifier
    /// forward voltage drop (tube: ~10V, solid-state: ~1.4V)
    ///
    /// Use this to initialize `set_supply_voltage()` so the first audio
    /// sample sees the same voltage the PSU will produce at idle.
    /// 
    #[inline(always)]
    pub fn steady_state_voltage(&self) -> f64 {
        let static_drop = match self.rectifier {
            RectifierType::Tube => 10.0,
            RectifierType::SolidState => 1.4,
        };
        (self.nominal_voltage - static_drop).max(0.0)
    }
}
