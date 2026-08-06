#[cfg(target_feature = "neon")]
use core::arch::aarch64::*;
#[cfg(target_feature = "neon")]
use math::simd::NeonContainer;

use super::diode::*;

pub struct Pentode {
    pub model: ValveModel,
    // dxa: Diode,
    // dxs: Diode,
    dgk: Diode,
    // dks: Diode,
    // dka: Diode,
}

impl Pentode {
    pub fn new(model: ValveModel) -> Self {
        Self {
            model,
            // dxa: Diode::new(DiodeModel::DX1),
            // dxs: Diode::new(DiodeModel::DX1),
            dgk: Diode::new(DiodeModel::DX1),
            // dks: Diode::new(DiodeModel::DX2),
            // dka: Diode::new(DiodeModel::DX2),
        }
    }
}

pub struct ValveDevices<const N: usize> {
    pub models: [ValveModel; N],
    params: PentodeParams<N>,
    // dxa: DiodeDevices<N>, // dx1
    // dxs: DiodeDevices<N>, // dx1
    dgk: DiodeDevices<N>, // dx1
    // dks: DiodeDevices<N>, // dx2
    // dka: DiodeDevices<N>, // dx2
}

impl<const N: usize> ValveDevices<N> {
    pub fn new(models: [ValveModel; N]) -> Self {
        Self {
            models,
            params: PentodeParams::new(models),
            // dxa: DiodeDevices::dx1(),
            // dxs: DiodeDevices::dx1(),
            dgk: DiodeDevices::dx1(),
            // dks: DiodeDevices::dx2(),
            // dka: DiodeDevices::dx2(),
        }
    }

    pub fn koren(&self, voltages: ValveNodeVoltages, idx: usize) -> (PentodeOuput, DiodeOutput) {
        let pentode_ouput = self.models[idx].koren(voltages);
        let diode_output = self.dgk.calc(voltages.v_g, voltages.v_k, idx);
        (pentode_ouput, diode_output)
    }

    pub fn reefman_simplified(&self, voltages: ValveNodeVoltages, idx: usize) -> (PentodeOuput, DiodeOutput) {
        let pentode_ouput = self.models[idx].reefman_simplified(voltages);
        let diode_output = self.dgk.calc(voltages.v_g, voltages.v_k, idx);
        (pentode_ouput, diode_output)
    }
}

// =========================================================================
// Valve Models
// =========================================================================

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ValveModel {
    GC6L6,
    EL34
}

impl ValveModel {
    pub fn koren(&self, node_voltages: ValveNodeVoltages) -> PentodeOuput {
        let ValveNodeVoltages { v_g, v_s, v_p, v_k } = node_voltages;
        match self {
            ValveModel::GC6L6 => Params::GC6L6.koren(v_g - v_k, v_s - v_k, v_p - v_k),
            ValveModel::EL34 => Params::EL34.koren(v_g - v_k, v_s - v_k, v_p - v_k),
        }
    }

    pub fn reefman_simplified(&self, node_voltages: ValveNodeVoltages) -> PentodeOuput {
        let ValveNodeVoltages { v_g, v_s, v_p, v_k } = node_voltages;
        match self {
            ValveModel::GC6L6 => Params::GC6L6.reefman_simplified(v_g - v_k, v_s - v_k, v_p - v_k),
            ValveModel::EL34 => Params::EL34.reefman_simplified(v_g - v_k, v_s - v_k, v_p - v_k),
        }
    }

    pub const fn cgk(self) -> f64 {
        match self {
            Self::GC6L6 => 14e-12,
            Self::EL34 => 15e-12,
        }
    }

    pub const fn cag(self) -> f64 {
        match self {
            Self::GC6L6 => 0.85e-12,
            Self::EL34 => 1e-12,
        }
    }

    pub const fn cak(self) -> f64 {
        match self {
            Self::GC6L6 => 12e-12,
            Self::EL34 => 8e-12,
        }
    }

    /// needs to be stamped between grid & cathode
    pub const fn rg1(self) -> f64 {
        match self {
            Self::GC6L6 => 1e3,
            Self::EL34 => 1e3,
        }
    }
}

// =========================================================================
// Params
// =========================================================================

pub struct Params {
    pub mu: f64,
    pub ex: f64,
    pub kg1: f64,
    pub kg2: f64,
    pub kp: f64,
    pub kvb: f64,
}

impl Params {
    // Vacuum Tube Tetrode (Audio freq.)
    // Connections:
    // * 1: Plate
    // * 6: Screen
    // * 3: Grid
    // * 4: Cathode
    // 
    // * 2: Plate Current Source
    // * 7: Screen Current Source
    // * 5: Grid Diode
    // 
    // B1 2 4 I=(((URAMP((V(7,4)/8)+V(3,4)))^1.5)/1456)*ATAN(V(1,4)/10)
    // B2 7 4 I=((URAMP((V(7,4)/8)+V(3,4)))^1.5)/9270
    // CGK 3 4 10P
    // CAG 3 1 0.6P
    // CAK 1 4 6.5P
    // R1 3 5 1.5K
    // R2 2 4 100K
    // D1 1 2 DX1
    // D2 4 2 DX2
    // D3 5 4 DX1
    // D4 6 7 DX1
    // D5 4 7 DX2
    // 
    // .MODEL DX1 D(IS=1.0P RS=1.0)
    // .MODEL DX2 D(IS=1.0N RS=1.0)
    // .ENDS 6L6GC
    pub const GC6L6: Self = Self {
        mu: 8.7,
        ex: 1.35,
        kg1: 1460.0,
        kg2: 4500.0,
        kp: 48.0,
        kvb: 12.0,
    };

    /// grid diode params: is=1n rs=1 cjo=10pf tt=1n
    pub const EL34: Params = Params {
        mu: 11.0,
        ex: 1.35,
        kg1: 650.0,
        kg2: 4200.0,
        kp: 60.0,
        kvb: 24.0,
    };
}

pub struct PentodeOuput {
    /// Screen current
    pub is_eq: f64,
    /// Plate current
    pub ip_eq: f64,
    /// dIs/dVs
    pub g_screen: f64,
    pub g_sg: f64,
    /// dIp/dVp
    pub g_plate: f64,
    /// dIp/dVg
    pub g_m1: f64,
    /// dIp/dVs
    pub g_m2: f64,
}

#[derive(Clone, Copy)]
pub struct ValveNodeVoltages {
    pub v_g: f64,
    pub v_s: f64,
    pub v_p: f64,
    pub v_k: f64,
}

impl Pentode {
    /// Usage: generic
    pub fn koren(&self, node_voltages: ValveNodeVoltages, v_x: f64) -> (PentodeOuput, DiodeOutput) {
        let ValveNodeVoltages { v_g, v_s, v_p, v_k } = node_voltages;
        let pentode_output = match self.model {
            ValveModel::GC6L6 => Params::GC6L6.koren(v_g - v_k, v_s - v_k, v_p - v_k),
            ValveModel::EL34 => Params::EL34.koren(v_g - v_k, v_s - v_k, v_p - v_k),
        };
        let dgk = self.dgk.calc(v_x, v_k);
        (pentode_output, dgk)
    }

    /// Usage: generic
    pub fn reefman_simplified(&self, node_voltages: ValveNodeVoltages, v_x: f64) -> (PentodeOuput, DiodeOutput) {
        let ValveNodeVoltages { v_g, v_s, v_p, v_k } = node_voltages;
        let pentode_output = match self.model {
            ValveModel::GC6L6 => Params::GC6L6.reefman_simplified(v_g - v_k, v_s - v_k, v_p - v_k),
            ValveModel::EL34 => Params::EL34.reefman_simplified(v_g - v_k, v_s - v_k, v_p - v_k),
        };
        let dgk = self.dgk.calc(v_x, v_k);
        (pentode_output, dgk)
    }
}

impl Params {
    /// Koren model
    pub fn koren(&self, v_gk: f64, v_sk: f64, v_pk: f64) -> PentodeOuput {
        let v_sk_safe = v_sk.max(1e-6);
        let v_eff = v_gk / v_sk_safe;

        let mu_inv = self.mu.recip();
        let arg = self.kp * (mu_inv + v_eff);
        let (softplus, sigmoid) = math::softplus_sigmoid(arg, EXP_LIMIT);
        let e1 = v_sk_safe / self.kp * softplus;

        let mut i_p = 0.0;
        let mut g_plate = 0.0;
        let mut g_m1 = 0.0;
        let mut g_m2 = 0.0;

        if e1 > 0.0 {
            let frac_2_kg1 = 2.0 / self.kg1;
            let e1px = e1.powf(self.ex);
            let e1px_frac_2_kg1 = e1px * frac_2_kg1;
            let arg = (v_pk / self.kvb).atan();
            let de1_dvs = softplus / self.kp - sigmoid * v_eff;
            let g_base = self.ex * frac_2_kg1 * e1.powf(self.ex - 1.0) * arg;

            i_p = e1px_frac_2_kg1 * arg;
            g_plate = e1px_frac_2_kg1 * self.kvb / self.kvb.mul_add(self.kvb, v_pk * v_pk);
            g_m1 = g_base * sigmoid;
            g_m2 = if v_sk > 1e-6 { g_base * de1_dvs } else { 0.0 };
        }

        let mut i_s = 0.0;
        let mut g_screen = 0.0;
        let mut g_sg = 0.0;

        let screen_arg = v_sk.mul_add(mu_inv, v_gk);
        if screen_arg > 0.0 && v_sk > 0.0 {
            let g_base = self.ex * screen_arg.powf(self.ex - 1.0) / self.kg2;
            i_s = screen_arg.powf(self.ex) / self.kg2;
            g_sg = g_base;
            g_screen = g_base * mu_inv;
        }

        let ip_eq = i_p - g_plate.mul_add(v_pk, g_m1.mul_add(v_gk, g_m2 * v_sk));
        let is_eq = i_s - g_screen.mul_add(v_sk, g_sg * v_gk);

        PentodeOuput {
            is_eq,
            ip_eq,
            g_screen,
            g_sg: g_sg.max(1e-12),
            g_plate,
            g_m1,
            g_m2,
        }
    }

    /// # Simplified Derk Reefman model
    /// E1   = Vsk * ln_1p(exp(Kp * { mu_inv + Vgk / sqrt(Kvb + Vsk²) })) / Kp
    /// E1px = E1 > 0 ? E1^Ex : 0
    /// Ip   = E1px * atan(Vp / Kvb)
    /// Is   = E1px / Kg2
    pub fn reefman_simplified(&self, v_gk: f64, v_sk: f64, v_pk: f64) -> PentodeOuput {
        let v_sk_safe = v_sk.max(1e-6);
        let v_eff = v_gk / v_sk_safe.mul_add(v_sk_safe, self.kvb).sqrt();

        let mu_inv = self.mu.recip();
        let arg = self.kp * (mu_inv + v_eff);
        let (softplus, sigmoid) = math::softplus_sigmoid(arg, EXP_LIMIT);
        let e1 = v_sk_safe * softplus / self.kp;
        let s = v_sk_safe.mul_add(v_sk_safe, self.kvb).sqrt();

        let mut i_p = 0.0;
        let mut i_s = 0.0;
        let mut g_plate = 0.0;
        let mut g_m1 = 0.0;
        let mut g_m2 = 0.0;
        let mut g_screen = 0.0;

        if e1 > 0.0 {
            let frac_2_kg1 = 2.0 / self.kg1;
            let e1px = e1.powf(self.ex);
            let d_e1px = self.ex * e1.powf(self.ex - 1.0);
            let dvgk_factor = v_sk_safe / self.kp;
            let arg = (v_pk / self.kvb).atan() * frac_2_kg1;
            let de1_dvs = softplus / self.kp - sigmoid * v_eff * v_sk_safe * v_sk_safe / (s * s);
            let g_base = d_e1px * arg;

            i_p = e1px * arg;
            i_s = e1px / self.kg2;
            g_plate = frac_2_kg1 * e1px * self.kvb / self.kvb.mul_add(self.kvb, v_pk * v_pk);
            g_m1 = g_base * sigmoid * dvgk_factor;
            g_m2 = if v_sk > 1e-6 { g_base * de1_dvs } else { 0.0 };
            g_screen = d_e1px / self.kg2;
        }

        let ip_eq = i_p - g_plate.mul_add(v_pk, g_m1.mul_add(v_gk, g_m2 * v_sk));
        let is_eq = i_s - g_screen * v_sk;

        PentodeOuput {
            is_eq,
            ip_eq,
            g_screen,
            g_sg: 1e-12,
            g_plate,
            g_m1,
            g_m2,
        }
    }
}

// =========================================================================
// Simd
// =========================================================================

pub struct PentodeParams<const N: usize> {
    pub mu: [f64; N],
    pub ex: [f64; N],
    pub kg1: [f64; N],
    pub kg2: [f64; N],
    pub kp: [f64; N],
    pub kvb: [f64; N],
    pub rgi: [f64; N],
}

impl<const N: usize> PentodeParams<N> {
    const INIT: Self = Self {
        mu: [0f64; N],
        ex: [0f64; N],
        kg1: [0f64; N],
        kg2: [0f64; N],
        kp: [0f64; N],
        kvb: [0f64; N],
        rgi: [0f64; N],
    };

    pub fn new(models: [ValveModel; N]) -> Self {
        let mut this = Self::INIT;
        models.iter().enumerate().for_each(|(i, model)| {
            let params = match model {
                ValveModel::GC6L6 => &Params::GC6L6,
                ValveModel::EL34 => &Params::EL34,
            };
            this.mu[i] = params.mu;
            this.ex[i] = params.ex;
            this.kg1[i] = params.kg1;
            this.kg2[i] = params.kg2;
            this.kp[i] = params.kp;
            this.kvb[i] = params.kvb;
        });
        this
    }

    #[cfg(target_feature = "neon")]
    fn as_neon_params<T: NeonContainer>(&self) -> NeonParams<T> {
        NeonParams {
            mu: T::load_slice(&self.mu),
            ex: T::load_slice(&self.ex),
            kg1: T::load_slice(&self.kg1),
            kg2: T::load_slice(&self.kg2),
            kp: T::load_slice(&self.kp),
            kvb: T::load_slice(&self.kvb),
            rgi: T::load_slice(&self.rgi),
        }
    }
}

#[cfg(target_feature = "neon")]
pub struct NeonParams<T: NeonContainer> {
    pub mu: T,
    pub ex: T,
    pub kg1: T,
    pub kg2: T,
    pub kp: T,
    pub kvb: T,
    pub rgi: T,
}

pub struct SimdPentodeOutput<const N: usize> {
    /// Screen current
    pub is_eq: [f64; N],
    /// Plate current
    pub ip_eq: [f64; N],
    /// dIs/dVs
    pub g_screen: [f64; N],
    pub g_sg: [f64; N],
    /// dIp/dVp
    pub g_plate: [f64; N],
    /// dIp/dVg
    pub g_m1: [f64; N],
    /// dIp/dVs
    pub g_m2: [f64; N],
}

pub struct SimdValveNodeVoltages<const N: usize> {
    pub v_g: [f64; N],
    pub v_s: [f64; N],
    pub v_p: [f64; N],
    pub v_k: [f64; N],
}

impl SimdValveNodeVoltages<4> {
    pub fn new<const V: usize>(nodes: &[usize; 16], v: &math::vector::VecF<V>) -> Self {
        Self {
            v_g: [v[nodes[0]], v[nodes[4]], v[nodes[8]], v[nodes[12]]],
            v_s: [v[nodes[1]], v[nodes[5]], v[nodes[9]], v[nodes[13]]],
            v_p: [v[nodes[2]], v[nodes[6]], v[nodes[10]], v[nodes[14]]],
            v_k: [v[nodes[3]], v[nodes[7]], v[nodes[11]], v[nodes[15]]],
        }
    }
}

#[cfg(target_feature = "neon")]
struct NeonValveNodeVoltagesx4 {
    v_gk: float64x2x2_t,
    v_sk: float64x2x2_t,
    v_pk: float64x2x2_t,
}

#[cfg(target_feature = "neon")]
impl SimdValveNodeVoltages<4> {
    fn as_neon_voltages(&self) -> NeonValveNodeVoltagesx4 {
        let v_g = unsafe { vld1q_f64_x2(self.v_g.as_ptr()) };
        let v_s = unsafe { vld1q_f64_x2(self.v_s.as_ptr()) };
        let v_p = unsafe { vld1q_f64_x2(self.v_p.as_ptr()) };
        let v_k = unsafe { vld1q_f64_x2(self.v_k.as_ptr()) };
        NeonValveNodeVoltagesx4 {
            v_gk: math::simd::vsubq_f64x4(v_g, v_k),
            v_sk: math::simd::vsubq_f64x4(v_s, v_k),
            v_pk: math::simd::vsubq_f64x4(v_p, v_k),
        }
    }
}

#[cfg(target_feature = "neon")]
impl SimdPentodeOutput<4> {
    #[inline]
    pub fn koren_x4(
        devices: &ValveDevices<4>,
        node_voltages: SimdValveNodeVoltages<4>,
        // v_x: [f64; 4],
    ) -> (Self, SimdDiodeOutput<4>) {
        let pentode_output = Self::koren_x4_inner(
            devices.params.as_neon_params(),
            node_voltages.as_neon_voltages()
        );
        let diode_output = SimdDiodeOutput::calc_x4(
            &devices.dgk,
            node_voltages.v_g,
            node_voltages.v_k
        );
        (pentode_output, diode_output)
    }

    #[inline]
    fn koren_x4_inner(
        params: NeonParams<float64x2x2_t>,
        node_voltages: NeonValveNodeVoltagesx4,
    ) -> Self {
        let NeonValveNodeVoltagesx4 { v_gk, v_sk, v_pk } = node_voltages;
        let one = unsafe { vdupq_n_f64(1.0) };
        let zero = unsafe { vdupq_n_f64(0.0) };
        let floor = unsafe { vdupq_n_f64(1e-12) };
        let guard = unsafe { vdupq_n_f64(1e-6) };
        let ex_min_one = math::simd::vsubq_f64x4x2(params.ex, one);

        let v_sk_safe = math::simd::vmaxq_f64x4x2(v_sk, guard);
        let v_eff = math::simd::vdivq_f64x4(v_gk, v_sk_safe);
        let mu_inv = math::simd::vdivq_f64x2x4(one, params.mu);

        let arg = math::simd::vmulq_f64x4(params.kp, math::simd::vaddq_f64x4(mu_inv, v_eff));
        let (ln1p, de1_dvg) = math::simd::softplus_sigmoid_x4(arg, floor, EXP_LIMIT);
        let e1 = math::simd::vdivq_f64x4(math::simd::vmulq_f64x4(v_sk_safe, ln1p), params.kp);

        let frac_2_kg1 = math::simd::vdivq_f64x2x4(unsafe { vdupq_n_f64(2.0) }, params.kg1);
        let mask = math::simd::vcgtq_f64x4x2(e1, zero);

        let e1px = math::simd::vbslq_f64x4x2(
            mask,
            math::simd::powf_x4(e1, params.ex),
            zero
        );
        let e1px_frac_2_kg1 = math::simd::vmulq_f64x4(e1px, frac_2_kg1);
        let atan_term = math::simd::atan_f64x4(math::simd::vdivq_f64x4(v_pk, params.kvb));
        let de1_dvs = math::simd::vfmsq_f64x4(
            math::simd::vdivq_f64x4(ln1p, params.kp),
            de1_dvg,
            v_eff
        );

        let i_p = math::simd::vmulq_f64x4(e1px_frac_2_kg1, atan_term);

        let gm_base = math::simd::vbslq_f64x4x2(
            mask,
            math::simd::vmulq_f64x4(
                math::simd::vmulq_f64x4(
                    math::simd::vmulq_f64x4(params.ex, frac_2_kg1),
                    math::simd::powf_x4(e1, ex_min_one)
                ),
                atan_term,
            ),
            zero
        );

        let g_plate = math::simd::vdivq_f64x4(
            math::simd::vmulq_f64x4(e1px_frac_2_kg1, params.kvb),
            math::simd::vfmaq_f64x4(
                math::simd::vmulq_f64x4(v_pk, v_pk),
                params.kvb,
                params.kvb
            )
        );

        let g_m1 = math::simd::vmulq_f64x4(gm_base, de1_dvg);
        let g_m2_mask = math::simd::vcgtq_f64x4x2(v_sk, guard);
        let g_m2 = math::simd::vbslq_f64x4x2(
            g_m2_mask,
            math::simd::vmulq_f64x4(gm_base, de1_dvs),
            zero
        );

        let screen_arg = math::simd::vfmaq_f64x4(v_gk, v_sk, mu_inv);
        let screen_mask = math::simd::vandq_u64x4(
            math::simd::vcgtq_f64x4x2(screen_arg, zero),
            math::simd::vcgtq_f64x4x2(v_sk, zero)
        );
        let g_sg = math::simd::vbslq_f64x4x2(
            screen_mask,
            math::simd::vmulq_f64x4(
                math::simd::vdivq_f64x4(params.ex, params.kg2),
                math::simd::powf_x4(screen_arg, ex_min_one)
            ),
            zero
        );
        let g_screen = math::simd::vmulq_f64x4(g_sg, mu_inv);

        let i_s = math::simd::vbslq_f64x4x2(
            screen_mask,
            math::simd::vdivq_f64x4(math::simd::powf_x4(screen_arg, params.ex), params.kg2),
            zero
        );

        let ip_eq = math::simd::vsubq_f64x4(
            i_p,
            math::simd::vfmaq_f64x4(
                math::simd::vfmaq_f64x4(
                    math::simd::vmulq_f64x4(g_m2, v_sk),
                    g_m1,
                    v_gk,
                ),
                g_plate,
                v_pk
            )
        );

        let is_eq = math::simd::vsubq_f64x4(
            i_s,
            math::simd::vfmaq_f64x4(
                math::simd::vmulq_f64x4(g_sg, v_gk),
                g_screen,
                v_sk
            )
        );

        Self {
            is_eq: math::simd::transmute_f64x4(is_eq),
            ip_eq: math::simd::transmute_f64x4(ip_eq),
            g_screen: math::simd::transmute_f64x4(g_screen),
            g_sg: math::simd::transmute_f64x4(g_sg),
            g_plate: math::simd::transmute_f64x4(g_plate),
            g_m1: math::simd::transmute_f64x4(g_m1),
            g_m2: math::simd::transmute_f64x4(g_m2),
        }
    }

    #[inline]
    /// # Simplified Derek Reefman model
    /// E1   = Vsk * ln_1p(exp(Kp * { mu_inv + Vgk / sqrt(Kvb + Vsk²) })) / Kp
    /// E1px = E1 > 0 ? E1^Ex : 0
    /// Ip   = E1px * atan(Vp / Kvb)
    /// Is   = E1px / Kg2
    pub fn reefman_simplified_x4(
        devices: &ValveDevices<4>,
        node_voltages: SimdValveNodeVoltages<4>,
        // v_x: [f64; 4],
    ) -> (Self, SimdDiodeOutput<4>) {
        let pentode_output = Self::reefman_simplified_x4_inner(
            devices.params.as_neon_params(),
            node_voltages.as_neon_voltages(),
        );
        let diode_output = SimdDiodeOutput::calc_x4(
            &devices.dgk,
            node_voltages.v_g,
            node_voltages.v_k
        );
        (pentode_output, diode_output)
    }

    #[inline]
    fn reefman_simplified_x4_inner(
        params: NeonParams<float64x2x2_t>,
        node_voltages: NeonValveNodeVoltagesx4,
    ) -> Self {
        let NeonValveNodeVoltagesx4 { v_gk, v_sk, v_pk } = node_voltages;
        let one = unsafe { vdupq_n_f64(1.0) };
        let zero = unsafe { vdupq_n_f64(0.0) };
        let floor = unsafe { vdupq_n_f64(1e-12) };
        let guard = unsafe { vdupq_n_f64(1e-6) };

        let v_sk_safe = math::simd::vmaxq_f64x4x2(v_sk, guard);
        let v_sk_safe_sq = math::simd::vmulq_f64x4(v_sk_safe, v_sk_safe);
        let v_eff = math::simd::vdivq_f64x4(
            v_gk,
            math::simd::vsqrtq_f64x4(
                math::simd::vfmaq_f64x4(params.kvb, v_sk_safe, v_sk_safe)
            )
        );

        let mu_inv = math::simd::vdivq_f64x2x4(one, params.mu);
        let arg = math::simd::vmulq_f64x4(params.kp, math::simd::vaddq_f64x4(mu_inv, v_eff));
        let (ln1p, de1_dvg) = math::simd::softplus_sigmoid_x4(arg, floor, EXP_LIMIT);
        let e1 = math::simd::vdivq_f64x4(math::simd::vmulq_f64x4(v_sk_safe, ln1p), params.kp);
        let s = math::simd::vsqrtq_f64x4(
            math::simd::vaddq_f64x4(params.kvb, v_sk_safe_sq)
        );

        let frac_2_kg1 = math::simd::vdivq_f64x2x4(unsafe { vdupq_n_f64(2.0) }, params.kg1);
        let mask = math::simd::vcgtq_f64x4x2(e1, zero);

        let e1px = math::simd::vbslq_f64x4x2(
            mask,
            math::simd::powf_x4(e1, params.ex),
            zero
        );
        let d_e1px = math::simd::vbslq_f64x4x2(
            mask,
            math::simd::vmulq_f64x4(
                params.ex,
                math::simd::powf_x4(e1, math::simd::vsubq_f64x4x2(params.ex, one))
            ),
            zero
        );
        let dvgk_factor = math::simd::vdivq_f64x4(v_sk_safe, params.kp);
        let arg = math::simd::vmulq_f64x4(
            math::simd::atan_f64x4(math::simd::vdivq_f64x4(v_pk, params.kvb)),
            frac_2_kg1
        );
        let de1_dvs = math::simd::vfmsq_f64x4(
            math::simd::vdivq_f64x4(ln1p, params.kp),
            de1_dvg,
            math::simd::vdivq_f64x4(
                math::simd::vmulq_f64x4(v_eff, v_sk_safe_sq),
                math::simd::vmulq_f64x4(s, s)
            )
        );

        let i_p = math::simd::vmulq_f64x4(e1px, arg);
        let i_s = math::simd::vdivq_f64x4(e1px, params.kg2);

        let g_base = math::simd::vmulq_f64x4(d_e1px, arg);

        let g_plate = math::simd::vdivq_f64x4(
            math::simd::vmulq_f64x4(frac_2_kg1, math::simd::vmulq_f64x4(e1px, params.kvb)),
            math::simd::vfmaq_f64x4(
                math::simd::vmulq_f64x4(v_pk, v_pk),
                params.kvb,
                params.kvb
            )
        );

        let g_m1 = math::simd::vmulq_f64x4(
            math::simd::vmulq_f64x4(g_base, de1_dvg),
            dvgk_factor
        );
        let g_m2_mask = math::simd::vcgtq_f64x4x2(v_sk, guard);
        let g_m2 = math::simd::vbslq_f64x4x2(
            g_m2_mask,
            math::simd::vmulq_f64x4(g_base, de1_dvs),
            zero
        );
        let g_screen = math::simd::vdivq_f64x4(d_e1px, params.kg2);

        let ip_eq = math::simd::vsubq_f64x4(
            i_p,
            math::simd::vfmaq_f64x4(
                math::simd::vfmaq_f64x4(
                    math::simd::vmulq_f64x4(g_m2, v_sk),
                    g_m1,
                    v_gk,
                ),
                g_plate,
                v_pk
            )
        );

        let is_eq = math::simd::vfmsq_f64x4(i_s, g_screen, v_sk);

        Self {
            is_eq: math::simd::transmute_f64x4(is_eq),
            ip_eq: math::simd::transmute_f64x4(ip_eq),
            g_screen: math::simd::transmute_f64x4(g_screen),
            g_sg: [1e-12; 4],
            g_plate: math::simd::transmute_f64x4(g_plate),
            g_m1: math::simd::transmute_f64x4(g_m1),
            g_m2: math::simd::transmute_f64x4(g_m2),
        }
    }
}

// # Derk Reefman model
// 
// E1  = Vsk * ln_1p(exp(Kp * { mu_inv + Vgk / sqrt(Kvb + Vsk²) })) / Kp
// Ipk = E1 > 0 ? E1^Ex : 0
// SE  = sc * Vpk * (1 + tanh(-⍺p * { Vp - (Vsk/λ - 𝓋 * Vgk - 𝓌) }))
// ⍺   = 1 - Kg1 * (1 + ⍺s) / Kg2
// Ip  = Ipk * ((1+a*Vpk)/Kg1 - (1+SE)/Kg2 - { (⍺/Kg1 + ⍺s/Kg2)/(1+β*Vpk) })
// Is  = Ipk * (1 + ⍺s/(1 + β*Vpk) + SE) / Kg2
//
// ### params
// 
// sc -> secondary emission coeff
// a  -> plate voltage coeff
// as -> screen modulation factor
// ⍺p -> cross-over sharpness parameter, ≈ 0.2
// β  -> voltage dependency parameter
// λ  -> screen effectivenes factor ≈ 1-20
// 𝓌  -> geometric offset
// 𝓋  -> space charge influence: how grid voltage affect secondary emission suppression: ≈ 1-4
//
// ### Usage
//
// Use this to calculate power pentode (eg: EL34)

// # Enchanced Derk Reefman model
// 
// E1  = Vsk * ln_1p(exp(Kp * { mu_inv + Vgk / sqrt(Kvb + Vsk²) })) / Kp
// Ipk = E1 > 0 ? E1.powf(Ex) : 0
// 
// Is(Vpk)           = Ipk/Kg2 * (1 + ⍺s * exp(-(βVpk).powf(3/2)) + Psec)
// Ip(Vpk) + Is(Vpk) = Ipk/Kg1 * (1 + A * Vpk - ⍺ * exp(-(βVpk).powf(3/2)))
// Ip(Vpk)           = Ipk(Kg1⁻¹ - Kg2⁻¹ + A*Vpk/Kg1 - Psec/Kg2 - ⍺ * exp(-(βVpk).powf(3/2)) * (Kg1⁻¹ + ⍺s/Kg2))
// Ip(Vpk)           = Ipk((1+A*Vpk)/Kg1 - (1+Psec)/Kg2 - { ⍺ * exp(-(βVpk).powf(3/2)) * (Kg1⁻¹ + ⍺s/Kg2) })
// 
// Psec = sc * Vpk * (1 + tanh(-⍺p * { Vpk - (Vsk/λ - 𝓋 * Vgk - 𝓌) }))
//
// ### Params
// 
// sc -> secondary emission coeff
// a  -> plate voltage coeff
// as -> screen modulation factor
// ⍺p -> cross-over sharpness parameter, ≈ 0.2
// β  -> voltage dependency parameter
// λ  -> screen effectivenes factor ≈ 1-20
// 𝓌  -> geometric offset
// 𝓋  -> space charge influence: how grid voltage affect secondary emission suppression: ≈ 1-4
//
// ### Usage
//
// Use this to calculate beam-tetrode (eg: 6L6GC)
