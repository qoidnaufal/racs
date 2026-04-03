use math::matrix::{Matrix, LUMatrix};
use math::vector::VecF;
use math::{vecf, mat};
use mna::state::MnaState;
use components::triode::Triode;

use crate::tree::{WdfPort, ChildrenPorts};

// ================================================================
// Series Adaptor
// ================================================================

pub struct SeriesAdaptor<C1, C2> {
    pub r_port: f64,
    pub a: f64,
    pub b: f64,
    pub b1: f64,
    pub b2: f64,
    pub gamma: f64,
    pub child1: C1,
    pub child2: C2,
}

impl<C1: WdfPort, C2: WdfPort> SeriesAdaptor<C1, C2> {
    #[inline(always)]
    pub fn new(child1: C1, child2: C2) -> Self {
        let r1 = child1.port_resistance();
        let r2 = child2.port_resistance();
        let r_port = r1 + r2;

        Self {
            r_port,
            a: 0.0,
            b: 0.0,
            b1: 0.0,
            b2: 0.0,
            gamma: r1 / r_port,
            child1,
            child2,
        }
    }
}

impl<C1: WdfPort, C2: WdfPort> WdfPort for SeriesAdaptor<C1, C2> {
    #[inline(always)]
    fn port_resistance(&self) -> f64 {
        self.r_port
    }

    #[inline(always)]
    fn reflected(&mut self) -> f64 {
        self.b1 = self.child1.reflected();
        self.b2 = self.child2.reflected();
        self.b = -(self.b1 + self.b2);
        self.b
    }

    #[inline(always)]
    fn set_incident(&mut self, a_parent: f64) {
        let sum = self.b1 + self.b2 + a_parent;
        let a1 = self.b1 - self.gamma * sum;
        let a2 = self.b2 - (1.0 - self.gamma) * sum;

        self.a = a_parent;
        self.child1.set_incident(a1);
        self.child2.set_incident(a2);
    }

    #[inline(always)]
    fn update(&mut self) {
        self.child1.update();
        self.child2.update();

        let r1 = self.child1.port_resistance();
        let r2 = self.child2.port_resistance();
        self.r_port = r1 + r2;
        self.gamma = r1 / self.r_port;
    }

    #[inline(always)]
    fn voltage(&self) -> f64 {
        (self.a + self.b) * 0.5
    }

    #[inline(always)]
    fn current(&self) -> f64 {
        (self.a - self.b) / (2.0 * self.r_port)
    }
}

// ================================================================
// Parallel Adaptor
// ================================================================

pub struct ParallelAdaptor<C1, C2> {
    pub r_port: f64,
    pub a: f64,
    pub b: f64,
    pub b1: f64,
    pub b2: f64,
    pub gamma: f64,
    pub child1: C1,
    pub child2: C2,
}

impl<C1: WdfPort, C2: WdfPort> ParallelAdaptor<C1, C2> {
    #[inline(always)]
    pub fn new(child1: C1, child2: C2) -> Self {
        let r1 = child1.port_resistance();
        let r2 = child2.port_resistance();

        let sum = r1 + r2;
        let r_port = r1 * r2 / sum;
        let gamma = r1 / sum;

        Self {
            r_port,
            a: 0.0,
            b: 0.0,
            b1: 0.0,
            b2: 0.0,
            gamma,
            child1,
            child2,
        }
    }
}

impl<C1: WdfPort, C2: WdfPort> WdfPort for ParallelAdaptor<C1, C2> {
    #[inline(always)]
    fn port_resistance(&self) -> f64 {
        self.r_port
    }

    #[inline(always)]
    fn reflected(&mut self) -> f64 {
        self.b1 = self.child1.reflected();
        self.b2 = self.child2.reflected();
        self.b = self.b1 + self.gamma * (self.b2 - self.b1);
        self.b
    }

    #[inline(always)]
    fn set_incident(&mut self, a_parent: f64) {
        let diff = self.b2 - self.b1;
        let a1 = a_parent + self.gamma * diff;
        let a2 = a_parent - (1.0 - self.gamma) * diff;

        self.a = a_parent;
        self.child1.set_incident(a1);
        self.child2.set_incident(a2);
    }

    #[inline(always)]
    fn update(&mut self) {
        self.child1.update();
        self.child2.update();

        let r1 = self.child1.port_resistance();
        let r2 = self.child2.port_resistance();
        let sum = r1 + r2;
        self.r_port = r1 * r2 / sum;
        self.gamma = r1 / sum;
    }

    #[inline(always)]
    fn voltage(&self) -> f64 {
        (self.a + self.b) * 0.5
    }

    #[inline(always)]
    fn current(&self) -> f64 {
        (self.a - self.b) / (2.0 * self.r_port)
    }
}

// ================================================================
// Selector Switch
// ================================================================

/// Basically just a series adaptor with Rswitch as one of the child
/// Rswitch is either Rclosed or Ropen which you need to define on initiation
pub struct SelectorSwitch<C> {
    pub r_port: f64,
    pub a: f64,
    pub b: f64,
    pub bc: f64,
    pub gamma: f64,
    pub child: C,

    // --- switch state ---
    pub closed: bool,
    pub r_closed: f64,
    pub r_open: f64,
}

impl<C: WdfPort> SelectorSwitch<C> {
    #[inline(always)]
    pub fn new(child: C, r_closed: f64, r_open: f64, closed: bool) -> Self {
        let rc = child.port_resistance();
        let r_switch = if closed { r_closed } else { r_open };
        let r_port = rc + r_switch;

        Self {
            r_port,
            a: 0.0,
            b: 0.0,
            gamma: rc / r_port,
            bc: 0.0,
            child,
            closed,
            r_closed,
            r_open,
        }
    }

    #[inline(always)]
    pub fn set_closed(&mut self, closed: bool) -> bool {
        if self.closed != closed {
            let rc = self.child.port_resistance();
            let r_switch = if closed { self.r_closed } else { self.r_open };

            self.closed = closed;
            self.r_port = rc + r_switch;
            self.gamma = rc / self.r_port;

            return true
        }
        false
    }
}

impl<C: WdfPort> WdfPort for SelectorSwitch<C> {
    #[inline(always)]
    fn port_resistance(&self) -> f64 {
        self.r_port
    }

    #[inline(always)]
    fn reflected(&mut self) -> f64 {
        self.bc = self.child.reflected();
        self.b = -self.bc;
        self.b
    }

    #[inline(always)]
    fn set_incident(&mut self, a_parent: f64) {
        let sum = self.bc + a_parent;
        let ac = self.bc - self.gamma * sum;
        self.a = a_parent;
        self.child.set_incident(ac);
    }

    #[inline(always)]
    fn update(&mut self) {
        self.child.update();

        let rc = self.child.port_resistance();
        let r_switch = if self.closed { self.r_closed } else { self.r_open };

        self.r_port = rc + r_switch;
        self.gamma = rc / self.r_port;
    }

    #[inline(always)]
    fn voltage(&self) -> f64 {
        (self.a + self.b) * 0.5
    }

    #[inline(always)]
    fn current(&self) -> f64 {
        (self.a - self.b) / (2.0 * self.r_port)
    }
}

// ================================================================
// R-type Adaptor
// ================================================================

/// last col & row is for parent -> less arithmetic involved compared to col & row 0
pub struct RTypeAdaptor<const NP: usize, const LEN: usize, C: ChildrenPorts<NP>> {
    /// this adaptor's port resistance
    pub r: f64,
    /// scattering matrix
    pub s: Matrix<LEN, NP>,
    /// a to be sent to the children
    pub a: VecF<NP>,
    /// cached b received from children
    pub b: VecF<NP>,
    /// cached children's r_port
    pub r_ports: VecF<NP>,
    pub children: C,
}

pub fn r_type<const NP: usize, const LEN: usize>(children: impl ChildrenPorts<NP>) -> impl WdfPort {
    RTypeAdaptor::<NP, LEN, _>::new(children)
}

impl<const NP: usize, const LEN: usize, C> RTypeAdaptor<NP, LEN, C>
where
    C: ChildrenPorts<NP>
{
    #[inline(always)]
    pub fn new(children: C) -> Self {
        let mut r_ports = vecf!();
        children.port_resistances(&mut r_ports);
        let r_total: f64 = r_ports.iter().sum();
        let mut s = mat!();

        for i in 0..NP - 1 {
            for j in 0..NP - 1 {
                let factor = if i == j { 1.0 } else { 0.0 };
                s[i * NP + j] = 2.0 * r_ports[j] / r_total - factor;
            }
        }

        let mut g: Matrix<NP, NP> = mat!();
        for i in 0..NP {
            g[i * NP + i] = r_ports[i].recip();
        }

        Self {
            r: r_ports[NP - 1],
            s,
            a: vecf!(),
            b: vecf!(),
            r_ports,
            children,
        }
    }

    #[inline(always)]
    pub fn from_mna<const NS: usize, const VS: usize>(
        mna: &MnaState<NS, VS, NP, LEN>,
        children: C,
    ) -> Self {
        let mut r_ports = vecf!();
        children.port_resistances(&mut r_ports);
        let mut g_p: Matrix<LEN, NP> = mat!();
        let mut a_linear: Matrix<LEN, NP> = mna.a_linear;

        for i in 0..NP {
            let g_port = r_ports[i].recip();
            g_p[i * NP + i] = g_port;
            a_linear[i * NP + i] += g_port
        }

        let mut lu = math::matrix::LUMatrix::INIT;
        if !lu.decompose_square(&a_linear) { panic!("singularity detected") }
        let temp_mat = lu.solve_mat(&g_p);

        let mut s: Matrix<LEN, NP> = mat!();
        for i in 0..NP {
            for j in 0..NP {
                let idx = i * NP + j;
                s[idx] = 2.0 * temp_mat[idx];
                if i == j { s[idx] -= 1.0 }
            }
        }

        Self {
            r: r_ports[0],
            s,
            a: vecf!(),
            b: vecf!(),
            r_ports,
            children,
        }
    }

    #[inline(always)]
    pub fn scatter_all(&self, b_all: &VecF<NP>) -> VecF<NP> {
        let mut a = vecf!();
        for i in 0..NP {
            let mut sum = 0.0;
            for j in 0..NP {
                sum += self.s[i * NP + j] * b_all[j];
            }
            a[i] = sum;
        }
        a
    }
}

impl<const NP: usize, const LEN: usize, C> WdfPort for RTypeAdaptor<NP, LEN, C>
where
    C: ChildrenPorts<NP>
{
    fn port_resistance(&self) -> f64 {
        self.r
    }

    fn reflected(&mut self) -> f64 {
        self.children.reflected_waves(&mut self.b);
        let mut b = 0.0;
        let last_offset = (NP - 1) * NP;
        for i in 0..NP - 1 {
            b += self.s[last_offset + i] * self.b[i];
        }
        b
    }

    fn set_incident(&mut self, a_parent: f64) {
        for i in 0..NP - 1 {
            let row_offset = i * NP;
            let mut a_i = self.s[row_offset + NP - 1] * a_parent;
            for j in 0..NP - 1 {
                a_i += self.s[row_offset + j] * self.b[j];
            }
            self.a[i] = a_i;
        }
        self.children.set_members_incident(&self.a);
    }

    fn update(&mut self) {
        self.children.update_members();
        self.children.port_resistances(&mut self.r_ports);
        self.r = self.r_ports[NP - 1];
    }
}

// ================================================================
// R-type adaptor with Triode as root
// ================================================================

/// NP: number of ports, LEN: internal len of matrix => NP * NP
pub struct TriodeAdaptor<const NP: usize, const LEN: usize> {
    // ===============================
    // Mna State: J * x = k
    // ===============================

    pub j: Matrix<NP, LEN>,
    pub j_linear: Matrix<NP, LEN>,
    pub x: VecF<NP>,
    pub k: VecF<NP>,
    pub k_linear: VecF<NP>,
    pub lu: LUMatrix<NP, LEN>,

    // ===============================
    // Triode parasitic history
    // ===============================
    pub g_caps: VecF<NP>,
    pub hist: VecF<NP>,

    // ===============================
    // Wdf State
    // ===============================

    pub a: VecF<NP>,
    pub b: VecF<NP>,
    pub g_ports: VecF<NP>,
}

impl<const NP: usize, const LEN: usize> TriodeAdaptor<NP, LEN> {
    #[inline(always)]
    pub fn new(g_ports: VecF<NP>, b: VecF<NP>) -> Self {
        let mut j_linear = mat!();
        for i in 0..NP { j_linear[i * NP + i] = g_ports[i] }

        let mut k_linear = vecf!();
        g_ports.iter().zip(&b).zip(&mut k_linear)
            .for_each(|((g, b), k)| *k = g * b);

        Self {
            j: mat!(),
            j_linear,
            x: vecf!(),
            k: vecf!(),
            k_linear,
            lu: LUMatrix::INIT,
            g_caps: vecf!(),
            hist: vecf!(),
            a: vecf!(),
            b,
            g_ports,
        }
    }

    #[inline(always)]
    pub fn set_sample_rate(&mut self, sample_rate: f64) {
        let tr = sample_rate.recip();
        self.g_caps.chunks_exact_mut(3).for_each(|g_caps| {
            g_caps[0] = 2.0 * Triode::CAG * tr;
            g_caps[1] = 2.0 * Triode::CGK * tr;
            g_caps[2] = 2.0 * Triode::CAK * tr;
        });
    }

    #[inline(always)]
    pub fn set_incident(&mut self, b: VecF<NP>) {
        self.b = b;

        for i in 0..NP {
            self.k[i] = self.k_linear[i] + (self.b[i] * self.g_ports[i])
        }
    }

    /// i_p = triode.ip - g_plate * (v_p - v_k) - g_trans * (v_g - v_k);
    /// i_g = triode.ig - g_grid * (v_g - v_k);
    pub fn stamp_current_source<const IC: usize>(&mut self, n1: usize, n2: usize, i: f64) {
        self.k[n1] -= i;
        self.k[n2] += i;
    }

    /// [0] p, [1] g, [2] k
    /// [3] p, [4] g, [5] k <- if there are 2 triodes as root
    /// 
    /// Plate conductance (dIp / dVp)
    /// Grid conductance (dIg / dVg)
    #[inline(always)]
    pub fn stamp_conductances(&mut self, n1: usize, nk: usize, g: f64) {
        self.j[n1 * NP + n1] += g;
        self.j[n1 * NP + nk] -= g;
        self.j[nk * NP + n1] -= g;
        self.j[nk * NP + nk] += g;
    }

    /// [0] p, [1] g, [2] k
    /// [3] p, [4] g, [5] k <- if there are 2 triodes as root
    /// 
    /// Transconductance (dIp / dVg)
    #[inline(always)]
    pub fn stamp_transconductances(&mut self, np: usize, ng: usize, nk: usize, g_m: f64) {
        self.j[np * NP + ng] += g_m;
        self.j[np * NP + nk] -= g_m;
        self.j[nk * NP + ng] -= g_m;
        self.j[nk * NP + nk] += g_m;
    }
}

// impl TriodeAdaptor<3, 9> {
//     pub fn new<P1, P2, P3>(p_port: &mut P1, g_port: &mut P2, k_port: &mut P3) -> Self
//     where
//         P1: WdfPort,
//         P2: WdfPort,
//         P3: WdfPort,
//     {
//         let gp = p_port.port_resistance().recip();
//         let gg = g_port.port_resistance().recip();
//         let gk = k_port.port_resistance().recip();

//         let bp = p_port.reflected();
//         let bg = g_port.reflected();
//         let bk = k_port.reflected();

//         let j_linear = mat!(3 => [
//             gp, 0.0, 0.0,
//             0.0, gg, 0.0,
//             0.0, 0.0, gk,
//         ]);

//         let k_linear = vecf!([bp * gp, bg * gg, bk * gk]);

//         Self {
//             j: mat!(),
//             j_linear,
//             x: vecf!(),
//             k: vecf!(),
//             k_linear,
//             lu: LUMatrix::INIT,
//             g_caps: vecf!(),
//             hist: vecf!(),
//             a: vecf!(),
//             b: vecf!([bp, bg, bk]),
//             g_ports: vecf!([gp, gg, gk]),
//         }
//     }

//     #[inline(always)]
//     pub fn stamp_conductances(&mut self, g_plate: f64, g_trans: f64, g_grid: f64) {
//         self.j[0 * 3 + 0] += g_plate;
//         self.j[0 * 3 + 2] -= g_plate;
//         self.j[2 * 3 + 0] -= g_plate;
//         self.j[2 * 3 + 2] += g_plate;

//         self.j[1 * 3 + 1] += g_grid;
//         self.j[1 * 3 + 2] -= g_grid;
//         self.j[2 * 3 + 1] -= g_grid;
//         self.j[2 * 3 + 2] += g_grid;

//         self.j[0 * 3 + 1] += g_trans;
//         self.j[0 * 3 + 2] -= g_trans;
//         self.j[2 * 3 + 1] -= g_trans;
//         self.j[2 * 3 + 2] += g_trans;
//     }

//     /// This MUST be called every sample before the solver starts
//     pub fn prepare_sample(&mut self, bp: f64, bg: f64, bk: f64) {
//         self.b[0] = bp;
//         self.b[1] = bg;
//         self.b[2] = bk;

//         // Refresh the RHS vector (Norton Currents: J = b / R)
//         self.k[0] = self.k_linear[0] + (bp * self.g_ports[0]);
//         self.k[1] = self.k_linear[1] + (bg * self.g_ports[1]);
//         self.k[2] = self.k_linear[2] + (bk * self.g_ports[2]);
//     }

//     pub fn init_parasitics(&mut self, sample_rate: f64) {
//         let t = 1.0 / sample_rate;
//         self.g_caps[0] = (2.0 * Triode::CAG) / t;
//         self.g_caps[1] = (2.0 * Triode::CGK) / t;
//         self.g_caps[2] = (2.0 * Triode::CAK) / t;

//         // Stamp these into j_linear once
//         let VecF { data: [g_ag, g_gk, g_ak] } = self.g_caps;
        
//         // C_ag (Node 0 to 1)
//         self.j_linear[0*3+0] += g_ag; self.j_linear[0*3+1] -= g_ag;
//         self.j_linear[1*3+0] -= g_ag; self.j_linear[1*3+1] += g_ag;
        
//         // C_gk (Node 1 to 2)
//         self.j_linear[1*3+1] += g_gk; self.j_linear[1*3+2] -= g_gk;
//         self.j_linear[2*3+1] -= g_gk; self.j_linear[2*3+2] += g_gk;
        
//         // C_ak (Node 0 to 2)
//         self.j_linear[0*3+0] += g_ak; self.j_linear[0*3+2] -= g_ak;
//         self.j_linear[2*3+0] -= g_ak; self.j_linear[2*3+2] += g_ak;
//     }

//     pub fn prepare_sample_with_parasitics(&mut self, bp: f64, bg: f64, bk: f64) {
//         // 1. Standard WDF Norton currents
//         self.prepare_sample(bp, bg, bk); 

//         // 2. Add Capacitor Norton currents (History)
//         let i_ag = self.g_caps[0] * self.hist[0]; // v_ag
//         let i_gk = self.g_caps[1] * self.hist[1]; // v_gk
//         let i_ak = self.g_caps[2] * self.hist[2]; // v_ak

//         // Node 0 (Plate): receives from C_ag and C_ak
//         self.k[0] += i_ag + i_ak;
//         // Node 1 (Grid): receives from C_gk and sends to C_ag
//         self.k[1] += i_gk - i_ag;
//         // Node 2 (Cathode): sends to C_gk and C_ak
//         self.k[2] -= i_gk + i_ak;
//     }

//     pub fn update_history(&mut self, v_p: f64, v_g: f64, v_k: f64) {
//         // Store current voltages for the next sample's Norton source
//         self.hist[0] = v_p - v_g;
//         self.hist[1] = v_g - v_k;
//         self.hist[2] = v_p - v_k;
//     }

//     pub fn process(&mut self) {
//         let vgk = self.x[1] - self.x[2];
//         let vak = self.x[0] - self.x[2];
//     }

//     pub fn stamp_triode_iteration(&mut self, v_p: f64, v_g: f64, v_k: f64, model: TriodeModel) {
//         let state = Triode::calculate(v_p - v_k, v_g - v_k, model);

//         self.j[0*3 + 0] += state.g_plate; // dIp/dVp
//         self.j[0*3 + 1] += state.g_trans; // dIp/dVg
//         self.j[0*3 + 2] -= (state.g_plate + state.g_trans); // dIp/dVk

//         self.j[1*3 + 1] += state.g_grid;  // dIg/dVg
//         self.j[1*3 + 2] -= state.g_grid;  // dIg/dVk

//         self.j[2*3 + 0] -= state.g_plate;
//         self.j[2*3 + 1] -= (state.g_trans + state.g_grid);
//         self.j[2*3 + 2] += (state.g_plate + state.g_trans + state.g_grid);

//         self.k[0] += state.ip;
//         self.k[1] += state.ig;
//         self.k[2] -= (state.ip + state.ig);
//     }
// }

// ================================================================
// Helper function
// ================================================================

/// v = (a + b) / 2.0
#[inline(always)]
pub fn get_a(v: f64, b: f64) -> f64 {
     2.0 * v - b
}
