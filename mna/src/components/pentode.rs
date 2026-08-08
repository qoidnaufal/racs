#[cfg(target_feature = "neon")]
use core::arch::aarch64::*;
#[cfg(target_feature = "neon")]
use math::simd::NeonContainer;

use super::diode::*;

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

    pub fn koren(&self, voltages: ValveNodeVoltages, v_x: f64, idx: usize) -> (PentodeOuput, DiodeOutput) {
        let pentode_ouput = self.models[idx].koren(voltages);
        let diode_output = self.dgk.calc(v_x, voltages.v_k, idx);
        (pentode_ouput, diode_output)
    }

    pub fn reefman_simplified(&self, voltages: ValveNodeVoltages, v_x: f64, idx: usize) -> (PentodeOuput, DiodeOutput) {
        let pentode_ouput = self.models[idx].reefman_simplified(voltages);
        let diode_output = self.dgk.calc(v_x, voltages.v_k, idx);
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
    // .SUBCKT EL34 P G K S
    // * EL34 DerkE Model (Derk Reefman)
    // * Root Mean Square Error: 2.1438 mA
    // * Parameters calculated on: 12/31/25, 1:45 AM (https://audio-projects.us/tube-models/#/tube/LYjPjy2lnJBWQpZARbt1)
    // X1 P G K S DerkE_SE PARAMS:
    // * MU=16.325553
    // * EX=2.087653
    // * KG1=964.863771
    // * KP=3724.467555
    // * KVB=145007.090115
    // * KG2=6533.200478
    // * A=0.001020
    // * ALPHAS=3.819895
    // * BETA=0.174775
    // * ALPHA=0.288168
    // * S=2.346049
    // * ALPHAP=0.023244
    // * LAMBDA=12919475513948.419922
    // * V=1.059637
    // * W=76.306789
    // * CCG=1.3pF
    // .ENDS
    // 
    // .SUBCKT DerkE_SE
    // PARAMS:
    // * MU=0 EX=0 KG1=0 KP=0 KVB=0 KG2=0 A=0 ALPHAS=0 BETA=0 ALPHA=0
    // * S=0 ALPHAP=0 LAMBDA=0 V=0 W=0 CCG=0 CCS=0 CGS=0 CGP=0 CCP=0
    // * RGI=2000
    //                  1 2 3 4
    // *                P G K S
    // .MODEL DX D(IS=1N RS=1 CJO=10PF TT=1N)
    // E1 7 0 VALUE={V(4,3)*LOG(1+EXP(KP*(1/MU+V(2,3)/SQRT(KVB+V(4,3)*V(4,3)))))/KP}
    // R1 7 0 1G
    // E2 8 0 VALUE={S*V(1,3)*(1+(EXP(-2*ALPHAP*(V(1,3)-(V(4,3)/LAMBDA-V*V(2,3)-W)))-1)/(EXP(-2*ALPHAP*(V(1,3)-(V(4,3)/LAMBDA-V*V(2,3)-W)))+1))}
    // R2 8 0 1G
    // G1 1 3 VALUE={(0.5*PWR(V(7),EX)*(1+SGN(V(7))))*(1/KG1-1/KG2+A*V(1,3)/KG1-V(8)/KG2-EXP(-PWR(BETA*V(1,3),1.5))*(ALPHA/KG1+ALPHAS/KG2))}
    // R3 1 3 1G
    // G2 4 3 VALUE={(0.5*PWR(V(7),EX)*(1+SGN(V(7))))*(1+ALPHAS*EXP(-PWR(BETA*V(1,3),1.5))+V(8))/KG2}
    // R4 4 3 1G
    // C1 3 2 {CCG}
    // C2 3 4 {CCS}
    // C3 2 4 {CGS}
    // C4 2 1 {CGP}
    // C5 3 1 {CCP}
    // R5 2 5 {RGI}
    // D3 5 3 DX
    // .ENDS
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
            g_screen: g_screen.max(1e-12),
            g_sg: g_sg.max(1e-12),
            g_plate: g_plate.max(1e-12),
            g_m1: g_m1.max(1e-12),
            g_m2: g_m2.max(1e-12),
        }
    }

    /// # Simplified Derk Reefman model
    /// E1   = Vsk * ln_1p(exp(Kp * { mu_inv + Vgk / sqrt(Kvb + Vsk²) })) / Kp
    /// E1px = E1 > 0 ? E1^Ex : 0
    /// Ip   = E1px * atan(Vp / Kvb) / Kg1
    /// Is   = E1px / Kg2
    pub fn reefman_simplified(&self, v_gk: f64, v_sk: f64, v_pk: f64) -> PentodeOuput {
        let v_sk_safe = v_sk.max(1e-6);
        let v_eff = v_gk / v_sk_safe.mul_add(v_sk_safe, self.kvb).sqrt();

        let mu_inv = self.mu.recip();
        let arg = self.kp * (mu_inv + v_eff);
        let (softplus, sigmoid) = math::softplus_sigmoid(arg, EXP_LIMIT);
        let e1 = v_sk_safe / self.kp * softplus;
        let s = v_sk_safe.mul_add(v_sk_safe, self.kvb).sqrt();

        let mut i_p = 0.0;
        let mut i_s = 0.0;
        let mut g_plate = 0.0;
        let mut g_m1 = 0.0;
        let mut g_m2 = 0.0;
        let mut g_screen = 0.0;
        let mut g_sg = 0.0;

        if e1 > 0.0 {
            let kg1_inv = 1.0 / self.kg1;
            let e1px = 0.5 * e1.powf(self.ex);
            let d_e1px = 0.5 * self.ex * e1.powf(self.ex - 1.0);
            let dvgk_factor = v_sk_safe / s;
            let inner_arg = (v_pk / self.kvb).atan() * kg1_inv;
            let de1_dvs = softplus / self.kp - sigmoid * v_eff * v_sk_safe * v_sk_safe / (s * s);
            let g_base = d_e1px * inner_arg;
            let ds_base = d_e1px / self.kg2;

            i_p = e1px * inner_arg;
            i_s = e1px / self.kg2;
            g_plate = kg1_inv * e1px * self.kvb / self.kvb.mul_add(self.kvb, v_pk * v_pk);
            g_m1 = g_base * sigmoid * dvgk_factor;
            g_m2 = if v_sk > 1e-6 { g_base * de1_dvs } else { 0.0 };
            g_screen = ds_base * de1_dvs;
            g_sg = ds_base * sigmoid * dvgk_factor;
        }

        let ip_eq = i_p - g_plate.mul_add(v_pk, g_m1.mul_add(v_gk, g_m2 * v_sk));
        let is_eq = i_s - g_screen.mul_add(v_sk, g_sg * v_gk);

        PentodeOuput {
            is_eq,
            ip_eq,
            g_screen: g_screen.max(1e-12),
            g_sg: g_sg.max(1e-12),
            g_plate: g_plate.max(1e-12),
            g_m1: g_m1.max(1e-12),
            g_m2: g_m2.max(1e-12),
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
        v_x: [f64; 4],
    ) -> (Self, SimdDiodeOutput<4>) {
        let pentode_output = Self::koren_x4_inner(
            devices.params.as_neon_params(),
            node_voltages.as_neon_voltages()
        );
        let diode_output = SimdDiodeOutput::calc_x4(
            &devices.dgk,
            v_x,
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
            g_screen: math::simd::transmute_f64x4(math::simd::vmaxq_f64x4x2(g_screen, floor)),
            g_sg: math::simd::transmute_f64x4(math::simd::vmaxq_f64x4x2(g_sg, floor)),
            g_plate: math::simd::transmute_f64x4(math::simd::vmaxq_f64x4x2(g_plate, floor)),
            g_m1: math::simd::transmute_f64x4(math::simd::vmaxq_f64x4x2(g_m1, floor)),
            g_m2: math::simd::transmute_f64x4(math::simd::vmaxq_f64x4x2(g_m2, floor)),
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
        v_x: [f64; 4],
    ) -> (Self, SimdDiodeOutput<4>) {
        let pentode_output = Self::reefman_simplified_x4_inner(
            devices.params.as_neon_params(),
            node_voltages.as_neon_voltages(),
        );
        let diode_output = SimdDiodeOutput::calc_x4(
            &devices.dgk,
            v_x,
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
        let s = math::simd::vsqrtq_f64x4(math::simd::vaddq_f64x4(v_sk_safe_sq, params.kvb));

        let kg1_inv = math::simd::vdivq_f64x2x4(one, params.kg1);
        let mask = math::simd::vcgtq_f64x4x2(e1, zero);

        let half = unsafe { vdupq_n_f64(0.5) };
        let e1px = math::simd::vbslq_f64x4x2(
            mask,
            math::simd::vmulq_f64x4x2(math::simd::powf_x4(e1, params.ex), half),
            zero
        );
        let d_e1px = math::simd::vbslq_f64x4x2(
            mask,
            math::simd::vmulq_f64x4(
                math::simd::vmulq_f64x4x2(params.ex, half),
                math::simd::powf_x4(e1, math::simd::vsubq_f64x4x2(params.ex, one))
            ),
            zero
        );
        let dvgk_factor = math::simd::vdivq_f64x4(v_sk_safe, s);
        let inner_arg = math::simd::vmulq_f64x4(
            math::simd::atan_f64x4(math::simd::vdivq_f64x4(v_pk, params.kvb)),
            kg1_inv
        );
        let de1_dvs = math::simd::vfmsq_f64x4(
            math::simd::vdivq_f64x4(ln1p, params.kp),
            de1_dvg,
            math::simd::vdivq_f64x4(
                math::simd::vmulq_f64x4(v_eff, v_sk_safe_sq),
                math::simd::vmulq_f64x4(s, s)
            )
        );

        let i_p = math::simd::vmulq_f64x4(e1px, inner_arg);
        let i_s = math::simd::vdivq_f64x4(e1px, params.kg2);

        let g_base = math::simd::vmulq_f64x4(d_e1px, inner_arg);

        let g_plate = math::simd::vdivq_f64x4(
            math::simd::vmulq_f64x4(kg1_inv, math::simd::vmulq_f64x4(e1px, params.kvb)),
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

        let ds_base = math::simd::vdivq_f64x4(d_e1px, params.kg2);
        let g_screen = math::simd::vmulq_f64x4(ds_base, de1_dvs);
        let g_sg = math::simd::vmulq_f64x4(ds_base, math::simd::vmulq_f64x4(de1_dvg, dvgk_factor));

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
                v_sk,
            )
        );

        Self {
            is_eq: math::simd::transmute_f64x4(is_eq),
            ip_eq: math::simd::transmute_f64x4(ip_eq),
            g_screen: math::simd::transmute_f64x4(math::simd::vmaxq_f64x4x2(g_screen, floor)),
            g_sg: math::simd::transmute_f64x4(math::simd::vmaxq_f64x4x2(g_sg, floor)),
            g_plate: math::simd::transmute_f64x4(math::simd::vmaxq_f64x4x2(g_plate, floor)),
            g_m1: math::simd::transmute_f64x4(math::simd::vmaxq_f64x4x2(g_m1, floor)),
            g_m2: math::simd::transmute_f64x4(math::simd::vmaxq_f64x4x2(g_m2, floor)),
        }
    }
}

// =========================================================================
// Adrian Immler Model
// =========================================================================

pub struct AdrianImmlerParams {
    // Parameters for the space charge current at Vg <= 0
    pub mu1: f64,
    pub rad: f64,
    pub vct: f64,
    pub kp: f64,
    pub xs: f64,

    // Parameters for assigning the space current to Ia and Ig at Vg > 0 and small Va
    pub kb1: f64,
    pub radl: f64,
    pub tsh: f64,
    pub xl: f64,

    // Parameters of the grid-cathode vacuum diode
    pub rg1i: f64,
    pub kg1: f64,
    pub vctg1: f64,
    pub xg1: f64,
    pub vt: f64,

    // Parameters to enhance the triode model to a pentode model
    pub mu2: f64,
    pub kb2: f64,
    pub rg2i: f64,
    pub fr2: f64,
    pub ftfr2: f64,

    // Parameters to mimic the secondary emission (inspired from Derk Reefman)
    pub co: f64,
    pub vse: f64,
    pub ise0: f64,
    pub vg2ref: f64,
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    pub e: f64,
}

pub const CG1P: f64 = 0.6e-12;
pub const CG1_ALL: f64 = 10e-12; // cg1s, cg1k
pub const CP_ALL: f64 = 6.5e-12; // cps, cpk

/// stamp this between screen and internal screen node
pub const RG2I: f64 = 1.0;
/// stamp this between anode and internal anode node
pub const RP: f64 = 1.0;

impl AdrianImmlerParams {
    pub const GC6L6: Self = Self {
        mu1: 10.0,
        rad: 1.21e3,
        vct: 0.97,
        kp: 38.0,
        xs: 1.4,
        kb1: 0.1,
        radl: 340.0,
        tsh: 8.0,
        xl: 1.4,
        rg1i: 40.0,
        kg1: 930.0,
        vctg1: 1.2,
        xg1: 1.0,
        vt: 0.1,
        mu2: 24.0,
        kb2: 0.25,
        rg2i: 200.0,
        fr2: 51.5e-3,
        ftfr2: 1.2e-3,
        co: 0.0,
        vse: 65.0,
        ise0: 2.2e-3,
        vg2ref: 250.0,
        a: 0.0,
        b: 0.22e-3,
        c: 4e-3,
        d: 7.7e-3,
        e: -0.8e-6,
    };
}

pub struct AdrianImmlerOutput {
    pub bgg1: f64,
    pub bahc: f64,
    pub bst: f64,
    pub bs: f64,
    pub bpl: f64,
    pub bg1vd: f64,
    pub bg1r: f64,
    pub bs0: f64,
    pub bg2r: f64,
    pub bg2f: f64,
    pub bsee: f64,
}

// TODO: Derk Reefman model

// pub struct ReefmanParams {
//     pub mu: f64,
//     pub ex: f64,
//     pub kg1: f64,
//     pub kg2: f64,
//     pub kp: f64,
//     pub kvb: f64,
//     pub lambda: f64,
//     pub a: f64,
//     pub alpha: f64,
//     pub alpha_p: f64,
//     pub alpha_s: f64,
//     pub beta: f64,
//     pub ccg: f64,
// }

// impl ReefmanParams {
//     pub const EL34_E: Self = Self {
//         mu: 16.325553,
//         ex: 2.087653,
//         kg1: 964.863771,
//         kg2: 6533.200478,
//         kp: 3724.467555,
//         kvb: 145007.090115,
//         lambda: 12919475513948.419922,
//         a: 0.001020,
//         alpha: 0.288168,
//         alpha_p: 0.023244,
//         alpha_s: 3.819895,
//         beta: 0.174775,
//         ccg: 1.3e-12,
//     };

//     pub const EL34: Self = Self {
//         mu: 12.897604,
//         ex: 1.852178,
//         kg1: 741.653486,
//         kg2: 7402.005918,
//         kp: 119.375567,
//         kvb: 50601.832279,
//         a: 0.000678,
//         alpha: 0.317813,
//         alpha_s: 5.808506,
//         beta: 0.060150,
//         ccg: 1.3e-12,
//         lambda: 0.0,
//         alpha_p: 0.0,
//     };
// }
