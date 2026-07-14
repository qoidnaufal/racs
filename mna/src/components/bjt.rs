#[cfg(target_feature = "neon")]
use core::arch::aarch64::*;
use core::cell::Cell;

#[cfg(target_feature = "neon")]
use math::simd::NeonContainer;

use super::diode::*;

pub const G_MIN: f64 = 1e-12;

pub struct BjtDevices<const N: usize> {
    pub models: [BjtModel; N],
    v_be_crit: [f64; N],
    v_bc_crit: [f64; N],
    v_be_prev: Cell<[f64; N]>,
    v_bc_prev: Cell<[f64; N]>,
}

impl<const N: usize> BjtDevices<N> {
    pub fn new(models: [BjtModel; N]) -> Self {
        let v_be_crit = models.map(|q| q.params().v_be_crit());
        let v_bc_crit = models.map(|q| q.params().v_bc_crit());

        Self {
            models,
            v_be_crit,
            v_bc_crit,
            v_be_prev: Cell::new([0f64; N]),
            v_bc_prev: Cell::new([0f64; N]),
        }
    }

    pub fn ebers_moll_params(&self) -> EbersMollParams<N> {
        EbersMollParams::new(self.models)
    }

    pub fn set_device(&mut self, model: BjtModel, idx: usize) {
        let params = model.params();
        self.models[idx] = model;
        self.v_be_crit[idx] = v_crit(params.vt_nf, params.i_s);
        self.v_bc_crit[idx] = v_crit(params.vt_nr, params.i_s);
        self.v_be_prev.get_mut()[idx] = 0.0;
        self.v_bc_prev.get_mut()[idx] = 0.0;
    }

    #[inline]
    fn get_v_be_prev_at(&self, idx: usize) -> f64 {
        unsafe { *(self.v_be_prev.as_ptr() as *mut f64).add(idx) }
    }

    #[inline]
    fn get_v_bc_prev_at(&self, idx: usize) -> f64 {
        unsafe { *(self.v_bc_prev.as_ptr() as *mut f64).add(idx) }
    }

    #[inline]
    fn v_be_prev_ptr(&self) -> *mut f64 {
        self.v_be_prev.as_ptr() as *mut f64
    }

    #[inline]
    fn v_bc_prev_ptr(&self) -> *mut f64 {
        self.v_bc_prev.as_ptr() as *mut f64
    }

    #[inline]
    fn set_v_be_prev(&self, v_be: f64, idx: usize) {
        unsafe { *self.v_be_prev_ptr().add(idx) = v_be }
    }

    #[inline]
    fn set_v_bc_prev(&self, v_bc: f64, idx: usize) {
        unsafe { *self.v_bc_prev_ptr().add(idx) = v_bc }
    }
}

impl BjtDevices<4> {

    pub fn gummel_poon_params(&self) -> GummelPoonParams<4> {
        GummelPoonParams::new(self.models)
    }
}

#[derive(Clone, Copy)]
pub enum BjtModel {
    MPSA63,
    MPSA70,
    MPSA20,
    QMPSA20,
}

impl BjtModel {
    #[inline(always)]
    pub const fn params(self) -> &'static Params {
        match self {
            Self::MPSA63 => &MPSA63,
            Self::MPSA70 => &MPSA70,
            Self::MPSA20 => &MPSA20,
            Self::QMPSA20 => &QMPSA20,
        }
    }

    pub const fn sign(self) -> f64 {
        self.params().polarity.sign()
    }

    pub const fn cjc(self) -> f64 {
        match self {
            Self::MPSA63 => 6.96e-12,
            Self::MPSA70 => 8.7e-12,
            Self::MPSA20 => 4.1e-12,
            Self::QMPSA20 => 4e-12,
        }
    }

    pub const fn cje(self) -> f64 {
        match self {
            Self::MPSA63 => 132e-12,
            Self::MPSA70 => 11.8e-12,
            Self::MPSA20 => 13.05e-12,
            Self::QMPSA20 => 1.3e-11,
        }
    }

    pub const fn rb(self) -> f64 {
        match self {
            BjtModel::MPSA63 => 3.2,
            BjtModel::MPSA70 => 2.2,
            BjtModel::MPSA20 => 9.0,
            BjtModel::QMPSA20 => 0.56,
        }
    }

    pub const fn rc(self) -> f64 {
        match self {
            BjtModel::MPSA63 => 0.32,
            BjtModel::MPSA70 => 2.251,
            BjtModel::MPSA20 => 1.445,
            BjtModel::QMPSA20 => 0.25,
        }
    }

    pub const fn re(self) -> f64 {
        match self {
            BjtModel::MPSA63 => 0.8,
            BjtModel::MPSA70 => 0.3,
            BjtModel::MPSA20 => 0.35,
            BjtModel::QMPSA20 => 0.6,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Polarity {
    Npn,
    Pnp,
}

impl Polarity {
    pub const fn sign(self) -> f64 {
        match self {
            Polarity::Npn => 1.0,
            Polarity::Pnp => -1.0,
        }
    }
}

pub struct Params {
    pub polarity: Polarity,
    /// Transport saturation Current
    pub i_s: f64,
    /// Forward Current gain
    pub beta_f: f64,
    /// Reverse Current gain
    pub beta_r: f64,
    /// Forward early Voltage
    pub va_f: f64,
    /// Reverse early Voltage
    pub va_r: f64,
    /// Forward knee Current
    pub ikf: f64,
    /// Reverse knee Current
    pub ikr: f64,
    /// Base-emitter saturation Current
    pub is_be: f64,
    /// Base-collector saturation Current
    pub is_bc: f64,

    vt_nf: f64,
    vt_nr: f64,
    vt_nc: f64,
    vt_ne: f64,
}

impl Params {
    fn v_be_crit(&self) -> f64 {
        v_crit(self.vt_nf, self.i_s)
    }

    fn v_bc_crit(&self) -> f64 {
        v_crit(self.vt_nr, self.i_s)
    }
}

/// MPSA63 PNP Darlington
/// + XTB=1.5 VJE=.74 MJE=.45 VJC=1.1 MJC=.24 TF=60.3N TR=2.6U
pub const MPSA63: Params = Params {
    polarity: Polarity::Pnp,
    i_s: 600e-15,
    beta_f: 255.0,
    beta_r: 4.0,
    va_f: 98.6,
    va_r: 40.0,
    ikf: 0.24,
    ikr: 0.36,
    is_be: 14.8e-12,
    is_bc: 0.0,

    vt_nf: VT * 1.0,
    vt_nr: VT * 1.0,
    vt_nc: VT * 2.0,
    vt_ne: VT * 2.0,
};

/// MPSA70 PNP
/// + XTI=3.300 XTB=1.600 VJE=1.0 VJC=0.900 RBM=1.500 IRB=0.100E-3
/// + XCJC=0.650 FC=0.750 MJE=0.435 MJC=0.600
/// + TF=0.600E-9 TR=2.604E-9 PTF=1.0 ITF=0.314 VTF=2.0 XTF=6.500
/// + EG=1.110 KF=1E-9 AF=1
pub const MPSA70: Params = Params {
    polarity: Polarity::Pnp,
    i_s: 28.0e-15,
    beta_f: 284.436,
    beta_r: 4.8,
    va_f: 43.0,
    va_r: 6.96,
    ikf: 0.380,
    ikr: 0.932,
    is_be: 24.903e-15,
    is_bc: 0.125e-12,

    vt_nf: VT * 1.0,
    vt_nr: VT * 1.005,
    vt_nc: VT * 2.074,
    vt_ne: VT * 2.234,
};

/// MPSA20 NPN
/// + XTI=3.200 XTB=1.400 VJE=0.690 VJC=0.750 RBM=4.500 IRB=0.100E-3
/// + XCJC=0.650 FC=0.750 MJE=0.375 MJC=0.420
/// + TF=0.620E-9 TR=50.72E-9 PTF=1.0 ITF=0.720 VTF=1.0 XTF=68.0
/// + EG=1.110 KF=1E-9 AF=1
/// + VCEO=40 ICRATING=100M
pub const MPSA20: Params = Params {
    polarity: Polarity::Npn,
    i_s: 45.0e-15,
    beta_f: 516.544,
    beta_r: 7.745,
    va_f: 74.0,
    va_r: 14.0,
    ikf: 0.708,
    ikr: 1.0,
    is_be: 55.668e-15,
    is_bc: 1.084e-12,

    vt_nf: VT * 1.010,
    vt_nr: VT * 1.015,
    vt_nc: VT * 4.063,
    vt_ne: VT * 2.567,
};

/// QMPSA20 NPN
/// + TF=6.4E-10 VJC=0.54 TR=5.072E-8
pub const QMPSA20: Params = Params {
    polarity: Polarity::Npn,
    i_s: 1.8e-14,
    beta_f: 400.0,
    beta_r: 35.5,
    va_f: 80.0,
    va_r: 12.5,
    ikf: 0.14,
    ikr: 0.03,
    is_be: 5e-14,
    is_bc: 1.72e-13,

    vt_nf: VT * 0.9955,
    vt_nr: VT * 1.005,
    vt_nc: VT * 1.27,
    vt_ne: VT * 1.46,
};

// =========================================================================
// Gummel-Poon
// =========================================================================

pub struct GummelPoonOutput {
    /// Ibe - g_pi * Vbe
    pub i_be_eq: f64,
    /// Ibc - g_mu * Vbc
    pub i_bc_eq: f64, // maybe not necessary?
    /// It - g_m * Vbe - g_o * Vce
    pub i_ce_eq: f64,

    /// dIbc/dV_bc
    pub g_mu: f64,
    /// dIbe/dV_be
    pub g_pi: f64,
    /// dIt/dVce
    pub g_o: f64,
    /// dIt/dVbe
    pub g_m: f64,

    // --- for pnjlim ---
    pub v_be: f64,
    pub v_bc: f64,
}

impl Params {
    pub fn sign(&self) -> f64 {
        self.polarity.sign()
    }
}

impl<const N: usize> BjtDevices<N> {
    #[inline]
    pub fn gummel_poon(&self, v_b: f64, v_c: f64, v_e: f64, idx: usize) -> GummelPoonOutput {
        self.models[idx].gummel_poon_inner(
            v_b - v_e,
            v_c - v_e,
            self.v_be_crit[idx],
            self.v_bc_crit[idx],
            self.get_v_be_prev_at(idx),
            self.get_v_bc_prev_at(idx),
        )
    }
}

impl BjtModel {
    #[inline(always)]
    fn gummel_poon_inner(
        &self,
        v_be_nodal: f64,
        v_ce_nodal: f64,
        v_be_crit: f64,
        v_bc_crit: f64,
        v_be_prev: f64,
        v_bc_prev: f64,
    ) -> GummelPoonOutput {
        let params = self.params();
        let sign = params.sign();

        let v_be = v_be_nodal * sign;
        let v_ce = v_ce_nodal * sign;
        let v_bc = v_be - v_ce;

        let v_be = pnjlim(v_be, v_be_prev, v_be_crit, params.vt_nf);
        let v_bc = pnjlim(v_bc, v_bc_prev, v_bc_crit, params.vt_nr);

        let (i_f, g_if) = calc_i_g(v_be, params.vt_nf, params.i_s);
        let (i_r, g_ir) = calc_i_g(v_bc, params.vt_nr, params.i_s);

        let q1 = 1.0 / (1.0 - v_be / params.va_r - v_bc / params.va_f).max(G_MIN);
        let q2 = i_f / params.ikf + i_r / params.ikr;
        let inner = q2.mul_add(4.0, 1.0);
        let sqrt = inner.sqrt();
        let qb = q1 / 2.0 * (1.0 + sqrt);

        let i_bei = i_f / params.beta_f;
        let i_bci = i_r / params.beta_r;
        let i_t = (i_f - i_r) / qb;

        let g_bei = g_if / params.beta_f;
        let g_bci = g_ir / params.beta_r;

        let (i_ben, g_ben) = calc_i_g(v_be, params.vt_ne, params.is_be);

        let i_be = i_bei + i_ben;
        let g_pi = (g_bei + g_ben).max(G_MIN);

        let (i_bcn, g_bcn) = calc_i_g(v_bc, params.vt_nc, params.is_bc);

        let i_bc = i_bci + i_bcn;
        let g_mu = (g_bci + g_bcn).max(G_MIN);

        let dqb_dvbe = q1 * (qb / params.va_r + g_if / (params.ikf * sqrt));
        let dqb_dvbc = q1 * (qb / params.va_f + g_ir / (params.ikr * sqrt));

        let g_o_raw = 1.0 / qb * dqb_dvbc.mul_add(i_t, g_ir);
        let g_o = g_o_raw.max(G_MIN);
        let g_m = 1.0 / qb * (g_if - i_t * dqb_dvbe) - g_o_raw;

        let i_be_eq = (i_be - g_pi * v_be) * sign;
        let i_bc_eq = (i_bc - g_mu * v_bc) * sign;
        let i_ce_eq = (i_t - g_m * v_be - g_o * v_ce) * sign;

        GummelPoonOutput {
            i_be_eq,
            i_bc_eq,
            i_ce_eq,
            g_mu,
            g_pi,
            g_o,
            g_m,
            v_be,
            v_bc,
        }
    }
}

// =========================================================================
// Gummel-Poon Simd Params
// =========================================================================

pub struct GummelPoonParams<const N: usize> {
    sign: [f64; N],
    i_s: [f64; N],
    beta_f: [f64; N],
    beta_r: [f64; N],
    va_f: [f64; N],
    va_r: [f64; N],
    ikf: [f64; N],
    ikr: [f64; N],
    is_be: [f64; N],
    is_bc: [f64; N],

    vt_nf: [f64; N],
    vt_nr: [f64; N],
    vt_nc: [f64; N],
    vt_ne: [f64; N],
}

#[cfg(target_feature = "neon")]
struct NeonParamsGP<T: NeonContainer> {
    sign: T,
    i_s: T,
    beta_f: T,
    beta_r: T,
    va_f: T,
    va_r: T,
    ikf: T,
    ikr: T,
    is_be: T,
    is_bc: T,

    vt_nf: T,
    vt_nr: T,
    vt_nc: T,
    vt_ne: T,
}

impl<const N: usize> GummelPoonParams<N> {
    pub fn new(models: [BjtModel; N]) -> Self {
        let mut this = Self {
            sign: [0f64; N],
            i_s: [0f64; N],
            beta_f: [0f64; N],
            beta_r: [0f64; N],
            va_f: [0f64; N],
            va_r: [0f64; N],
            ikf: [0f64; N],
            ikr: [0f64; N],
            is_be: [0f64; N],
            is_bc: [0f64; N],
            vt_nf: [0f64; N],
            vt_nr: [0f64; N],
            vt_nc: [0f64; N],
            vt_ne: [0f64; N],
        };

        models.iter().enumerate().for_each(|(i, model)| {
            let params = model.params();
            this.sign[i] = params.sign();
            this.i_s[i] = params.i_s;
            this.beta_f[i] = params.beta_f;
            this.beta_r[i] = params.beta_r;
            this.va_f[i] = params.va_f;
            this.va_r[i] = params.va_r;
            this.ikf[i] = params.ikf;
            this.ikr[i] = params.ikr;
            this.is_be[i] = params.is_be;
            this.is_bc[i] = params.is_bc;
            this.vt_nf[i] = params.vt_nf;
            this.vt_nr[i] = params.vt_nr;
            this.vt_nc[i] = params.vt_nc;
            this.vt_ne[i] = params.vt_ne;
        });

        this
    }

    #[inline]
    #[cfg(target_feature = "neon")]
    fn as_neon_params<T: NeonContainer>(&self) -> NeonParamsGP<T> {
        NeonParamsGP {
            sign: T::load_slice(&self.sign),
            i_s: T::load_slice(&self.i_s),
            beta_f: T::load_slice(&self.beta_f),
            beta_r: T::load_slice(&self.beta_r),
            va_f: T::load_slice(&self.va_f),
            va_r: T::load_slice(&self.va_r),
            ikf: T::load_slice(&self.ikf),
            ikr: T::load_slice(&self.ikr),
            is_be: T::load_slice(&self.is_be),
            is_bc: T::load_slice(&self.is_bc),
            vt_nf: T::load_slice(&self.vt_nf),
            vt_nr: T::load_slice(&self.vt_nr),
            vt_nc: T::load_slice(&self.vt_nc),
            vt_ne: T::load_slice(&self.vt_ne),
        }
    }
}

// =========================================================================
// Neon simd Gummel-Poon
// =========================================================================

pub struct SimdGummelPoonOutput<const N: usize> {
    /// Ibe - g_pi * Vbe
    pub i_be_eq: [f64; N],
    /// Ibc - g_mu * Vbc
    pub i_bc_eq: [f64; N],
    /// It - g_m * Vbe - g_o * Vce
    pub i_ce_eq: [f64; N],

    /// dIbc/dV_bc
    pub g_mu: [f64; N],
    /// dIbe/dV_be
    pub g_pi: [f64; N],
    /// dIt/dVce
    pub g_o: [f64; N],
    /// dIt/dVbe
    pub g_m: [f64; N],
}

#[cfg(target_feature = "neon")]
impl SimdGummelPoonOutput<4> {
    #[inline(always)]
    pub fn calc4(
        devices: &BjtDevices<4>,
        params: &GummelPoonParams<4>,
        v_b: [f64; 4],
        v_c: [f64; 4],
        v_e: [f64; 4],
    ) -> SimdGummelPoonOutput<4> {
        unsafe {
            let params = params.as_neon_params();

            let v_b_vec = vld1q_f64_x2(v_b.as_ptr());
            let v_c_vec = vld1q_f64_x2(v_c.as_ptr());
            let v_e_vec = vld1q_f64_x2(v_e.as_ptr());

            let v_be = math::simd::vmulq_f64x4(params.sign, math::simd::vsubq_f64x4(v_b_vec, v_e_vec));
            let v_ce = math::simd::vmulq_f64x4(params.sign, math::simd::vsubq_f64x4(v_c_vec, v_e_vec));
            let v_bc = math::simd::vsubq_f64x4(v_be, v_ce);

            Self::simd_4_inner(
                params,
                v_be,
                v_ce,
                v_bc,
                vld1q_f64_x2(devices.v_be_crit.as_ptr()),
                vld1q_f64_x2(devices.v_bc_crit.as_ptr()),
                devices.v_be_prev_ptr(),
                devices.v_bc_prev_ptr(),
            )
        }
    }

    #[inline]
    fn simd_4_inner(
        params: NeonParamsGP<float64x2x2_t>,
        v_be: float64x2x2_t,
        v_ce: float64x2x2_t,
        v_bc: float64x2x2_t,
        v_be_crit: float64x2x2_t,
        v_bc_crit: float64x2x2_t,
        v_be_prev: *mut f64,
        v_bc_prev: *mut f64,
    ) -> SimdGummelPoonOutput<4> {
        unsafe {
            let one = vdupq_n_f64(1.0);
            let two = vdupq_n_f64(2.0);
            let four = vdupq_n_f64(4.0);
            let g_min = vdupq_n_f64(G_MIN); // 1e-12

            let v_be = simd_pnjlim_x4(v_be, vld1q_f64_x2(v_be_prev), v_be_crit, params.vt_nf);
            let v_bc = simd_pnjlim_x4(v_bc, vld1q_f64_x2(v_bc_prev), v_bc_crit, params.vt_nr);

            let (i_f, g_if) = simd_calc_i_g_x4(v_be, params.vt_nf, params.i_s);
            let (i_r, g_ir) = simd_calc_i_g_x4(v_bc, params.vt_nr, params.i_s);

            let denom = float64x2x2_t(
                vsubq_f64(vsubq_f64(one, vdivq_f64(v_be.0, params.va_r.0)), vdivq_f64(v_bc.0, params.va_f.0)),
                vsubq_f64(vsubq_f64(one, vdivq_f64(v_be.1, params.va_r.1)), vdivq_f64(v_bc.1, params.va_f.1)),
            );
            let q_1 = math::simd::vdivq_f64x2x4(one, math::simd::vmaxq_f64x4x2(denom, g_min));
            let q_2 = math::simd::vaddq_f64x4(
                math::simd::vdivq_f64x4(i_f, params.ikf),
                math::simd::vdivq_f64x4(i_r, params.ikr)
            );
            let inner = float64x2x2_t(vfmaq_f64(one, q_2.0, four), vfmaq_f64(one, q_2.1, four));
            let sqrt = math::simd::vsqrtq_f64x4(math::simd::vmaxq_f64x4x2(inner, vdupq_n_f64(0.0)));
            let qb = float64x2x2_t(
                vmulq_f64(vdivq_f64(q_1.0, two), vaddq_f64(one, sqrt.0)),
                vmulq_f64(vdivq_f64(q_1.1, two), vaddq_f64(one, sqrt.1)),
            );

            let i_bei = math::simd::vdivq_f64x4(i_f, params.beta_f);
            let i_bci = math::simd::vdivq_f64x4(i_r, params.beta_r);
            let i_t = math::simd::vdivq_f64x4(math::simd::vsubq_f64x4(i_f, i_r), qb);

            let g_bei = math::simd::vdivq_f64x4(g_if, params.beta_f);
            let g_bci = math::simd::vdivq_f64x4(g_ir, params.beta_r);

            let (i_ben, g_ben) = simd_calc_i_g_x4(v_be, params.vt_ne, params.is_be);
            let (i_bcn, g_bcn) = simd_calc_i_g_x4(v_bc, params.vt_nc, params.is_bc);

            let i_be = math::simd::vaddq_f64x4(i_bei, i_ben);
            let g_pi = math::simd::vmaxq_f64x4x2(math::simd::vaddq_f64x4(g_bei, g_ben), g_min);

            let i_bc = math::simd::vaddq_f64x4(i_bci, i_bcn);
            let g_mu = math::simd::vmaxq_f64x4x2(math::simd::vaddq_f64x4(g_bci, g_bcn), g_min);

            let dqb_dvbe = math::simd::vmulq_f64x4(
                q_1,
                math::simd::vaddq_f64x4(
                    math::simd::vdivq_f64x4(qb, params.va_r),
                    math::simd::vdivq_f64x4(g_if, math::simd::vmulq_f64x4(params.ikf, sqrt))
                )
            );
            let dqb_dvbc = math::simd::vmulq_f64x4(
                q_1,
                math::simd::vaddq_f64x4(
                    math::simd::vdivq_f64x4(qb, params.va_f),
                    math::simd::vdivq_f64x4(g_ir, math::simd::vmulq_f64x4(params.ikr, sqrt))
                )
            );

            let g_o_raw = math::simd::vdivq_f64x4(math::simd::vfmaq_f64x4(g_ir, i_t, dqb_dvbc), qb);
            let g_o = math::simd::vmaxq_f64x4x2(g_o_raw, g_min);
            let g_m = math::simd::vsubq_f64x4(
                math::simd::vdivq_f64x4(math::simd::vfmsq_f64x4(g_if, i_t, dqb_dvbe), qb),
                g_o_raw
            );

            let i_be_eq = math::simd::transmute_f64x4(
                math::simd::vmulq_f64x4(math::simd::vfmsq_f64x4(i_be, g_pi, v_be), params.sign)
            );

            let i_bc_eq = math::simd::transmute_f64x4(
                math::simd::vmulq_f64x4(math::simd::vfmsq_f64x4(i_bc, g_mu, v_bc), params.sign)
            );

            let i_ce_eq = math::simd::transmute_f64x4(
                math::simd::vmulq_f64x4(
                    math::simd::vfmsq_f64x4(
                        math::simd::vfmsq_f64x4(i_t, g_m, v_be),
                        g_o,
                        v_ce,
                    ),
                    params.sign
                )
            );

            let g_mu = math::simd::transmute_f64x4(g_mu);
            let g_pi = math::simd::transmute_f64x4(g_pi);
            let g_o = math::simd::transmute_f64x4(g_o);
            let g_m = math::simd::transmute_f64x4(g_m);

            vst1q_f64_x2(v_be_prev, v_be);
            vst1q_f64_x2(v_bc_prev, v_bc);

            SimdGummelPoonOutput {
                i_be_eq,
                i_bc_eq,
                i_ce_eq,
                g_mu,
                g_pi,
                g_o,
                g_m,
            }
        }
    }
}

// =========================================================================
// Ebers-Moll
// =========================================================================

pub struct EbersMoll {
    pub ic_eq: f64,
    pub ib_eq: f64,

    /// dIc/dVbe
    pub g_m: f64,
    /// dIb/dVbe
    pub g_pi: f64,
    /// dIb/dVbc
    pub g_mu: f64,
    /// dIc/dVbc
    pub g_mr: f64,

    pub det_inv: f64,
}

impl<const N: usize> BjtDevices<N> {
    #[inline]
    pub fn ebers_moll(&self, v_b: f64, v_c: f64, v_e: f64, idx: usize) -> EbersMoll {
        let (output, v_be, v_bc) = self.models[idx].ebers_moll_inner(
            v_b - v_e,
            v_c - v_e,
            self.v_be_crit[idx],
            self.v_bc_crit[idx],
            self.get_v_be_prev_at(idx),
            self.get_v_bc_prev_at(idx),
        );

        self.set_v_be_prev(v_be, idx);
        self.set_v_bc_prev(v_bc, idx);

        output
    }
}

impl BjtModel {
    #[inline]
    fn ebers_moll_inner(
        &self,
        v_be_nodal: f64,
        v_ce_nodal: f64,
        v_be_crit: f64,
        v_bc_crit: f64,
        v_be_prev: f64,
        v_bc_prev: f64,
    ) -> (EbersMoll, f64, f64) {
        let params = self.params();
        let sign = params.sign();

        let v_be = v_be_nodal * sign;
        let v_bc = v_be - v_ce_nodal * sign;

        let v_be = pnjlim(v_be, v_be_prev, v_be_crit, params.vt_nf);
        let v_bc = pnjlim(v_bc, v_bc_prev, v_bc_crit, params.vt_nr);

        let (i_f, g_be) = calc_i_g(v_be, params.vt_nf, params.i_s);
        let (i_r, g_bc) = calc_i_g(v_bc, params.vt_nr, params.i_s);

        let if_bf = i_f / params.beta_f;
        let ir_br = i_r / params.beta_r;

        let alpha_r = params.beta_r + 1.0;

        let i_b = if_bf + ir_br;
        let i_c = i_f - ir_br * alpha_r;

        let dib_dvbe = (g_be / params.beta_f).max(1e-12);
        let dib_dvbc = (g_bc / params.beta_r).max(1e-12);
        let dic_dvbe = g_be.max(1e-12);
        let dic_dvbc = -g_bc / alpha_r / params.beta_r;

        let det_inv = 1.0 / (dib_dvbe * dic_dvbc - dic_dvbe * dib_dvbc);

        let ic_eq = (i_c - dic_dvbe * v_be - dic_dvbc * v_bc) * sign;
        let ib_eq = (i_b - dib_dvbe * v_be - dib_dvbc * v_bc) * sign;

        let output = EbersMoll {
            ic_eq,
            ib_eq,
            g_pi: dib_dvbe,
            g_mu: dib_dvbc,
            g_m: dic_dvbe,
            g_mr: dic_dvbc,
            det_inv,
        };

        (output, v_be, v_bc)
    }
}

// =========================================================================
// Ebers-Moll Simd Params
// =========================================================================

pub struct EbersMollParams<const N: usize> {
    sign: [f64; N],
    i_s: [f64; N],
    beta_f: [f64; N],
    beta_r: [f64; N],
    vt_nf: [f64; N],
    vt_nr: [f64; N],
}

#[cfg(target_feature = "neon")]
struct NeonParams<T: NeonContainer> {
    sign: T,
    i_s: T,
    beta_f: T,
    beta_r: T,
    vt_nf: T,
    vt_nr: T,
}

impl<const N: usize> EbersMollParams<N> {
    pub fn new(models: [BjtModel; N]) -> Self {
        let mut this = Self {
            sign: [0f64; N],
            i_s: [0f64; N],
            beta_f: [0f64; N],
            beta_r: [0f64; N],
            vt_nf: [0f64; N],
            vt_nr: [0f64; N],
        };

        models.iter().enumerate().for_each(|(i, model)| {
            let params = model.params();
            this.sign[i] = model.sign();
            this.i_s[i] = params.i_s;
            this.beta_f[i] = params.beta_f;
            this.beta_r[i] = params.beta_r;
            this.vt_nf[i] = params.vt_nf;
            this.vt_nr[i] = params.vt_nr;
        });

        this
    }

    fn as_neon_params<T: NeonContainer>(&self) -> NeonParams<T> {
        NeonParams {
            sign: T::load_slice(&self.sign),
            i_s: T::load_slice(&self.i_s),
            beta_f: T::load_slice(&self.beta_f),
            beta_r: T::load_slice(&self.beta_r),
            vt_nf: T::load_slice(&self.vt_nf),
            vt_nr: T::load_slice(&self.vt_nr),
        }
    }
}

// =========================================================================
// Simd Ebers-Moll
// =========================================================================

pub struct SimdEbersMoll<const N: usize> {
    pub ic_eq: [f64; N],
    pub ib_eq: [f64; N],

    /// dIb/dVbe
    pub g_pi: [f64; N],
    /// dIb/dVbc
    pub g_mu: [f64; N],
    /// dIc/dVbe
    pub g_m: [f64; N],
    /// dIc/dVbc
    pub g_mr: [f64; N],

    pub det_inv: [f64; N],
}

#[cfg(target_feature = "neon")]
impl SimdEbersMoll<4> {
    #[inline(always)]
    pub fn calc4(
        devices: &BjtDevices<4>,
        params: &EbersMollParams<4>,
        v_b: [f64; 4],
        v_c: [f64; 4],
        v_e: [f64; 4],
    ) -> Self {
        let v_b_vec = unsafe { vld1q_f64_x2(v_b.as_ptr()) };
        let v_c_vec = unsafe { vld1q_f64_x2(v_c.as_ptr()) };
        let v_e_vec = unsafe { vld1q_f64_x2(v_e.as_ptr()) };

        Self::simd4_inner(
            params.as_neon_params(),
            math::simd::vsubq_f64x4(v_b_vec, v_e_vec),
            math::simd::vsubq_f64x4(v_c_vec, v_e_vec),
            unsafe { vld1q_f64_x2(devices.v_be_crit.as_ptr()) },
            unsafe { vld1q_f64_x2(devices.v_bc_crit.as_ptr()) },
            devices.v_be_prev_ptr(),
            devices.v_bc_prev_ptr(),
        )
    }

    #[inline(always)]
    fn simd4_inner(
        params: NeonParams<float64x2x2_t>,
        v_be_nodal: float64x2x2_t,
        v_ce_nodal: float64x2x2_t,
        v_be_crit: float64x2x2_t,
        v_bc_crit: float64x2x2_t,
        v_be_prev: *mut f64,
        v_bc_prev: *mut f64,
    ) -> Self {
        let one = unsafe { vdupq_n_f64(1.0) };
        let guard = unsafe { vdupq_n_f64(1e-12) };

        let v_be = math::simd::vmulq_f64x4(v_be_nodal, params.sign);
        let v_bc = math::simd::vfmsq_f64x4(v_be, v_ce_nodal, params.sign);
        let v_be = simd_pnjlim_x4(v_be, unsafe { vld1q_f64_x2(v_be_prev) }, v_be_crit, params.vt_nf);
        let v_bc = simd_pnjlim_x4(v_bc, unsafe { vld1q_f64_x2(v_bc_prev) }, v_bc_crit, params.vt_nr);

        // i = i_s * (exp(v/vt) - 1)
        // g = i_s / vt * exp(v/vt)
        let (i_f, g_be) = simd_calc_i_g_x4(v_be, params.vt_nf, params.i_s);
        let (i_r, g_bc) = simd_calc_i_g_x4(v_bc, params.vt_nr, params.i_s);

        let if_bf = math::simd::vdivq_f64x4(i_f, params.beta_f);
        let ir_br = math::simd::vdivq_f64x4(i_r, params.beta_r);

        let alpha_r = math::simd::vaddq_f64x4x2(params.beta_r, one);

        let i_b = math::simd::vaddq_f64x4(if_bf, ir_br);
        let i_c = math::simd::vsubq_f64x4(i_f, math::simd::vmulq_f64x4(ir_br, alpha_r));

        let dib_dvbe = math::simd::vdivq_f64x4(g_be, params.beta_f);
        let dib_dvbc = math::simd::vdivq_f64x4(g_bc, params.beta_r);
        let dic_dvbc = math::simd::vmulq_f64x4(
            math::simd::vnegq_f64x4(g_bc),
            math::simd::vdivq_f64x4(alpha_r, params.beta_r)
        );

        let dib_dvbe = math::simd::vmaxq_f64x4x2(dib_dvbe, guard);
        let dib_dvbc = math::simd::vmaxq_f64x4x2(dib_dvbc, guard);
        let dic_dvbe = math::simd::vmaxq_f64x4x2(g_be, guard);

        let det = math::simd::vfmsq_f64x4(
            math::simd::vmulq_f64x4(dib_dvbe, dic_dvbc),
            dic_dvbe,
            dib_dvbc
        );

        let ic_eq = math::simd::vfmsq_f64x4(
            math::simd::vfmsq_f64x4(i_c, dic_dvbe, v_be),
            dic_dvbc,
            v_bc
        );

        let ib_eq = math::simd::vfmsq_f64x4(
            math::simd::vfmsq_f64x4(i_b, dib_dvbe, v_be),
            dib_dvbc,
            v_bc
        );

        unsafe {
            vst1q_f64_x2(v_be_prev, v_be);
            vst1q_f64_x2(v_bc_prev, v_bc);
        }

        Self {
            ic_eq: math::simd::transmute_f64x4(math::simd::vmulq_f64x4(params.sign, ic_eq)),
            ib_eq: math::simd::transmute_f64x4(math::simd::vmulq_f64x4(params.sign, ib_eq)),
            g_pi: math::simd::transmute_f64x4(dib_dvbe),
            g_mu: math::simd::transmute_f64x4(dib_dvbc),
            g_m: math::simd::transmute_f64x4(dic_dvbe),
            g_mr: math::simd::transmute_f64x4(dic_dvbc),
            det_inv: math::simd::transmute_f64x4(math::simd::vdivq_f64x2x4(one, det)),
        }
    }
}

#[cfg(target_feature = "neon")]
impl SimdEbersMoll<6> {
    #[inline]
    pub fn calc_x6(
        devices: &BjtDevices<6>,
        params: &EbersMollParams<6>,
        v_b: [f64; 6],
        v_c: [f64; 6],
        v_e: [f64; 6],
    ) -> Self {
        let v_b_vec = unsafe { vld1q_f64_x3(v_b.as_ptr()) };
        let v_c_vec = unsafe { vld1q_f64_x3(v_c.as_ptr()) };
        let v_e_vec = unsafe { vld1q_f64_x3(v_e.as_ptr()) };

        Self::simd_x6(
            params.as_neon_params(),
            math::simd::vsubq_f64x6(v_b_vec, v_e_vec),
            math::simd::vsubq_f64x6(v_c_vec, v_e_vec),
            unsafe { vld1q_f64_x3(devices.v_be_crit.as_ptr()) },
            unsafe { vld1q_f64_x3(devices.v_bc_crit.as_ptr()) },
            devices.v_be_prev_ptr(),
            devices.v_bc_prev_ptr(),
        )
    }

    fn simd_x6(
        params: NeonParams<float64x2x3_t>,
        v_be_nodal: float64x2x3_t,
        v_ce_nodal: float64x2x3_t,
        v_be_crit: float64x2x3_t,
        v_bc_crit: float64x2x3_t,
        v_be_prev: *mut f64,
        v_bc_prev: *mut f64,
    ) -> Self {
        let one = unsafe { vdupq_n_f64(1.0) };
        let guard = unsafe { vdupq_n_f64(1e-12) };

        let v_be = math::simd::vmulq_f64x6(v_be_nodal, params.sign);
        let v_bc = math::simd::vfmsq_f64x6(v_be, v_ce_nodal, params.sign);
        let v_be = simd_pnjlim_x6(v_be, unsafe { vld1q_f64_x3(v_be_prev) }, v_be_crit, params.vt_nf);
        let v_bc = simd_pnjlim_x6(v_bc, unsafe { vld1q_f64_x3(v_bc_prev) }, v_bc_crit, params.vt_nr);

        let (i_f, g_be) = simd_calc_i_g_x6(v_be, params.vt_nf, params.i_s);
        let (i_r, g_bc) = simd_calc_i_g_x6(v_bc, params.vt_nr, params.i_s);

        let if_bf = math::simd::vdivq_f64x6(i_f, params.beta_f);
        let ir_br = math::simd::vdivq_f64x6(i_r, params.beta_r);

        let alpha_r = math::simd::vaddq_f64x6x2(params.beta_r, one);

        let i_b = math::simd::vaddq_f64x6(if_bf, ir_br);
        let i_c = math::simd::vsubq_f64x6(i_f, math::simd::vmulq_f64x6(ir_br, alpha_r));

        let dib_dvbe = math::simd::vdivq_f64x6(g_be, params.beta_f);
        let dib_dvbc = math::simd::vdivq_f64x6(g_bc, params.beta_r);
        let dic_dvbc = math::simd::vmulq_f64x6(
            math::simd::vnegq_f64x6(g_bc),
            math::simd::vdivq_f64x6(alpha_r, params.beta_r)
        );

        let dib_dvbe = math::simd::vmaxq_f64x6x2(dib_dvbe, guard);
        let dib_dvbc = math::simd::vmaxq_f64x6x2(dib_dvbc, guard);
        let dic_dvbe = math::simd::vmaxq_f64x6x2(g_be, guard);

        let det = math::simd::vfmsq_f64x6(
            math::simd::vmulq_f64x6(dib_dvbe, dic_dvbc),
            dic_dvbe,
            dib_dvbc
        );

        let ic_eq = math::simd::vfmsq_f64x6(
            math::simd::vfmsq_f64x6(i_c, dic_dvbe, v_be),
            dic_dvbc,
            v_bc
        );

        let ib_eq = math::simd::vfmsq_f64x6(
            math::simd::vfmsq_f64x6(i_b, dib_dvbe, v_be),
            dib_dvbc,
            v_bc
        );

        unsafe {
            vst1q_f64_x3(v_be_prev, v_be);
            vst1q_f64_x3(v_bc_prev, v_bc);
        }

        Self {
            ic_eq: math::simd::transmute_f64x6(math::simd::vmulq_f64x6(params.sign, ic_eq)),
            ib_eq: math::simd::transmute_f64x6(math::simd::vmulq_f64x6(params.sign, ib_eq)),
            g_pi: math::simd::transmute_f64x6(dib_dvbe),
            g_mu: math::simd::transmute_f64x6(dib_dvbc),
            g_m: math::simd::transmute_f64x6(dic_dvbe),
            g_mr: math::simd::transmute_f64x6(dic_dvbc),
            det_inv: math::simd::transmute_f64x6(math::simd::vdivq_f64x2x6(one, det)),
        }
    }
}
