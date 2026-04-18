pub mod matrix;
pub mod vector;
#[macro_use]
pub mod macros;

#[cfg(not(feature = "f32"))]
pub type Sample = f64;

#[cfg(feature = "f32")]
pub type Sample = f32;
