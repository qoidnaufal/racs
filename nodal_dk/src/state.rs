// Slinear      = ((NrT * Gr * Nr) + (NxT * Gx * Nx), NuT) on top of (Nu with extended COLs by VS)
// Slinear      = Gr + Gc + Gl stamps -> (Linear ROWs + SWITCHES + VS, Linear COLs + SWITCHES + VS)
// Reactive     = Gc + Gl stamps      -> (RL ROWs, RL COLs + SWITCHES + VS)
// Snon_linear  = NL stamps           -> (NL ROWs, NL COLs + SWITCHES + VS): for 1 triode -> 2 row (G-K, P-K)
//
// Si   = inverse Slinear
// Z    = identity? of RL with extended COLs by VS -> C[1.0], L[-1.0]
// Gr   = diagonal stamps of Gr
// Gx   = diagonal stamps of Gc & Gl
// 
// Nr   = Incidence of R
// Nx   = Incidence of CL
// Nu   = Incidence of VS
// Nn   = Incidence of Non-Linears. For a Triode -> G-K[row_i], P-K[row_i+1]
// No   = Incidence of Output node
// 
// Nxp  = Nx with extended COLs by VS
// Nup  = Nu with extended COLs by VS
// Nup2 = Matrix of Nu_cols ROWS x VS COLs, stacked on top of Identity matrix with VS ROWs & VS COLs
// Nnp  = Nn with extended COLs by VS
// Nop  = No with extended COLs by VS
//
// ABC  = Z * Gx * Nxp * Si
//
// A: (Z * Gx * Nxp * Si * NxpT) * 2.0 - Z
// B: (Z * Gx * Nxp * Si * Nup2) * 2.0
// C: (Z * Gx * Nxp * Si * NnpT) * 2.0
// D: Nop * Si * NxpT
// E: Nop * Si * Nup2
// F: Nop * Si * NnpT
// G: Nnp * Si * NxpT
// H: Nnp * Si * Nup2
// K: Nnp * Si * NnpT

#[macro_export]
macro_rules! build_resistor {
    (($rows:ident, $cols:ident) => $(($resistor:expr, $($n1:ident)?, $($n2:ident)?)),* $(,)?) => {{
        $($(const _: () = debug_assert!($n1 < $cols);)?)*
        $($(const _: () = debug_assert!($n2 < $cols);)?)*

        let mut diagonals: Matrix<{ $rows * $rows }, $rows, $rows> = Matrix::ZERO;
        let mut incidence: Matrix<{ $rows * $cols }, $rows, $cols> = Matrix::ZERO;
        let mut _i = 0;
        $(
            diagonals.data[_i * $rows + _i] = $resistor.g;
            $(incidence.data[_i * $cols + $n1] = 1.0;)?
            $(incidence.data[_i * $cols + $n2] = -1.0;)?
            _i += 1;
        )*

        build_state!(incidence, diagonals, $rows, $cols, $rows)
    }};
    (($rows:ident, $cols:ident) => $(($resistor:expr, $($n1:literal)? , $($n2:literal)?)),* $(,)?) => {{
        $($(const _: () = debug_assert!($n1 < $cols);)?)*
        $($(const _: () = debug_assert!($n2 < $cols);)?)*

        let mut diagonals: Matrix<{ $rows * $rows }, $rows, $rows> = Matrix::ZERO;
        let mut incidence: Matrix<{ $rows * $cols }, $rows, $cols> = Matrix::ZERO;
        let mut _i = 0;
        $(
            diagonals.data[_i * $rows + _i] = $resistor.g;
            $(incidence.data[_i * $cols + $n1] = 1.0;)?
            $(incidence.data[_i * $cols + $n2] = -1.0;)?
            _i += 1;
        )*

        build_state!(incidence, diagonals, $rows, $cols, $rows)
    }};
}

#[macro_export]
macro_rules! build_pot1 {
    (($rows:ident, $cols:ident) => $(($pot1:expr, $n1:ident, $($n2:ident)?)),* $(,)?) => {{
        $(const _: () = debug_assert!($n1 < $cols);)*
        $($(const _: () = debug_assert!($n2 < $cols);)?)*

        let mut diagonals: Matrix<{ $rows * $rows }, $rows, $rows> = Matrix::ZERO;
        let mut incidence: Matrix<{ $rows * $cols }, $rows, $cols> = Matrix::ZERO;
        let mut _i = 0;
        $(
            diagonals.data[_i * $rows + _i] = $pot1.g;
            incidence.data[_i * $cols + $n1] = 1.0;
            $(incidence.data[_i * $cols + $n2] = -1.0;)?
            _i += 1;
        )*

        build_state!(incidence, diagonals, $rows, $cols, $rows)
    }};
    (($rows:ident, $cols:ident) => $(($pot1:expr, $n1:literal, $($n2:literal)?)),* $(,)?) => {{
        $(const _: () = debug_assert!($n1 < $cols);)*
        $($(const _: () = debug_assert!($n2 < $cols);)?)*

        let mut diagonals: Matrix<{ $rows * $rows }, $rows, $rows> = Matrix::ZERO;
        let mut incidence: Matrix<{ $rows * $cols }, $rows, $cols> = Matrix::ZERO;
        let mut _i = 0;
        $(
            diagonals.data[_i * $rows + _i] = $pot1.g;
            incidence.data[_i * $cols + $n1] = 1.0;
            $(incidence.data[_i * $cols + $n2] = -1.0;)?
            _i += 1;
        )*

        build_state!(incidence, diagonals, $rows, $cols, $rows)
    }};
}

#[macro_export]
macro_rules! build_pot2 {
    (($rows:ident, $cols:ident) => $(($pot2:expr, $n_top:ident, $n_mid:ident, $($n_bot:ident)?)),* $(,)?) => {{
        $(const _: () = debug_assert!($n_top < $cols);)*
        $(const _: () = debug_assert!($n_mid < $cols);)*
        $($(const _: () = debug_assert!($n_bot < $cols);)?)*

        let mut diagonals: Matrix<{ $rows * $rows }, $rows, $rows> = Matrix::ZERO;
        let mut incidence: Matrix<{ $rows * $cols }, $rows, $cols> = Matrix::ZERO;
        let mut _i = 0;
        $(
            diagonals.data[_i * $rows + _i] = $pot2.g_top;
            diagonals.data[(_i + 1) * $rows + (_i + 1)] = $pot2.g_bot;
            incidence.data[_i * $cols + $n_top] = 1.0;
            incidence.data[_i * $cols + $n_mid] = -1.0;
            incidence.data[(_i + 1) * $cols + $n_mid] = 1.0;
            $(incidence.data[(_i + 1) * $cols + $n_bot] = -1.0;)?
            _i += 2;
        )*

        build_state!(incidence, diagonals, $rows, $cols, $rows)
    }};
    (($rows:ident, $cols:ident) => $(($pot2:expr, $n_top:literal, $n_mid:literal , $($n_bot:literal)?)),* $(,)?) => {{
        const _ROWS_: usize = $rows * 2;
        $(const _: () = debug_assert!($n_top < $cols);)*
        $(const _: () = debug_assert!($n_mid < $cols);)*
        $($(const _: () = debug_assert!($n_bot < $cols);)?)*

        let mut diagonals: Matrix<{ _ROWS_ * _ROWS_ }, _ROWS_, _ROWS_> = Matrix::ZERO;
        let mut incidence: Matrix<{ _ROWS_ * $cols }, _ROWS_, $cols> = Matrix::ZERO;
        let mut _i = 0;
        $(
            diagonals.data[_i * _ROWS_ + _i] = $pot2.g_top;
            diagonals.data[(_i + 1) * _ROWS_ + (_i + 1)] = $pot2.g_bot;
            incidence.data[_i * $cols + $n_top] = 1.0;
            incidence.data[_i * $cols + $n_mid] = -1.0;
            $(
                incidence.data[(_i + 1) * $cols + $n_mid] = 1.0;
                incidence.data[(_i + 1) * $cols + $n_bot] = -1.0;
            )?
            _i += 2;
        )*

        build_state!(incidence, diagonals, _ROWS_, $cols, _ROWS_)
    }};
}

#[macro_export]
macro_rules! build_capacitor {
    (($rows:ident, $cols:ident), $sample_rate:expr => $(($capacitor:expr, $($n1:ident)?, $($n2:ident)?)),* $(,)?) => {{
        $($(const _: () = debug_assert!($n1 < $cols);)?)*
        $($(const _: () = debug_assert!($n2 < $cols);)?)*

        let mut diagonals: Matrix<{ $rows * $rows }, $rows, $rows> = Matrix::ZERO;
        let mut incidence: Matrix<{ $rows * $cols }, $rows, $cols> = Matrix::ZERO;
        let mut _i = 0;
        $(
            diagonals.data[_i * $rows + _i] = $capacitor.get_conductance($sample_rate);
            $(incidence.data[_i * $cols + $n1] = 1.0;)?
            $(incidence.data[_i * $cols + $n2] = -1.0;)?
            _i += 1;
        )*

        build_state!(incidence, diagonals, $rows, $cols, $rows)
    }};
    (($rows:ident, $cols:ident), $sample_rate:expr => $(($capacitor:expr, $($n1:literal)? , $($n2:literal)?)),* $(,)?) => {{
        $($(const _: () = debug_assert!($n1 < $cols);)?)*
        $($(const _: () = debug_assert!($n2 < $cols);)?)*

        let mut diagonals: Matrix<{ $rows * $rows }, $rows, $rows> = Matrix::ZERO;
        let mut incidence: Matrix<{ $rows * $cols }, $rows, $cols> = Matrix::ZERO;
        let mut _i = 0;
        $(
            diagonals.data[_i * $rows + _i] = $capacitor.get_conductance($sample_rate);
            $(incidence.data[_i * $cols + $n1] = 1.0;)?
            $(incidence.data[_i * $cols + $n2] = -1.0;)?
            _i += 1;
        )*

        build_state!(incidence, diagonals, $rows, $cols, $rows)
    }};
}

#[macro_export]
macro_rules! build_state {
    ($incidence:expr, $diagonals:expr, $rows:ident, $cols:ident) => {
        $incidence
            .const_transpose()
            .const_matmul::<{ $rows * $cols }, { $rows * $cols }, $cols>(&$diagonals)
            .const_matmul::<{ $rows * $cols }, { $rows * $cols }, $cols>(&$incidence)
    };
    ($incidence:expr, $diagonals:expr, $rows1:ident, $cols1:ident, $elem2:ident) => {{
        const _: () = debug_assert!($rows1 == $elem2);
        $incidence
            .const_transpose()
            .const_matmul::<{ $cols1 * $elem2 }, _, $elem2>(&$diagonals)
            .const_matmul::<{ $cols1 * $cols1 }, _, $cols1>(&$incidence)
    }};
}

#[cfg(test)]
mod state_test {
    use math::matrix::Matrix;
    use components::linear::*;

    const NUM_RES: usize = 5;
    const NUM_CAP: usize = 4;
    const NUM_POT1: usize = 2;
    const NUM_POT2: usize = 2;
    const NODES: usize = 8;
    const LEN: usize = NODES * NODES;

    const GR: Matrix<LEN, NODES> = build_resistor!((NUM_RES, NODES) =>
        (Resistor::new(68e3), 1, 2),
        (Resistor::new(1e6), 2,),
        (Resistor::new(2.7e3), 3,),
        (Resistor::new(100e3), 4, 5),
        (Resistor::new(1e6), 6,),
    );

    const GX: Matrix<LEN, NODES> = build_capacitor!((NUM_CAP, NODES), 48e3 =>
        (Capacitor::new(0.02e-6), 0, 1),
        (Capacitor::new(0.02e-3), 3,),
        (Capacitor::new(0.02e-6), 4, 6),
        (Capacitor::new(0.02e-9), 2, 4),
    );

    const GPOT1: Matrix<LEN, NODES> = build_pot1!((NUM_POT1, NODES) =>
        (Potentiometer1::new(100.0, 1.0), 0, 3),
        (Potentiometer1::new(100.0, 1.0), 7,),
    );

    const GPOT2: Matrix<LEN, NODES> = build_pot2!((NUM_POT2, NODES) =>
        (Potentiometer2::new(100.0, 1.0), 0, 2, 3),
        (Potentiometer2::new(100.0, 1.0), 5, 6,),
    );

    #[test]
    fn build_state() {
        println!("gr: {GR:?}");
        println!("gx: {GX:?}");
        println!("g_pot: {GPOT1:?}");
        println!("g_pot: {GPOT2:?}");

        // const ROWS1: usize = 3; const COLS1: usize = 10;
        // const ELEM2: usize = 3;
        // let inc = math::incidence!((ROWS1, COLS1) => (,2), (0,1), (2, 7));
        // let diag = Matrix::<9, ELEM2>::IDENTITY;
        // let a = build_state!(inc, diag, ROWS1, COLS1, ELEM2);

        // println!("a: {a:?}");
    }
}
