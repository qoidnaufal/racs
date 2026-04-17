use std::sync::atomic::AtomicU32;
use std::sync::atomic::Ordering;

pub struct AtomicF32(AtomicU32);

impl AtomicF32 {
    #[inline]
    pub const fn new(value: f32) -> Self {
        Self(AtomicU32::new(f32_to_u32_bytes(value)))
    }

    #[inline]
    pub fn store(&self, value: f32) {
        self.0.store(f32_to_u32_bytes(value), Ordering::Relaxed)
    }

    #[inline]
    pub fn swap(&self, value: f32) -> f32 {
        f32_from_u32_bytes(self.0.swap(f32_to_u32_bytes(value), Ordering::Relaxed))
    }

    #[inline]
    pub fn load(&self) -> f32 {
        f32_from_u32_bytes(self.0.load(Ordering::Relaxed))
    }
}

#[inline]
const fn f32_to_u32_bytes(value: f32) -> u32 {
    u32::from_ne_bytes(value.to_ne_bytes())
}

#[inline]
const fn f32_from_u32_bytes(bytes: u32) -> f32 {
    f32::from_ne_bytes(bytes.to_ne_bytes())
}
