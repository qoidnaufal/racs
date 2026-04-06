use components::triode::*;
use wdf::linear_elements::*;
use wdf::adaptor::*;
use math::{vecf, mat};
use math::vector::VecF;
use math::matrix::Matrix;
use wdf::tree::WdfPort;

const NP: usize = 6; // num-ports
const LEN: usize = NP * NP; // internal len of the matrix (data is stored as flat array)

type CathodePort = ParallelAdaptor<ParallelAdaptor<Resistor, Capacitor>, SelectorSwitch<Capacitor>>;

pub struct Stage1 {
    pub grid_port: ParallelAdaptor<VoltageSource, Resistor>,
    pub cathode_port: CathodePort,
    pub anode_port: SeriesAdaptor<VoltageSource, Resistor>,
    // --- Triode's parasitic capacitances ---
    pub cgk: Capacitor,
    pub cag: Capacitor,
    pub cak: Capacitor,
    // --- Triode model ---
    pub v1a: TriodeModel,
    // --- Triode's parasitic capacitances ---
    pub adaptor: RTypeAdaptor<LEN, NP>,
}

impl Stage1 {
    pub fn new(sample_rate: f64) -> Self {
        let grid_port = grid_port();
        let cathode_port = cathode_port();
        let anode_port = anode_port();
        let cgk = Capacitor::new(Triode::CGK, sample_rate);
        let cag = Capacitor::new(Triode::CAG, sample_rate);
        let cak = Capacitor::new(Triode::CAK, sample_rate);

        let r_ports = vecf!([
            0.0,
            cathode_port.port_resistance(),
            anode_port.port_resistance(),
            cgk.port_resistance(),
            cak.port_resistance(),
            cag.port_resistance(),
        ]);
        let y = build_admittance(&State::INIT);
        let adaptor = RTypeAdaptor::new(r_ports, y);

        Self {
            grid_port,
            cathode_port,
            anode_port,
            cgk,
            cag,
            cak,
            v1a: TriodeModel::Rsd1,
            adaptor,
        }
    }

    pub fn process(&mut self, v_in: f64) -> f64 {
        self.grid_port.child1.set_voltage(v_in);
        self.scatter_up();

        let mut r_ports = self.branch_r_ports();
        // incident waves from subtrees (upward-reflected b values)
        let a_g = self.adaptor.a;             // root port incident = b from grid tree
        let a_k = self.adaptor.b_children[1]; // cathode subtree
        let a_p = self.adaptor.b_children[2]; // anode subtree

        let state = Triode::solve_newton_raphson(
            a_g, a_k, a_p,
            r_ports[0], r_ports[1], r_ports[2],
            self.v1a
        );
        let new_y = build_admittance(&state);
        r_ports[0] = 0.0;

        self.adaptor.update_admittance(r_ports, new_y);
        self.adaptor.scatter();

        self.grid_port.set_incident(self.adaptor.b);
        self.cathode_port.set_incident(self.adaptor.child_a(0));
        self.anode_port.set_incident(self.adaptor.child_a(1));
        self.cgk.set_incident(self.adaptor.child_a(2));
        self.cak.set_incident(self.adaptor.child_a(3));
        self.cag.set_incident(self.adaptor.child_a(4));

        self.update();

        self.anode_port.voltage()
    }

    #[inline(always)]
    pub fn branch_r_ports(&self) -> VecF<NP> {
        vecf!([
            self.grid_port.port_resistance(),
            self.cathode_port.port_resistance(),
            self.anode_port.port_resistance(),
            self.cgk.port_resistance(),
            self.cak.port_resistance(),
            self.cag.port_resistance(),
        ])
    }

    #[inline(always)]
    pub fn update(&mut self) {
        self.grid_port.update();
        self.cathode_port.update();
        self.anode_port.update();
        self.cgk.update();
        self.cag.update();
        self.cak.update();
    }

    #[inline(always)]
    pub fn scatter_up(&mut self) {
        let b_grid = self.grid_port.reflected();
        let b_cathode = self.cathode_port.reflected();
        let b_anode = self.anode_port.reflected();
        let b_cgk = self.cgk.reflected();
        let b_cak = self.cak.reflected();
        let b_cag = self.cag.reflected();

        self.adaptor.a = b_grid;
        self.adaptor.set_child_b(0, b_cathode);
        self.adaptor.set_child_b(1, b_anode);
        self.adaptor.set_child_b(2, b_cgk);
        self.adaptor.set_child_b(3, b_cak);
        self.adaptor.set_child_b(4, b_cag);
        self.adaptor.scatter();
    }
}

#[inline(always)]
fn grid_port() -> ParallelAdaptor<VoltageSource, Resistor> {
    let v_in = VoltageSource::new(1e-9);
    let r1 = Resistor::new(1e6);
    ParallelAdaptor::new(v_in, r1)
}

#[inline(always)]
fn cathode_port() -> CathodePort {
    let r2 = Resistor::new(1.5e3);
    let c1 = Capacitor::new(0.47e-6, 48e3);
    let c2 = Capacitor::new(15e-6, 48e3);
    let bass_shift = SelectorSwitch::new(c2, 1.0, 15e3, true);
    let p1 = ParallelAdaptor::new(r2, c1);
    ParallelAdaptor::new(p1, bass_shift)
}

#[inline(always)]
fn anode_port() -> SeriesAdaptor<VoltageSource, Resistor> {
    let r4 = Resistor::new(150e3);
    let mut vs = VoltageSource::new(1.0);
    vs.set_voltage(405.0);
    SeriesAdaptor::new(vs, r4)
}

#[inline(always)]
fn build_admittance(state: &State) -> Matrix<LEN, NP> {
    let gm = state.g_m;
    let gp = state.g_plate;
    let gg = state.g_grid;

    //   G                K                 P
    let yn = [
         gg,             -gg,               0.0,  // I_g
       -(gg + gm),        gg + gm + gp,    -gp ,  // I_k = -(I_g + I_p)
         gm,            -(gm + gp),         gp ,  // I_p
    ];

    // Incidence A[port][node]:
    let a = [
         1.0,  0.0,  0.0,  // port 0: grid tree (G)
         0.0,  1.0,  0.0,  // port 1: cathode tree (K)
         0.0,  0.0,  1.0,  // port 2: anode tree (P)
         1.0, -1.0,  0.0,  // port 3: CGK (+ at G, − at K)
         0.0, -1.0,  1.0,  // port 4: CAK (+ at P, − at K)
        -1.0,  0.0,  1.0,  // port 5: CAG (+ at P, − at G)
    ];

    // Y_port = A · Y_n · Aᵀ
    let mut y: Matrix<LEN, NP> = mat!();
    for i in 0..NP {
        for j in 0..NP {
            let mut v = 0.0;
            for r in 0..3 {
                for c in 0..3 {
                    v += a[i * 3 + r] * yn[r * 3 + c] * a[j * 3 + c];
                }
            }
            y[i * NP + j] = v;
        }
    }
    y
}

#[inline(always)]
pub fn build_admittance2(state: &State) -> Matrix<LEN, NP> {
    let gm = state.g_m;
    let gp = state.g_plate;
    let gg = state.g_grid;

    mat!((LEN, NP) => [
          gg,               -gg,                         0.0,         2.0 * gg,                         gg,                        -gg,
        -(gg + gm),          gg + gm + gp,               -gp,       -(2.0 * gg + 2.0 * gm + gp),      -(gg + gm + 2.0 * gp),        gg + gm - gp,
          gm,              -(gm + gp),                    gp,         2.0 * gm + gp,                    gm + 2.0 * gp,              gp - gm,
          2.0 * gg + gm,   -(2.0 * gg + gm + gp),         gp,         4.0 * gg + 2.0 * gm + gp,         2.0 * gg + gm + 2.0 * gp,   gp - 2.0 * gg - gm,
          gg + 2.0 * gm,   -(gg + 2.0 * gm + 2.0 * gp),   2.0 * gp,   2.0 * gg + 4.0 * gm + 2.0 + gp,   gg + 2.0 * gm + 4.0 * gp,   2.0 * gp - gg - 2.0 * gm,
          gm - gg,         -(gm + gp - gg),               gp,         2.0 * gm - 2.0 * gg + gp,         gm - gg + 2.0 * gp,         gp - gm + gg
    ])
}

#[cfg(test)]
mod stage1 {
    use super::*;

    #[test]
    fn stage1() {
        const N: usize = 100_000;
        let mut stage1 = Stage1::new(48e3);
        let start = std::time::Instant::now();
        for _ in 0..N {
            stage1.process(0.0);
        }
        let end = start.elapsed();
        println!("output: {}", stage1.anode_port.voltage());
        println!("time per sample: {:?}", end / N as u32);
    }
}
