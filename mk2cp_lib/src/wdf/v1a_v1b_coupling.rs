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
type GridPort = ParallelAdaptor<VoltageSource, Resistor>;
// type AnodePort = SeriesAdaptor<VoltageSource, Resistor>;
type AnodePort = VoltageSource;

pub struct Stage1 {
    pub grid_port: GridPort,
    pub anode_port: AnodePort,
    pub cathode_port: CathodePort,
    // --- Triode's parasitic capacitances ---
    pub cgk: Capacitor,
    pub cag: Capacitor,
    pub cak: Capacitor,
    // --- Wdf Adaptor ---
    pub adaptor: RootRTypeAdaptor<LEN, NP>,
    pub r_ports: VecF<NP>,
    // --- Triode model ---
    pub v1a: TriodeModel,
    // --- Dirty state: pot change, etc ---
    pub is_dirty: bool,
}

impl Stage1 {
    pub fn new(sample_rate: f64) -> Self {
        let grid_port = grid_port();
        let anode_port = anode_port();
        let cathode_port = cathode_port();
        let cgk = Capacitor::new(Triode::CGK, sample_rate);
        let cag = Capacitor::new(Triode::CAG, sample_rate);
        let cak = Capacitor::new(Triode::CAK, sample_rate);

        let r_ports = vecf!([
            grid_port.port_resistance(),
            anode_port.port_resistance(),
            cathode_port.port_resistance(),
            cgk.port_resistance(),
            cag.port_resistance(),
            cak.port_resistance(),
        ]);
        // let state_init = Triode::calculate(0.0, 0.0, TriodeModel::Rsd1);
        // let y = build_admittance(&state_init);
        let y = build_admittance(&State::INIT);
        let adaptor = RootRTypeAdaptor::new(&r_ports, y);

        Self {
            grid_port,
            anode_port,
            cathode_port,
            cgk,
            cag,
            cak,
            adaptor,
            r_ports,
            v1a: TriodeModel::Rsd1,
            is_dirty: false,
        }
    }

    pub fn process(&mut self, v_in: f64) -> f64 {
        if self.is_dirty { self.update_all() }

        self.grid_port.child1.set_voltage(v_in);
        self.collect_children_waves();

        let out = Triode::solve_newton_raphson(
            &self.adaptor.b_children.data,
            &self.r_ports.data,
            self.v1a
        );

        self.adaptor.a_children[0] = 2.0 * out.v_g - self.adaptor.b_children[0];  // grid
        self.adaptor.a_children[1] = 2.0 * out.v_p - self.adaptor.b_children[1];  // anode
        self.adaptor.a_children[2] = 2.0 * out.v_k - self.adaptor.b_children[2];  // cathode

        // Differential capacitor ports: voltage is the node-pair voltage
        self.adaptor.a_children[3] = 2.0 * (out.v_g - out.v_k) - self.adaptor.b_children[3];  // CGK: G-K
        self.adaptor.a_children[4] = 2.0 * (out.v_p - out.v_g) - self.adaptor.b_children[4];  // CAG: P-G
        self.adaptor.a_children[5] = 2.0 * (out.v_p - out.v_k) - self.adaptor.b_children[5];  // CAK: P-K

        let y = build_admittance(&out.state);

        // let i0 = vecf!([out.ig, out.ip, -(out.ig + out.ip), 0.0, 0.0, 0.0]);

        self.adaptor.update_admittance(&self.r_ports, y);
        self.adaptor.scatter();
        self.scatter_down();

        println!("b_g={:.4} b_p={:.4} b_k={:.4}", 
            self.adaptor.child_b(0),
            self.adaptor.child_b(1), 
            self.adaptor.child_b(2));

        println!("a_g={:.4} a_p={:.4} a_k={:.4}",
            self.adaptor.child_a(0),
            self.adaptor.child_a(1),
            self.adaptor.child_a(2));

        self.anode_port.voltage()
    }

    #[inline(always)]
    pub fn update_all(&mut self) {
        self.grid_port.update();
        self.anode_port.update();
        self.cathode_port.update();
        self.cgk.update();
        self.cag.update();
        self.cak.update();

        self.r_ports[0] = self.grid_port.port_resistance();
        self.r_ports[1] = self.anode_port.port_resistance();
        self.r_ports[2] = self.cathode_port.port_resistance();
        self.r_ports[3] = self.cgk.port_resistance();
        self.r_ports[4] = self.cag.port_resistance();
        self.r_ports[5] = self.cak.port_resistance();
    }

    #[inline(always)]
    /// collect children's reflected waves
    pub fn collect_children_waves(&mut self) {
        let b_grid = self.grid_port.reflected();
        let b_anode = self.anode_port.reflected();
        let b_cathode = self.cathode_port.reflected();
        let b_cgk = self.cgk.reflected();
        let b_cag = self.cag.reflected();
        let b_cak = self.cak.reflected();

        self.adaptor.set_child_b(0, b_grid);
        self.adaptor.set_child_b(1, b_anode);
        self.adaptor.set_child_b(2, b_cathode);
        self.adaptor.set_child_b(3, b_cgk);
        self.adaptor.set_child_b(4, b_cag);
        self.adaptor.set_child_b(5, b_cak);
    }

    #[inline(always)]
    pub fn scatter_down(&mut self) {
        self.grid_port.set_incident(self.adaptor.child_a(0));
        self.anode_port.set_incident(self.adaptor.child_a(1));
        self.cathode_port.set_incident(self.adaptor.child_a(2));
        self.cgk.set_incident(self.adaptor.child_a(3));
        self.cag.set_incident(self.adaptor.child_a(4));
        self.cak.set_incident(self.adaptor.child_a(5));
    }
}

#[inline(always)]
fn grid_port() -> GridPort {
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
fn anode_port() -> AnodePort {
    // let r4 = Resistor::new(150e3);
    // let mut vs = VoltageSource::new(1.0);
    let mut vs = VoltageSource::new(150e3);
    vs.set_voltage(405.0);
    vs
    // SeriesAdaptor::new(vs, r4)
}

#[inline(always)]
fn build_admittance(state: &State) -> Matrix<LEN, NP> {
    let gg = state.g_grid;
    let gp = state.g_plate;
    let gm = state.g_m;

    let ys = [
        gg,              0.0,      -gg,
        gm,              gp,       -(gp + gm),
        -(gg + gm),      -gp,      gg + gm + gp,
    ];

    let a = [
         1.0,  0.0,  0.0,  // port 0: grid
         0.0,  1.0,  0.0,  // port 1: anode
         0.0,  0.0,  1.0,  // port 2: cathode
         1.0,  0.0, -1.0,  // port 3: CGK (+ at G, − at K)
        -1.0,  1.0,  0.0,  // port 4: CAG (+ at P, − at G)
         0.0,  1.0, -1.0,  // port 5: CAK (+ at P, − at K)
    ];

    let mut y = mat!();

    for i in 0..NP {
        for j in 0..NP {
            let mut v = 0.0;
            for r in 0..3 {
                for c in 0..3 {
                    v += a[i * 3 + r] * ys[r * 3 + c] * a[j * 3 + c];
                }
            }
            y[i * NP + j] = v;
        }
    }
    y
}

#[cfg(test)]
mod stage1 {
    use super::*;

    const N: usize = 20;

    #[test]
    fn stage1() {
        let mut stage1 = Stage1::new(48e3);
        let start = std::time::Instant::now();
        for _ in 0..N {
            let output = stage1.process(0.0);
            println!("output: {output}\n")
        }
        let end = start.elapsed();
        // println!("output at anode-port: {}", stage1.anode_port.voltage());
        println!("time: {:?}", end.div_f64(N as f64));
    }
}
