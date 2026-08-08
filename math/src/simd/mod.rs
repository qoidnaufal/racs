mod neon;

#[cfg(target_feature = "neon")]
pub use neon::*;

// #[cfg(all(any(target_arch = "x86", target_arch = "x86_64"), not(target_arch = "aarch64")))]
// pub mod sse {}

#[cfg(target_feature = "neon")]
pub mod vec2 {
    use core::arch::aarch64::*;
    use super::neon::NeonContainer;

    #[repr(transparent)]
    #[derive(Clone, Copy)]
    #[allow(non_camel_case_types)]
    pub struct vec2(float64x2_t);

    impl vec2 {
        #[inline]
        pub fn new(value: f64) -> Self {
            unsafe { Self(vdupq_n_f64(value)) }
        }

        #[inline]
        pub fn load_ptr(ptr: *const f64) -> Self {
            unsafe { Self(vld1q_f64(ptr)) }
        }

        #[inline]
        pub fn load_slice(slice: &[f64]) -> Self {
            Self::load_ptr(slice.as_ptr())
        }

        #[inline]
        pub fn load_array(array: [f64; 2]) -> Self {
            Self::load_ptr(array.as_ptr())
        }

        #[inline]
        pub fn into_array(self) -> [f64; 2] {
            let mut arr = [0f64; 2];
            unsafe { vst1q_f64(arr.as_mut_ptr(), self.0); }
            arr
        }

        #[inline]
        pub fn get<const IMM5: i32>(self) -> f64 {
            unsafe { vgetq_lane_f64(self.0, IMM5) }
        }
    }

    impl NeonContainer for vec2 {
        fn load_slice(src: &[f64]) -> Self {
            unsafe { Self(vld1q_f64(src.as_ptr())) }
        }

        fn dup_f64(value: f64) -> Self {
            unsafe { Self(vdupq_n_f64(value)) }
        }
    }

    impl core::ops::Add<Self> for vec2 {
        type Output = Self;
        fn add(self, rhs: Self) -> Self::Output {
            unsafe { Self(vaddq_f64(self.0, rhs.0)) }
        }
    }

    impl core::ops::AddAssign<Self> for vec2 {
        fn add_assign(&mut self, rhs: Self) {
            unsafe { self.0 = vaddq_f64(self.0, rhs.0) }
        }
    }

    impl core::ops::Sub<Self> for vec2 {
        type Output = Self;
        fn sub(self, rhs: Self) -> Self::Output {
            unsafe { Self(vsubq_f64(self.0, rhs.0)) }
        }
    }

    impl core::ops::SubAssign<Self> for vec2 {
        fn sub_assign(&mut self, rhs: Self) {
            unsafe { self.0 = vsubq_f64(self.0, rhs.0) }
        }
    }
}
