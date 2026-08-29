use core::cell::Cell;

use super::diode::VT;

pub struct Params {
    polarity: Polarity,
    beta    : f64,
    lambda  : f64,
    i_s     : f64,
    isr     : f64,
    vth     : f64,
    vthtc   : f64,
    b_tce   : f64,
    n_vt    : f64,
    nr_vt   : f64,
}

pub struct DeviceParams<const N: usize> {
    polarity: [f64; N],
    beta    : [f64; N],
    lambda  : [f64; N],
    i_s     : [f64; N],
    isr     : [f64; N],
    vth     : [f64; N],
    vthtc   : [f64; N],
    b_tce   : [f64; N],
    n_vt    : [f64; N],
    nr_vt   : [f64; N],
}

#[derive(Clone, Copy)]
pub enum Polarity {
    NChannel,
    PChannel,
}

#[derive(Clone, Copy)]
pub enum JfetModel {
    J112,
    J201,
    J2N5457,
    BF245B,
}

impl Polarity {
    fn sign(self) -> f64 {
        match self {
            Polarity::NChannel =>  1.0,
            Polarity::PChannel => -1.0,
        }
    }
}

impl JfetModel {
    fn params<'a>(self) -> &'a Params {
        match self {
            JfetModel::J112    => &Params::J112,
            JfetModel::J201    => &Params::J201,
            JfetModel::J2N5457 => &Params::J2N5457,
            JfetModel::BF245B  => &Params::BF245B,
        }
    }
}

// jfet models: https://github.com/hanhha/SPICELIB/blob/master/jfet.lib
impl Params {
    //     .model J201	NJF(Beta=1.621m Betatce=-.5 Rd=1 Rs=1 Lambda=2.236m Vto=-.6
    // +		Vtotc=-2.5m Is=114.5f Isr=1.091p N=1 Nr=2 Xti=3 Alpha=506.8u
    // +		Vk=251.7 Cgd=4.667p M=.2271 Pb=.5 Fc=.5 Cgs=2.992p Kf=604.2E-18
    // +		Af=1)
    // *		National	pid=52		case=TO92
    // *		88-08-02 rmn	BVmin=40
    const J201: Self = Self {
        polarity:  Polarity::NChannel,
        beta    :  1.621e-3,
        lambda  :  2.236e-3,
        i_s     :  114.5e-15,
        isr     :  1.091e-12,
        vth     : -0.6,
        vthtc   : -2.5e-3,
        b_tce   : -0.5,
        n_vt    :  1.0 * VT,
        nr_vt   :  2.0 * VT,
    };

    //     .model J112	NJF(Beta=5.695m Betatce=-.5 Rd=1 Rs=1 Lambda=13m Vto=-2.057
    // +		Vtotc=-2.5m Is=205.2f Isr=1.988p N=1 Nr=2 Xti=3 Alpha=20.98u
    // +		Vk=123.7 Cgd=6.46p M=.4069 Pb=1 Fc=.5 Cgs=5.74p Kf=75.98E-18
    // +		Af=1)
    // *		National	pid=51		case=TO92
    // *		88-07-13 bam	BVmin=35
    const J112: Self = Self {
        polarity:  Polarity::NChannel,
        beta    :  5.695e-3,
        lambda  :  13e-3,
        i_s     :  205.2e-15,
        isr     :  1.988e-12,
        vth     : -2.057,
        vthtc   : -2.5e-3,
        b_tce   : -0.5,
        n_vt    :  1.0 * VT,
        nr_vt   :  2.0 * VT,
    };

    //     .model J2N5457	NJF(Beta=1.125m Betatce=-.5 Rd=1 Rs=1 Lambda=2.3m Vto=-1.372
    // +		Vtotc=-2.5m Is=181.3f Isr=1.747p N=1 Nr=2 Xti=3 Alpha=2.543u
    // +		Vk=152.2 Cgd=4p M=.3114 Pb=.5 Fc=.5 Cgs=4.627p Kf=10.45E-18
    // +		Af=1)
    // *		National	pid=55		case=TO92
    // *		88-08-03 rmn	BVmin=25
    const J2N5457: Self = Self {
        polarity:  Polarity::NChannel,
        beta    :  1.125e-3,
        lambda  :  2.3e-3,
        i_s     :  181.3e-15,
        isr     :  1.747e-12,
        vth     : -1.372,
        vthtc   : -2.5e-3,
        b_tce   : -0.5,
        n_vt    :  1.0 * VT,
        nr_vt   :  2.0 * VT,
    };

    //     .model BF245B	NJF(Beta=1.6m Betatce=-.5 Rd=1 Rs=1 Lambda=3.1m Vto=-2.29
    // +		Vtotc=-2.5m Is=33.57f Isr=322.4f N=1 Nr=2 Xti=3 Alpha=311.7u
    // +		Vk=243.6 Cgd=3.35p M=.3622 Pb=1 Fc=.5 Cgs=3.736p Kf=13.56E-18
    // +		Af=1)
    // *		National	pid=50		case=TO92
    // *		88-08-01 rmn	BVmin=30
    const BF245B: Self = Self {
        polarity:  Polarity::NChannel,
        beta    :  1.6e-3,
        lambda  :  3.1e-3,
        i_s     :  33.57e-15,
        isr     :  322.4e-15,
        vth     : -2.29,
        vthtc   : -2.5e-3,
        b_tce   : -0.5,
        n_vt    :  1.0 * VT,
        nr_vt   :  2.0 * VT,
    };

    fn v_crit(&self) -> f64 {
        super::diode::v_crit(self.n_vt, self.i_s)
    }
}

impl<const N: usize> DeviceParams<N> {
    fn new(models: [JfetModel; N]) -> Self {
        let mut this = Self {
            polarity: [0f64; N],
            beta: [0f64; N],
            lambda: [0f64; N],
            i_s: [0f64; N],
            isr: [0f64; N],
            vth: [0f64; N],
            vthtc: [0f64; N],
            b_tce: [0f64; N],
            n_vt: [0f64; N],
            nr_vt: [0f64; N],
        };

        models.iter().enumerate().for_each(|(i, m)| {
            let params = m.params();
            this.polarity[i] = params.polarity.sign();
            this.beta[i] = params.beta;
            this.lambda[i] = params.lambda;
            this.i_s[i] = params.i_s;
            this.isr[i] = params.isr;
            this.vth[i] = params.vth;
            this.vthtc[i] = params.vthtc;
            this.b_tce[i] = params.b_tce;
            this.n_vt[i] = params.n_vt;
            this.nr_vt[i] = params.nr_vt;
        });

        this
    }

    fn update(&mut self, params: &Params, idx: usize) {
        self.polarity[idx] = params.polarity.sign();
        self.beta[idx] = params.beta;
        self.lambda[idx] = params.lambda;
        self.i_s[idx] = params.i_s;
        self.isr[idx] = params.isr;
        self.vth[idx] = params.vth;
        self.vthtc[idx] = params.vthtc;
        self.n_vt[idx] = params.n_vt;
        self.nr_vt[idx] = params.nr_vt;
    }
}

pub struct JfetOutput {
    pub i_gd_eq: f64,
    pub i_gs_eq: f64,
    pub i_ds_eq: f64,
    pub ggd: f64,
    pub ggs: f64,
    pub gm: f64,
}

pub struct JfetDevices<const N: usize> {
    pub models: [JfetModel; N],
    params: DeviceParams<N>,
    v_crit: [f64; N],
    v_gs_prev: Cell<[f64; N]>,
    v_gd_prev: Cell<[f64; N]>,
}

impl<const N: usize> JfetDevices<N> {
    pub fn new(models: [JfetModel; N]) -> Self {
        let v_crit = models.map(|q| q.params().v_crit());
        let params = DeviceParams::new(models);

        Self {
            models,
            params,
            v_crit,
            v_gs_prev: Cell::new([0f64; N]),
            v_gd_prev: Cell::new([0f64; N]),
        }
    }

    pub fn set_device(&mut self, model: JfetModel, idx: usize) {
        let params = model.params();
        self.models[idx] = model;
        self.params.update(params, idx);
        self.v_crit[idx] = params.v_crit();
        self.v_gs_prev.get_mut()[idx] = 0.0;
        self.v_gd_prev.get_mut()[idx] = 0.0;
    }

    #[inline]
    fn get_v_gs_prev_at(&self, idx: usize) -> f64 {
        self.v_gs_prev.as_array_of_cells()[idx].get()
    }

    #[inline]
    fn get_v_gd_prev_at(&self, idx: usize) -> f64 {
        self.v_gd_prev.as_array_of_cells()[idx].get()
    }

    #[inline]
    fn set_v_gs_prev(&self, v_gs: f64, idx: usize) {
        self.v_gs_prev.as_array_of_cells()[idx].set(v_gs);
    }

    #[inline]
    fn set_v_gd_prev(&self, v_gd: f64, idx: usize) {
        self.v_gd_prev.as_array_of_cells()[idx].set(v_gd);
    }

    #[inline]
    fn lim(&self, v_gs: f64, v_gd: f64, nvt: f64, vth: f64, idx: usize) -> (f64, f64) {
        let v_gs_prev = self.get_v_gs_prev_at(idx);
        let v_gd_prev = self.get_v_gd_prev_at(idx);

        let v_gs = super::diode::pnjlim(v_gs, v_gs_prev, self.v_crit[idx], nvt);
        let v_gd = super::diode::pnjlim(v_gd, v_gd_prev, self.v_crit[idx], nvt);
        let v_gs = fet_lim(v_gs, v_gs_prev, vth);
        let v_gd = fet_lim(v_gd, v_gd_prev, vth);

        self.set_v_gs_prev(v_gs, idx);
        self.set_v_gd_prev(v_gd, idx);

        (v_gs, v_gd)
    }

    #[inline]
    fn setup<'a>(&'a self, v_g: f64, v_d: f64, v_s: f64, idx: usize) -> (&'a Params, f64, f64, f64) {
        let model = self.models[idx];
        let params = model.params();
        let sign = params.polarity.sign();

        let v_gs = (v_g - v_s) * sign;
        let v_ds = (v_d - v_s) * sign;
        let v_gd = v_gs - v_ds;

        (params, v_gs, v_gd, v_ds)
    }

    pub fn calc(&self, v_g: f64, v_d: f64, v_s: f64, idx: usize) -> JfetOutput {
        let (params, v_gs, v_gd, v_ds) = self.setup(v_g, v_d, v_s, idx);
        let (v_gs, v_gd) = self.lim(v_gs, v_gd, params.n_vt, params.vth, idx);
        calc_inner(params, v_gs, v_gd, v_ds)
    }

    pub fn calc_dc(&self, v_g: f64, v_d: f64, v_s: f64, idx: usize) -> JfetOutput {
        let (params, v_gs, v_gd, v_ds) = self.setup(v_g, v_d, v_s, idx);
        calc_inner(params, v_gs, v_gd, v_ds)
    }
}

fn calc_inner(params: &Params, v_gs: f64, v_gd: f64, v_ds: f64) -> JfetOutput {
    let (igs0, digs_dvgs0) = super::bjt::gp::calc_ig(v_gs, params.n_vt, params.i_s);
    let (igs1, digs_dvgs1) = super::bjt::gp::calc_ig(v_gs, params.nr_vt, params.isr);

    let igs = igs0 + igs1 + super::bjt::G_MIN * v_gs;
    let ggs = digs_dvgs0 + digs_dvgs1 + super::bjt::G_MIN;

    let (igd0, digd_dvgd0) = super::bjt::gp::calc_ig(v_gd, params.n_vt, params.i_s);
    let (igd1, digd_dvgd1) = super::bjt::gp::calc_ig(v_gd, params.nr_vt, params.isr);

    let igd = igd0 + igd1 + super::bjt::G_MIN * v_gd;
    let ggd = digd_dvgd0 + digd_dvgd1 + super::bjt::G_MIN;

    let mut id = 0.0;
    let mut gm = 0.0;
    let mut gds = 0.0;

    let delta0 = v_gs - params.vth;
    let delta1 = v_gd - params.vth;
    let bl = params.beta * params.lambda;

    if v_ds > 0.0 {
        let delta_x2 = 2.0 * delta0;
        let b_lvds_p1 = params.beta * (1.0 + params.lambda * v_ds);

        if delta0 > 0.0 && delta0 < v_ds {
            let delta_sq = delta0 * delta0;
            id = b_lvds_p1 * delta_sq;
            gm = b_lvds_p1 * delta_x2;
            gds = bl * delta_sq;
        } else if v_ds < delta0 {
            let delta_x2_m_vds = delta_x2 - v_ds;
            id = b_lvds_p1 * delta_x2_m_vds * v_ds;
            gm = b_lvds_p1 * 2.0 * v_ds;
            gds = b_lvds_p1 * 2.0 * (delta0 - v_ds) + bl * v_ds * delta_x2_m_vds;
        }
    } else if v_ds < 0.0 {
        let delta_x2 = 2.0 * delta1;
        let b_lvds_m1 = params.beta * (1.0 - params.lambda * v_ds);

        if delta1 > 0.0 && delta1 < -v_ds {
            let delta_sq = delta1 * delta1;
            id = -b_lvds_m1 * delta_sq;
            gm = -b_lvds_m1 * 2.0 * delta1;
            gds = bl * delta_sq + b_lvds_m1 * delta_x2;
        } else if -v_ds < delta1 {
            let delta_x2_p_vds = delta_x2 + v_ds;
            id = b_lvds_m1 * delta_x2_p_vds * v_ds;
            gm = b_lvds_m1 * 2.0 * v_ds;
            gds = b_lvds_m1 * delta_x2 - bl * v_ds * delta_x2_p_vds;
        }
    }

    let sign = params.polarity.sign();
    let i_gs_eq = (igs - ggs * v_gs) * sign;
    let i_gd_eq = (igd - ggd * v_gd) * sign;
    let i_ds_eq = (id - gm.mul_add(v_gs, gds * v_ds)) * sign;

    JfetOutput {
        i_gd_eq,
        i_gs_eq,
        i_ds_eq,
        ggd,
        ggs,
        gm,
    }
}

fn fet_lim(mut v_new: f64, v_old: f64, vth: f64) -> f64 {
    let vtsthi = (2.0 * (v_old - vth)).abs() + 2.0;
    let vtstlo = (v_old - vth).abs() + 1.0;
    let vtox = vth + 3.5;
    let delv = v_new - v_old;

    if v_old >= vth {
        if v_old >= vtox {
            if delv <= 0.0 {
                // going off
                if v_new >= vtox {
                    if -delv > vtstlo { v_new = v_old - vtstlo }
                } else {
                    v_new = f64::max(v_new, vth + 2.0);
                }
            } else {
                // staying on
                if delv >= vtsthi { v_new = v_old + vtsthi }
            }
        } else {
            // middle region
            if delv <= 0.0 {
                v_new = f64::max(v_new, vth - 0.5);
            } else {
                v_new = f64::min(v_new, vth + 4.0);
            }
        }
    } else {
        // off
        if delv <= 0.0 {
            if -delv > vtsthi { v_new = v_old - vtsthi }
        } else {
            let vtemp = vth + 0.5;
            if v_new <= vtemp {
                if delv > vtstlo { v_new = v_old + vtstlo }
            } else {
                v_new = vtemp;
            }
        }
    }
    v_new
}
