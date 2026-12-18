pub mod post_eq;
pub mod post_eq_2;
pub mod post_eq_3;

pub mod mk2cp;
pub mod power_amp;

pub mod combined;
pub mod cascading;
pub mod mk2cfet;

pub const VA: f64 = 448.0;
pub const VB: f64 = 445.0;

pub const VD: f64 = 397.0;
pub const VE: f64 = VD - 5.0;

pub const VCC: f64 = 24.0;

// pub const VD: f64 = 440.0;
// pub const VE: f64 = 434.0;

macro_rules! impl_preamp {
    ($(
        $(#[doc = $doc:literal])?
        $update:ident, $field:ident, $val:ident
    );* $(;)?) => {
        $(
            $(#[doc = $doc])?
            pub fn $update(&mut self, scale: f64) { self.$field.update($val, scale) }
        )*
    };
    ($(
        $(#[doc = $doc:literal])?
        bool => $update:ident, $field:ident
    );* $(;)?) => {
        $(
            $(#[doc = $doc])?
            pub fn $update(&mut self, active: bool) { self.$field = active }
        )*
    }
}

macro_rules! impl_freq {
    ($pot:expr; $($update:ident, $hz:ident);* $(;)?) => {
        $(
            pub fn $update(&mut self, val: f64) {
                self.$hz.update($pot, val);
            }
        )*
    };
}

pub(crate) use impl_preamp;
pub(crate) use impl_freq;
