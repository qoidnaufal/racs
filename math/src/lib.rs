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

pub fn softplus(x: f64, limit: f64) -> f64 {
    if x > limit {
        x
    } else if x < -limit {
        1e-12
    } else {
        x.exp().ln_1p()
    }
}

pub fn sigmoid(x: f64, limit: f64) -> f64 {
    if x > limit {
        1.0
    } else if x < -limit {
        1e-12
    } else {
        let e = x.exp();
        e / (1.0 + e)
    }
}

#[inline]
pub fn softplus_sigmoid(x: f64, limit: f64) -> (f64, f64) {
    if x > limit {
        (x, 1.0)
    } else if x < -limit {
        (1e-12, 1e-12)
    } else {
        let e = x.exp();
        (e.ln_1p(), e / (1.0 + e))
    }
}
#[cfg(target_feature = "neon")]
pub mod simd {
    use core::arch::aarch64::*;

    #[inline(always)]
    pub fn vmulq_f64x4(a: float64x2x2_t, b: float64x2x2_t) -> float64x2x2_t {
        unsafe { float64x2x2_t(vmulq_f64(a.0, b.0), vmulq_f64(a.1, b.1)) }
    }

    #[inline(always)]
    pub fn vmulq_f64x6(a: float64x2x3_t, b: float64x2x3_t) -> float64x2x3_t {
        unsafe { float64x2x3_t(vmulq_f64(a.0, b.0), vmulq_f64(a.1, b.1), vmulq_f64(a.2, b.2)) }
    }

    #[inline(always)]
    pub fn vmulq_f64x4x2(a: float64x2x2_t, b: float64x2_t) -> float64x2x2_t {
        unsafe { float64x2x2_t(vmulq_f64(a.0, b), vmulq_f64(a.1, b)) }
    }

    #[inline(always)]
    pub fn vdivq_f64x4(a: float64x2x2_t, b: float64x2x2_t) -> float64x2x2_t {
        unsafe { float64x2x2_t(vdivq_f64(a.0, b.0), vdivq_f64(a.1, b.1)) }
    }

    #[inline(always)]
    pub fn vdivq_f64x6(a: float64x2x3_t, b: float64x2x3_t) -> float64x2x3_t {
        unsafe { float64x2x3_t(vdivq_f64(a.0, b.0), vdivq_f64(a.1, b.1), vdivq_f64(a.2, b.2)) }
    }

    #[inline(always)]
    pub fn vdivq_f64x2x4(a: float64x2_t, b: float64x2x2_t) -> float64x2x2_t {
        unsafe { float64x2x2_t(vdivq_f64(a, b.0), vdivq_f64(a, b.1)) }
    }

    #[inline(always)]
    pub fn vsqrtq_f64x4(x: float64x2x2_t) -> float64x2x2_t {
        unsafe { float64x2x2_t(vsqrtq_f64(x.0), vsqrtq_f64(x.1)) }
    }

    #[inline(always)]
    pub fn vfmaq_f64x4(a: float64x2x2_t, b: float64x2x2_t, c: float64x2x2_t) -> float64x2x2_t {
        unsafe { float64x2x2_t(vfmaq_f64(a.0, b.0, c.0), vfmaq_f64(a.1, b.1, c.1)) }
    }

    #[inline(always)]
    pub fn vfmaq_f64x6(a: float64x2x3_t, b: float64x2x3_t, c: float64x2x3_t) -> float64x2x3_t {
        unsafe { float64x2x3_t(vfmaq_f64(a.0, b.0, c.0), vfmaq_f64(a.1, b.1, c.1), vfmaq_f64(a.2, b.2, c.2)) }
    }

    #[inline(always)]
    pub fn vfmsq_f64x4(a: float64x2x2_t, b: float64x2x2_t, c: float64x2x2_t) -> float64x2x2_t {
        unsafe { float64x2x2_t(vfmsq_f64(a.0, b.0, c.0), vfmsq_f64(a.1, b.1, c.1)) }
    }

    #[inline(always)]
    pub fn vfmsq_f64x6(a: float64x2x3_t, b: float64x2x3_t, c: float64x2x3_t) -> float64x2x3_t {
        unsafe { float64x2x3_t(vfmsq_f64(a.0, b.0, c.0), vfmsq_f64(a.1, b.1, c.1), vfmsq_f64(a.2, b.2, c.2)) }
    }

    #[inline(always)]
    pub fn vaddq_f64x4(a: float64x2x2_t, b: float64x2x2_t) -> float64x2x2_t {
        unsafe { float64x2x2_t(vaddq_f64(a.0, b.0), vaddq_f64(a.1, b.1)) }
    }

    #[inline(always)]
    pub fn vaddq_f64x6(a: float64x2x3_t, b: float64x2x3_t) -> float64x2x3_t {
        unsafe { float64x2x3_t(vaddq_f64(a.0, b.0), vaddq_f64(a.1, b.1), vaddq_f64(a.2, b.2)) }
    }

    #[inline(always)]
    pub fn vaddq_f64x4x2(a: float64x2x2_t, b: float64x2_t) -> float64x2x2_t {
        unsafe { float64x2x2_t(vaddq_f64(a.0, b), vaddq_f64(a.1, b)) }
    }

    #[inline(always)]
    pub fn vsubq_f64x4(a: float64x2x2_t, b: float64x2x2_t) -> float64x2x2_t {
        unsafe { float64x2x2_t(vsubq_f64(a.0, b.0), vsubq_f64(a.1, b.1)) }
    }

    #[inline(always)]
    pub fn vsubq_f64x6(a: float64x2x3_t, b: float64x2x3_t) -> float64x2x3_t {
        unsafe { float64x2x3_t(vsubq_f64(a.0, b.0), vsubq_f64(a.1, b.1), vsubq_f64(a.2, b.2)) }
    }

    #[inline(always)]
    pub fn vmaxq_f64x4x4(a: float64x2x2_t, b: float64x2x2_t) -> float64x2x2_t {
        unsafe { float64x2x2_t(vmaxq_f64(a.0, b.0), vmaxq_f64(a.1, b.1)) }
    }

    #[inline(always)]
    pub fn vmaxq_f64x6x2(a: float64x2x3_t, b: float64x2_t) -> float64x2x3_t {
        unsafe { float64x2x3_t(vmaxq_f64(a.0, b), vmaxq_f64(a.1, b), vmaxq_f64(a.2, b)) }
    }

    #[inline(always)]
    pub fn vmaxq_f64x4x2(a: float64x2x2_t, b: float64x2_t) -> float64x2x2_t {
        unsafe { float64x2x2_t(vmaxq_f64(a.0, b), vmaxq_f64(a.1, b)) }
    }

    #[inline(always)]
    pub fn vminq_f64x4x4(a: float64x2x2_t, b: float64x2x2_t) -> float64x2x2_t {
        unsafe { float64x2x2_t(vminq_f64(a.0, b.0), vminq_f64(a.1, b.1)) }
    }

    #[inline(always)]
    pub fn vminq_f64x4x2(a: float64x2x2_t, b: float64x2_t) -> float64x2x2_t {
        unsafe { float64x2x2_t(vminq_f64(a.0, b), vminq_f64(a.1, b)) }
    }

    #[inline(always)]
    pub fn vabdq_f64x4(a: float64x2x2_t, b: float64x2x2_t) -> float64x2x2_t {
        unsafe { float64x2x2_t(vabdq_f64(a.0, b.0), vabdq_f64(a.1, b.1)) }
    }

    #[inline(always)]
    pub fn vabsq_f64x4(x: float64x2x2_t) -> float64x2x2_t {
        unsafe { float64x2x2_t(vabsq_f64(x.0), vabsq_f64(x.1)) }
    }

    #[inline(always)]
    pub fn vnegq_f64x4(x: float64x2x2_t) -> float64x2x2_t {
        unsafe { float64x2x2_t(vnegq_f64(x.0), vnegq_f64(x.1)) }
    }

    #[inline(always)]
    pub fn vcltq_f64x4(a: float64x2x2_t, b: float64x2x2_t) -> uint64x2x2_t {
        unsafe { uint64x2x2_t(vcltq_f64(a.0, b.0), vcltq_f64(a.1, b.1)) }
    }

    #[inline(always)]
    pub fn vcgtq_f64x4(a: float64x2x2_t, b: float64x2x2_t) -> uint64x2x2_t {
        unsafe { uint64x2x2_t(vcgtq_f64(a.0, b.0), vcgtq_f64(a.1, b.1)) }
    }

    #[inline(always)]
    pub fn vandq_u64x4(a: uint64x2x2_t, b: uint64x2x2_t) -> uint64x2x2_t {
        unsafe { uint64x2x2_t(vandq_u64(a.0, b.0), vandq_u64(a.1, b.1)) }
    }

    #[inline(always)]
    pub fn transmute_f64x2(x: float64x2_t) -> [f64; 2] {
        unsafe {
            let mut arr = [0f64; 2];
            vst1q_f64(arr.as_mut_ptr(), x);
            arr
        }
    }

    #[inline(always)]
    pub fn transmute_f64x4(x: float64x2x2_t) -> [f64; 4] {
        unsafe {
            let mut arr = [0f64; 4];
            vst1q_f64_x2(arr.as_mut_ptr(), x);
            arr
        }
    }

    #[inline(always)]
    pub fn transmute_f64x6(x: float64x2x3_t) -> [f64; 6] {
        unsafe {
            let mut arr = [0f64; 6];
            vst1q_f64_x3(arr.as_mut_ptr(), x);
            arr
        }
    }

    #[inline(always)]
    pub fn transmute_u64x2(x: uint64x2_t) -> [u64; 2] {
        unsafe {
            let mut arr = [0u64; 2];
            vst1q_u64(arr.as_mut_ptr(), x);
            arr
        }
    }

    #[inline(always)]
    pub fn transmute_u64x4(x: uint64x2x2_t) -> [u64; 4] {
        unsafe {
            let mut arr = [0u64; 4];
            vst1q_u64_x2(arr.as_mut_ptr(), x);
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

    #[inline(always)]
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

    #[inline(always)]
    pub fn simd_exp_x4(x: float64x2x2_t) -> float64x2x2_t {
        float64x2x2_t(simd_exp_x2(x.0), simd_exp_x2(x.1))
    }

    /// 11 degree polynomial
    /// Max Error is ~5.7e-15
    #[inline(always)]
    pub fn simd_exp_x2(mut x: float64x2_t) -> float64x2_t {
        unsafe {
            let HiLo { exp_hi, exp_lo, log2e, ln2_hi, ln2_lo } = hi_lo();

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

            let pow2n = vshlq_n_s64(vaddq_s64(n, vdupq_n_s64(1023)), 52);
            vmulq_f64(y, vreinterpretq_f64_s64(pow2n))
        }
    }

    /// 6 degree polynomial
    #[inline(always)]
    pub fn simd_fast_exp_x2(mut x: float64x2_t) -> float64x2_t {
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

            let pow2n = vshlq_n_s64(vaddq_s64(n, vdupq_n_s64(1023)), 52);
            vmulq_f64(y, vreinterpretq_f64_s64(pow2n))
        }
    }

    struct LnConstants {
        ln2_hi: float64x2_t,
        ln2_lo: float64x2_t,
        sqrt2: float64x2_t,
    }

    #[inline(always)]
    fn ln_constants() -> LnConstants {
        unsafe {
            LnConstants {
                ln2_hi: vdupq_n_f64(0.69314718055994528623),
                ln2_lo: vdupq_n_f64(2.3190428994635850965e-17),
                sqrt2: vdupq_n_f64(1.4142135623730950488),
            }
        }
    }

    #[inline(always)]
    pub fn simd_ln_x2(x: float64x2_t) -> float64x2_t {
        unsafe {
            let LnConstants { ln2_hi, ln2_lo, sqrt2 } = ln_constants();

            let zero = vdupq_n_f64(0.0);
            let inf = vdupq_n_f64(f64::INFINITY);
            
            let is_lt_zero = vcltq_f64(x, zero);
            let is_zero = vceqq_f64(x, zero);
            let is_inf = vceqq_f64(x, inf);

            // Extract Exponent and Mantissa using bit manipulation
            let x_u = vreinterpretq_u64_f64(x);
            
            // Extract integer exponent: e = (x_bits >> 52) - 1023
            let e_int = vsubq_s64(
                vreinterpretq_s64_u64(vshrq_n_u64(x_u, 52)),
                vdupq_n_s64(1023),
            );

            // Force mantissa bits to represent a float in [1.0, 2.0)
            let mantissa_mask = vdupq_n_u64(0x000FFFFFFFFFFFFF);
            let exp_bias = vdupq_n_u64(0x3FF0000000000000);
            let m_u = vorrq_u64(vandq_u64(x_u, mantissa_mask), exp_bias);
            let mut m = vreinterpretq_f64_u64(m_u);

            // Map m from [1.0, 2.0) to [sqrt(2)/2, sqrt(2)) to speed up convergence.
            let mask_gt_sqrt2 = vcgtq_f64(m, sqrt2);

            // If m > sqrt(2), we halve m and add 1 to the exponent
            m = vbslq_f64(mask_gt_sqrt2, vmulq_f64(m, vdupq_n_f64(0.5)), m);
            
            // SIMD trick: mask_gt_sqrt2 is all 1s (-1 as s64) when true. 
            // Subtracting -1 adds 1 to the exponent.
            let e_adj = vsubq_s64(e_int, vreinterpretq_s64_u64(mask_gt_sqrt2));
            let e_float = vcvtq_f64_s64(e_adj);

            // Compute Substitution: s = (m - 1) / (m + 1)
            let one = vdupq_n_f64(1.0);
            let s = vdivq_f64(vsubq_f64(m, one), vaddq_f64(m, one));
            let z = vmulq_f64(s, s); // z = s^2

            // Polynomial Evaluation (Horner's Method)
            // Taylor series coefficients for ln((1+s)/(1-s))
            let c1 = vdupq_n_f64(0.6666666666666666); // 2/3
            let c2 = vdupq_n_f64(0.4000000000000000); // 2/5
            let c3 = vdupq_n_f64(0.2857142857142857); // 2/7
            let c4 = vdupq_n_f64(0.2222222222222222); // 2/9
            let c5 = vdupq_n_f64(0.1818181818181818); // 2/11
            let c6 = vdupq_n_f64(0.1538461538461538); // 2/13
            let c7 = vdupq_n_f64(0.1333333333333333); // 2/15
            let c8 = vdupq_n_f64(0.1176470588235294); // 2/17
            let c9 = vdupq_n_f64(0.1052631578947368); // 2/19

            let mut r = vfmaq_f64(c8, c9, z);
            r = vfmaq_f64(c7, r, z);
            r = vfmaq_f64(c6, r, z);
            r = vfmaq_f64(c5, r, z);
            r = vfmaq_f64(c4, r, z);
            r = vfmaq_f64(c3, r, z);
            r = vfmaq_f64(c2, r, z);
            r = vfmaq_f64(c1, r, z);

            // ln(m) = 2s + s * z * R(z)
            let mut ln_m = vmulq_f64(s, vdupq_n_f64(2.0));
            ln_m = vfmaq_f64(ln_m, vmulq_f64(s, z), r);

            // ln(x) = e * ln(2) + ln(m)
            let mut res = vmulq_f64(e_float, ln2_hi);
            res = vfmaq_f64(res, e_float, ln2_lo);
            res = vaddq_f64(res, ln_m);

            // Apply Edge Cases Masks
            let nan = vdupq_n_f64(f64::NAN);
            let neg_inf = vdupq_n_f64(f64::NEG_INFINITY);

            res = vbslq_f64(is_inf, inf, res);
            res = vbslq_f64(is_zero, neg_inf, res);
            res = vbslq_f64(is_lt_zero, nan, res);

            res
        }
    }

    #[inline(always)]
    pub fn simd_ln1p_x2(x: float64x2_t) -> float64x2_t {
        unsafe {
            let one = vdupq_n_f64(1.0);
            let u = vaddq_f64(one, x);
            let ln_u = simd_ln_x2(u);
            let u_m1 = vsubq_f64(u, one);
            let is_degenerate = vceqq_f64(u_m1, vdupq_n_f64(0.0));
            let ratio = vdivq_f64(vmulq_f64(ln_u, x), u_m1);
            vbslq_f64(is_degenerate, x, ratio)
        }
    }

    #[inline(always)]
    pub fn simd_ln1p_x4(x: float64x2x2_t) -> float64x2x2_t {
        float64x2x2_t(simd_ln1p_x2(x.0), simd_ln1p_x2(x.1))
    }

    #[inline(always)]
    pub fn softplus_simd2(x: float64x2_t, limit: f64, floor: f64) -> float64x2_t {
        unsafe {
            let exp_limit = vdupq_n_f64(limit);
            let neg_exp_limit = vdupq_n_f64(-limit);
            let floor = vdupq_n_f64(floor);

            let mask_gt = vcgtq_f64(x, exp_limit);
            let mask_lt = vcltq_f64(x, neg_exp_limit);

            let e = simd_exp_x2(x);
            let softplus = simd_ln1p_x2(e);
            let lower_select = vbslq_f64(mask_lt, floor, softplus);
            vbslq_f64(mask_gt, x, lower_select)
        }
    }

    #[inline(always)]
    pub fn sigmoid_simd2(x: float64x2_t, limit: f64, floor: f64) -> float64x2_t {
        unsafe {
            let exp_limit = vdupq_n_f64(limit);
            let neg_exp_limit = vdupq_n_f64(-limit);
            let one = vdupq_n_f64(1.0);
            let floor = vdupq_n_f64(floor);

            let mask_gt = vcgtq_f64(x, exp_limit);
            let mask_lt = vcltq_f64(x, neg_exp_limit);

            let e = simd_exp_x2(x);
            let sigmoid = vdivq_f64(e, vaddq_f64(one, e));
            let lower_select = vbslq_f64(mask_lt, floor, sigmoid);
            vbslq_f64(mask_gt, one, lower_select)
        }
    }

    #[inline(always)]
    pub fn simd_softplus_sigmoid_x2(
        x: float64x2_t,
        floor: float64x2_t,
        limit: f64,
    ) -> (float64x2_t, float64x2_t) {
        unsafe {
            let exp_limit = vdupq_n_f64(limit);
            let neg_exp_limit = vdupq_n_f64(-limit);
            let one = vdupq_n_f64(1.0);

            let mask_hi = vcgtq_f64(x, exp_limit);
            let mask_lo = vcltq_f64(x, neg_exp_limit);
            let e = simd_exp_x2(x);

            let softplus = {
                let softplus = simd_ln1p_x2(e);
                let select_lo = vbslq_f64(mask_lo, floor, softplus);
                vbslq_f64(mask_hi, x, select_lo)
            };

            let sigmoid = {
                let sigmoid = vdivq_f64(e, vaddq_f64(one, e));
                let select_lo = vbslq_f64(mask_lo, floor, sigmoid);
                vbslq_f64(mask_hi, one, select_lo)
            };

            (softplus, sigmoid)
        }
    }

    #[inline(always)]
    pub fn simd_softplus_sigmoid_x4(
        x: float64x2x2_t,
        floor: float64x2_t,
        limit: f64,
    ) -> (float64x2x2_t, float64x2x2_t) {
        let (softplus0, sigmoid0) = simd_softplus_sigmoid_x2(x.0, floor, limit);
        let (softplus1, sigmoid1) = simd_softplus_sigmoid_x2(x.1, floor, limit);
        (float64x2x2_t(softplus0, softplus1), float64x2x2_t(sigmoid0, sigmoid1))
    }

    #[inline(always)]
    pub fn simd_softplus_sigmoid_x6(
        x: float64x2x3_t,
        floor: float64x2_t,
        limit: f64,
    ) -> (float64x2x3_t, float64x2x3_t) {
        let (softplus0, sigmoid0) = simd_softplus_sigmoid_x2(x.0, floor, limit);
        let (softplus1, sigmoid1) = simd_softplus_sigmoid_x2(x.1, floor, limit);
        let (softplus2, sigmoid2) = simd_softplus_sigmoid_x2(x.2, floor, limit);
        (float64x2x3_t(softplus0, softplus1, softplus2), float64x2x3_t(sigmoid0, sigmoid1, sigmoid2))
    }
}
