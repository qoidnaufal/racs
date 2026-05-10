use math::lu::LUMatrix;
use math::matrix::Matrix;
use math::vector::VecF;
use components::linear::*;

/// S => Number of State elements (Capacitors, Inductors)
/// N => Number of Nonlinear elements (Tube pins, Diodes)
/// I => Number of Inputs (Audio In)
/// O => Number of Outputs (Audio Out)
pub struct NodalDkState<
    const S: usize,
    const N: usize,
    const I: usize,
    const O: usize,
    const SS: usize,
    const SI: usize,
    const NS: usize,
    const NI: usize,
    const NN: usize,
    const OS: usize,
    const OI: usize,
    const ON: usize,
> {
    // ==================================
    // State-Space Transition Matrices
    // ==================================
    // These are pre-computed offline (S_inv * Incidence)
    pub mat_a: Matrix<SS, S>,    // State to State
    pub mat_b: Matrix<SI, S, I>, // Input to State
    pub mat_c: Matrix<NS, S, N>, // Nonlinear current to State

    // ==================================
    // Nonlinear Projection Matrices
    // ==================================
    // Used to find the voltage at nonlinear nodes
    pub mat_d: Matrix<NS, N, S>, // State to Nonlinear Voltage
    pub mat_e: Matrix<NI, N, I>, // Input to Nonlinear Voltage
    pub mat_f: Matrix<NN, N>,    // Nonlinear current to Nonlinear Voltage

    // ==================================
    // Output Projection Matrices
    // ==================================
    pub mat_g: Matrix<OS, O, S>, // State to Output
    pub mat_h: Matrix<OI, O, I>, // Input to Output
    pub mat_k: Matrix<ON, O, N>, // Nonlinear current to Output

    // ==================================
    // Dynamic State Vectors (The "Memory")
    // ==================================
    pub x: VecF<S>,    // State history (history of capacitor voltages/inductor currents)
    pub i_nl: VecF<N>, // Current nonlinear currents (from tube solver)
    pub v_nl: VecF<N>, // Current nonlinear voltages
    
    pub sample_rate: f64,
}

pub struct Linear<const NODES: usize, const LEN: usize> {
    pub matrix: LUMatrix<LEN, NODES>,
}

impl<const NODES: usize, const LEN: usize> Linear<NODES, LEN> {
    #[inline(always)]
    pub fn stamp_resistor(&mut self, n1: usize, n2: usize, r: &Resistor) {
        self.matrix[n1 * NODES + n1] += r.g;
        self.matrix[n1 * NODES + n2] -= r.g;
        self.matrix[n2 * NODES + n1] -= r.g;
        self.matrix[n2 * NODES + n2] += r.g;
    }

    #[inline(always)]
    pub fn stamp_resistor_grounded(&mut self, node: usize, r: &Resistor) {
        self.matrix[node * NODES + node] += r.g;
    }
}

pub struct NonLinear<const NODES: usize, const LEN: usize> {
    pub matrix: LUMatrix<LEN, NODES>
}
