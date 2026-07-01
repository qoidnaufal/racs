pub mod matrix;
pub mod heap;
pub mod vector;
pub mod macros;
pub mod lu;
pub mod woodbury;
mod traits;

pub const fn fast_exp_f32(x: f32) -> f32 {
    let i = (12102203.0 * x + 1064866805.0) as i32;
    f32::from_bits(i as u32)
}

pub const fn fast_exp_f64(x: f64) -> f64 {
    let n = (x * std::f64::consts::LOG2_E).round();
    let r = x - n * std::f64::consts::LN_2;

    let r2 = r * r;
    let r4 = r2 * r2;
    let p = (1.0 + r * (1.0 + r2 * (1.0/6.0 + r2 * (1.0/120.0))))
          + r2 * (0.5 + r4 * (1.0/720.0));

    let pow2n = f64::from_bits(((n as i64 + 1023) as u64) << 52);
    pow2n * p
}

#[cfg(target_feature = "neon")]
pub mod simd_neon {
    use core::arch::aarch64::*;

    #[inline]
    pub fn transmute2(simd_vec: float64x2_t) -> [f64; 2] {
        unsafe {
            let mut arr = [0f64; 2];
            vst1q_f64(arr.as_mut_ptr(), simd_vec);
            arr
        }
    }

    #[inline]
    pub fn transmute4(simd_vec: float64x2x2_t) -> [f64; 4] {
        unsafe {
            let mut arr = [0f64; 4];
            vst1q_f64_x2(arr.as_mut_ptr(), simd_vec);
            arr
        }
    }

    struct HiLo {
        exp_hi: float64x2_t,
        exp_lo: float64x2_t,
        log2e: float64x2_t,
        ln2_hi: float64x2_t,
        ln2_lo: float64x2_t,
    }

    #[inline]
    fn hi_lo() -> HiLo {
        unsafe {
            HiLo {
                exp_hi: vdupq_n_f64(709.782712893384),
                exp_lo: vdupq_n_f64(-708.396418532264),
    
                log2e: vdupq_n_f64(1.4426950408889634074),
                ln2_hi: vdupq_n_f64(0.69314718055994528623),
                ln2_lo: vdupq_n_f64(2.3190428994635850965e-17),
            }
        }
    }

    pub fn simd_exp_maclaurin(mut x: float64x2_t) -> float64x2_t {
        unsafe {
            let HiLo { exp_hi, exp_lo, log2e, ln2_hi, ln2_lo } = hi_lo();

            let c0 = vdupq_n_f64(1.0);
            let c1 = vdupq_n_f64(1.0);
            let c2 = vdupq_n_f64(0.5);
            let c3 = vdupq_n_f64(0.166666666666666667);
            let c4 = vdupq_n_f64(0.041666666666666666);
            let c5 = vdupq_n_f64(0.008333333333333333);
            let c6 = vdupq_n_f64(0.001388888888888888);

            x = vminq_f64(x, exp_hi);
            x = vmaxq_f64(x, exp_lo);

            let mut fx = vfmaq_f64(vdupq_n_f64(0.0), x, log2e);
            let n = vcvtaq_s64_f64(fx); 
            fx = vcvtq_f64_s64(n);

            let mut r = vfmsq_f64(x, fx, ln2_hi);
            r = vfmsq_f64(r, fx, ln2_lo);

            // Evaluate polynomial using Horner's Method:
            // c0 + r*(c1 + r*(c2 + r*(c3 + r*(c4 + r*(c5 + r*c6)))))
            let mut y = vfmaq_f64(c5, r, c6);
            y = vfmaq_f64(c4, r, y);
            y = vfmaq_f64(c3, r, y);
            y = vfmaq_f64(c2, r, y);
            y = vfmaq_f64(c1, r, y);
            y = vfmaq_f64(c0, r, y);

            // Reconstruct e^x = y * 2^n
            let pow2n = vshlq_n_s64(vaddq_s64(n, vdupq_n_s64(1023)), 52);

            // Multiply the polynomial evaluation by 2^n via bitwise reinterpretation
            vmulq_f64(y, vreinterpretq_f64_s64(pow2n))
        }
    }

    pub fn simd_exp_remez(mut x: float64x2_t) -> float64x2_t {
        unsafe {
            let HiLo { exp_hi, exp_lo, log2e, ln2_hi, ln2_lo } = hi_lo();

            // Degree 11 Polynomial Coefficients
            // Max Error is ~5.7e-15
            let c0  = vdupq_n_f64(1.0);
            let c1  = vdupq_n_f64(1.0);
            let c2  = vdupq_n_f64(0.5);
            let c3  = vdupq_n_f64(0.16666666666666666667);
            let c4  = vdupq_n_f64(0.04166666666666666667);
            let c5  = vdupq_n_f64(0.00833333333333333333);
            let c6  = vdupq_n_f64(0.00138888888888888889);
            let c7  = vdupq_n_f64(0.00019841269841269841);
            let c8  = vdupq_n_f64(0.00002480158730158730);
            let c9  = vdupq_n_f64(0.00000275573192239859);
            let c10 = vdupq_n_f64(0.00000027557319223986);
            let c11 = vdupq_n_f64(0.00000002505210838544);

            x = vminq_f64(x, exp_hi);
            x = vmaxq_f64(x, exp_lo);

            let mut fx = vfmaq_f64(vdupq_n_f64(0.0), x, log2e);
            let n = vcvtaq_s64_f64(fx); 
            fx = vcvtq_f64_s64(n);

            let mut r = vfmsq_f64(x, fx, ln2_hi);
            r = vfmsq_f64(r, fx, ln2_lo);

            let mut y = vfmaq_f64(c10, r, c11);
            y = vfmaq_f64(c9, r, y);
            y = vfmaq_f64(c8, r, y);
            y = vfmaq_f64(c7, r, y);
            y = vfmaq_f64(c6, r, y);
            y = vfmaq_f64(c5, r, y);
            y = vfmaq_f64(c4, r, y);
            y = vfmaq_f64(c3, r, y);
            y = vfmaq_f64(c2, r, y);
            y = vfmaq_f64(c1, r, y);
            y = vfmaq_f64(c0, r, y);

            // Reconstruct e^x = y * 2^n
            let pow2n = vshlq_n_s64(vaddq_s64(n, vdupq_n_s64(1023)), 52);
            vmulq_f64(y, vreinterpretq_f64_s64(pow2n))
        }
    }
}
