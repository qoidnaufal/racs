#[derive(Default, Clone, Copy)]
pub struct Voltage(pub f32);

#[derive(Default, Clone, Copy)]
pub struct Current(pub f32);

// #[derive(Default, Clone, Copy)]
// pub struct Power(pub f64);

#[derive(Default, Clone, Copy)]
pub struct Resistance(pub f32);

#[derive(Default, Clone, Copy)]
pub struct Capacitance(pub f32);

#[derive(Default, Clone, Copy)]
pub struct Conductance(pub f32);

macro_rules! unit {
    ($name:ident => $symbol:literal) => {
        impl $name {
            pub const fn new(val: f32) -> Self {
                Self(val)
            }

            pub fn set(&mut self, val: f32) {
                self.0 = val;
            }
        }

        impl PartialEq for $name {
            fn eq(&self, other: &Self) -> bool {
                self.0 == other.0
            }
        }

        impl Eq for $name {}

        impl std::fmt::Debug for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                let s = self.0.log10().floor();
                let (num, suffix) = match s {
                    -12.0..-9.0 => (self.0 * 1e12, "p"),
                    -9.0..-6.0 => (self.0 * 1e9, "n"),
                    -6.0..-3.0 => (self.0 * 1e6, "u"),
                    -2.0 => (self.0 * 1e2, "m"),
                    3.0..6.0 => (self.0 / 1e3, "k"),
                    6.0..9.0 => (self.0 / 1e6, "M"),
                    9.0..12.0 => (self.0 / 1e6, "G"),
                    _ => (self.0, "")
                };
                write!(f, "{num}{suffix}{}", $symbol)
            }
        }
    };
}

unit!(Voltage => "V");
unit!(Current => "A");
// unit!(Power => "W");
unit!(Resistance => "Ω");
unit!(Capacitance => "F");
unit!(Conductance => "G");

impl Current {
    pub const fn from_v_r(voltage: Voltage, resistance: Resistance) -> Self {
        Self(voltage.0 / resistance.0)
    }

    pub const fn from_v_c(voltage: Voltage, capacitance: Capacitance, t: f32) -> Self {
        Self(capacitance.0 * (voltage.0 / t))
    }
}

impl Resistance {
    pub const fn conductance_value(self) -> f32 {
        self.0.recip()
    }
}

#[cfg(test)]
mod unit_test {
    use super::*;

    #[test]
    fn dbg() {
        assert_eq!(format!("{:?}", Voltage(1e3)), "1kV");
        assert_eq!(format!("{:?}", Current(1e-2)), "1mA");
        // assert_eq!(format!("{:?}", Power(1e7)), "10MW");
        assert_eq!(format!("{:?}", Resistance(1e-7)), "100nΩ");
        assert_eq!(format!("{:?}", Capacitance(1e-9)), "1nF");
    }
}
