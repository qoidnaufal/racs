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
    (
        $count:ident, $nodes:ident, $elem:ident,
        $(($resistor:expr, $($n1:ident)?, $($n2:ident)?)),* $(,)?
    ) => {{
        $($(const _: () = debug_assert!($n1 < $nodes);)?)*
        $($(const _: () = debug_assert!($n2 < $nodes);)?)*

        let mut diagonals: Matrix<{ $count * $count }, $count, $count> = Matrix::ZERO;
        let mut incidence: Matrix<{ $count * $elem }, $count, $elem> = Matrix::ZERO;
        let mut _i = 0;
        $(
            diagonals.data[_i * $count + _i] = $resistor.g;
            $(incidence.data[_i * $elem + $n1] = 1.0;)?
            $(incidence.data[_i * $elem + $n2] = -1.0;)?
            _i += 1;
        )*

        build_state!(incidence, diagonals, $count, $elem)
    }};
    (
        $count:ident, $nodes:ident, $elem:ident,
        $(($resistor:expr, $($n1:literal)?, $($n2:literal)?)),* $(,)?
    ) => {{
        $($(const _: () = debug_assert!($n1 < $nodes);)?)*
        $($(const _: () = debug_assert!($n2 < $nodes);)?)*

        let mut diagonals: Matrix<{ $count * $count }, $count, $count> = Matrix::ZERO;
        let mut incidence: Matrix<{ $count * $elem }, $count, $elem> = Matrix::ZERO;
        let mut _i = 0;
        $(
            diagonals.data[_i * $count + _i] = $resistor.g;
            $(incidence.data[_i * $elem + $n1] = 1.0;)?
            $(incidence.data[_i * $elem + $n2] = -1.0;)?
            _i += 1;
        )*

        build_state!(incidence, diagonals, $count, $elem)
    }};
}

#[macro_export]
macro_rules! build_pot1 {
    (
        $count:ident, $nodes:ident, $elem:ident,
        $(($pot:expr, $($n1:ident)?, $($n2:ident)?)),* $(,)?
    ) => {{
        $($(const _: () = debug_assert!($n1 < $nodes);)?)*
        $($(const _: () = debug_assert!($n2 < $nodes);)?)*

        let mut diagonals: Matrix<{ $count * $count }, $count, $count> = Matrix::ZERO;
        let mut incidence: Matrix<{ $count * $elem }, $count, $elem> = Matrix::ZERO;
        let mut _i = 0;
        $(
            diagonals.data[_i * $count + _i] = $pot.g;
            $(incidence.data[_i * $elem + $n1] = 1.0;)?
            $(incidence.data[_i * $elem + $n2] = -1.0;)?
            _i += 1;
        )*

        build_state!(incidence, diagonals, $count, $elem)
    }};
    (
        $count:ident, $nodes:ident, $elem:ident,
        $(($pot:expr, $($n1:literal)?, $($n2:literal)?)),* $(,)?
    ) => {{
        $($(const _: () = debug_assert!($n1 < $nodes);)?)*
        $($(const _: () = debug_assert!($n2 < $nodes);)?)*

        let mut diagonals: Matrix<{ $count * $count }, $count, $count> = Matrix::ZERO;
        let mut incidence: Matrix<{ $count * $elem }, $count, $elem> = Matrix::ZERO;
        let mut _i = 0;
        $(
            diagonals.data[_i * $count + _i] = $pot.g;
            $(incidence.data[_i * $elem + $n1] = 1.0;)?
            $(incidence.data[_i * $elem + $n2] = -1.0;)?
            _i += 1;
        )*

        build_state!(incidence, diagonals, $count, $elem)
    }};
}

#[macro_export]
macro_rules! build_pot2 {
    (
        $count:ident, $nodes:ident, $elem:ident,
        $(($pot2:expr, $n_top:ident, $n_mid:ident, $($n_bot:ident)?)),* $(,)?
    ) => {{
        const _ROWS_: usize = $count * 2;
        $(const _: () = debug_assert!($n_top < $nodes);)*
        $(const _: () = debug_assert!($n_mid < $nodes);)*
        $($(const _: () = debug_assert!($n_bot < $nodes);)?)*

        let mut diagonals: Matrix<{ _ROWS_ * _ROWS_ }, _ROWS_, _ROWS_> = Matrix::ZERO;
        let mut incidence: Matrix<{ _ROWS_ * $elem }, _ROWS_, $elem> = Matrix::ZERO;
        let mut _i = 0;
        $(
            diagonals.data[_i * _ROWS_ + _i] = $pot2.g_top;
            diagonals.data[(_i + 1) * _ROWS_ + (_i + 1)] = $pot2.g_bot;
            incidence.data[_i * $elem + $n_top] = 1.0;
            incidence.data[_i * $elem + $n_mid] = -1.0;
            $(
                incidence.data[(_i + 1) * $elem + $n_mid] = 1.0;
                incidence.data[(_i + 1) * $elem + $n_bot] = -1.0;
            )?
            _i += 2;
        )*

        build_state!(incidence, diagonals, _ROWS_, $elem)
    }};
    (
        $count:ident, $nodes:ident, $elem:ident,
        $(($pot2:expr, $n_top:literal, $n_mid:literal, $($n_bot:literal)?)),* $(,)?
    ) => {{
        const _ROWS_: usize = $count * 2;
        $(const _: () = debug_assert!($n_top < $nodes);)*
        $(const _: () = debug_assert!($n_mid < $nodes);)*
        $($(const _: () = debug_assert!($n_bot < $nodes);)?)*

        let mut diagonals: Matrix<{ _ROWS_ * _ROWS_ }, _ROWS_, _ROWS_> = Matrix::ZERO;
        let mut incidence: Matrix<{ _ROWS_ * $elem }, _ROWS_, $elem> = Matrix::ZERO;
        let mut _i = 0;
        $(
            diagonals.data[_i * _ROWS_ + _i] = $pot2.g_top;
            diagonals.data[(_i + 1) * _ROWS_ + (_i + 1)] = $pot2.g_bot;
            incidence.data[_i * $elem + $n_top] = 1.0;
            incidence.data[_i * $elem + $n_mid] = -1.0;
            $(
                incidence.data[(_i + 1) * $elem + $n_mid] = 1.0;
                incidence.data[(_i + 1) * $elem + $n_bot] = -1.0;
            )?
            _i += 2;
        )*

        build_state!(incidence, diagonals, _ROWS_, $elem)
    }};
}

#[macro_export]
macro_rules! build_reactive {
    (
        $count:ident, $nodes:ident, $elem:ident, $sample_rate:expr,
        $(($reactive:expr, $($n1:ident)?, $($n2:ident)?)),* $(,)?
    ) => {{
        $($(const _: () = debug_assert!($n1 < $nodes);)?)*
        $($(const _: () = debug_assert!($n2 < $nodes);)?)*

        let mut diagonals: Matrix<{ $count * $count }, $count, $count> = Matrix::ZERO;
        let mut incidence: Matrix<{ $count * $elem }, $count, $elem> = Matrix::ZERO;
        let mut _i = 0;
        $(
            diagonals.data[_i * $count + _i] = $reactive.get_conductance($sample_rate);
            $(incidence.data[_i * $elem + $n1] = 1.0;)?
            $(incidence.data[_i * $elem + $n2] = -1.0;)?
            _i += 1;
        )*

        build_state!(incidence, diagonals, $count, $elem)
    }};
    (
        $count:ident, $nodes:ident, $elem:ident, $sample_rate:expr,
        $(($reactive:expr, $($n1:literal)?, $($n2:literal)?)),* $(,)?
    ) => {{
        $($(const _: () = debug_assert!($n1 < $nodes);)?)*
        $($(const _: () = debug_assert!($n2 < $nodes);)?)*

        let mut diagonals: Matrix<{ $count * $count }, $count, $count> = Matrix::ZERO;
        let mut incidence: Matrix<{ $count * $elem }, $count, $elem> = Matrix::ZERO;
        let mut _i = 0;
        $(
            diagonals.data[_i * $count + _i] = $reactive.get_conductance($sample_rate);
            $(incidence.data[_i * $elem + $n1] = 1.0;)?
            $(incidence.data[_i * $elem + $n2] = -1.0;)?
            _i += 1;
        )*

        build_state!(incidence, diagonals, $count, $elem)
    }};
}

#[macro_export]
macro_rules! build_state {
    ($incidence:expr, $diagonals:expr, $rows:ident, $cols:ident) => {
        build_state!($incidence, $diagonals, $rows, $cols, $rows)
        // $incidence
        //     .const_transpose()
        //     .const_matmul::<{ $cols * $rows }, _, $rows>(&$diagonals)
        //     .const_matmul::<{ $cols * $cols }, _, $cols>(&$incidence)
    };
    ($incidence:expr, $diagonals:expr, $rows1:ident, $cols1:ident, $elem2:ident) => {{
        const _: () = debug_assert!($rows1 == $elem2);
        $incidence
            .const_transpose()
            .const_matmul::<{ $cols1 * $elem2 }, _, $elem2>(&$diagonals)
            .const_matmul::<{ $cols1 * $cols1 }, _, $cols1>(&$incidence)
    }};
}

#[macro_export]
macro_rules! build_s_matrix {
    ($elem:ident => $($mat:ident),* $(,)?) => {{
        let mut m: Matrix<{ $elem * $elem }, $elem> = Matrix::ZERO;
        $(m.const_add_mut(&$mat);)*
        m
    }};
}

#[cfg(test)]
mod state_test {
    // use math::matrix::Matrix;
    // use components::linear::*;

    // const NUM_RES: usize = 3;
    // const NUM_CAP: usize = 2;
    // const NUM_POT1: usize = 1;
    // const NUM_POT2: usize = 2;
    // const NUM_RL: usize = 2;

    // const VS: usize = 4;
    // const NODES: usize = 8;
    // const ELEM: usize = NODES + VS;
    // const LEN: usize = ELEM * ELEM;

    // const GR: Matrix<LEN, ELEM> = build_resistor!(
    //     NUM_RES, NODES, ELEM,
    //     (Resistor::new(68e3), 0, 1),
    //     (Resistor::new(1e6), 7,),
    //     (Resistor::new(2.7e3), 2, 6),
    // );

    // const GC: Matrix<LEN, ELEM> = build_reactive!(
    //     NUM_CAP, NODES, ELEM, 48e3,
    //     (Capacitor::new(120e-12), 3, 7),
    //     (Capacitor::new(0.047e-6), 6,),
    // );

    // const GRL: Matrix<LEN, ELEM> = build_reactive!(
    //     NUM_RL, NODES, ELEM, 48e3,
    //     (RInductor::new(1e3, 0.047e-6), 1, 5),
    //     (RInductor::new(1.5e3, 2.2e-6), 3, 4),
    // );

    // const GPOT1: Matrix<LEN, ELEM> = build_pot1!(
    //     NUM_POT1, NODES, ELEM,
    //     (Potentiometer1::new(100.0, 1.0), 0, 3),
    // );

    // const GPOT2: Matrix<LEN, ELEM> = build_pot2!(
    //     NUM_POT2, NODES, ELEM,
    //     (Potentiometer2::new(100.0, 1.0), 0, 2, 3),
    //     (Potentiometer2::new(100.0, 1.0), 5, 6,),
    // );

    // const S: Matrix<LEN, ELEM> = build_s_matrix!(ELEM => GR, GC, GRL);

    #[test]
    fn build_state() {
        assert!(true)
        // println!("gr: {GR:?}");
        // println!("gc: {GC:?}");
        // println!("grl: {GRL:?}");
        // println!("g_pot: {GPOT1:?}");
        // println!("g_pot: {GPOT2:?}");
        // println!("s_linear: {S:?}");

        // const ROWS1: usize = 3; const COLS1: usize = 10;
        // const ELEM2: usize = 3;
        // let inc = math::incidence!((ROWS1, COLS1) => (,2), (0,1), (2, 7));
        // let diag = Matrix::<9, ELEM2>::IDENTITY;
        // let a = build_state!(inc, diag, ROWS1, COLS1, ELEM2);

        // println!("a: {a:?}");
    }
}
