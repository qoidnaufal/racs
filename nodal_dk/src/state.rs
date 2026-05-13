//! # Nodal-DK method
//! Modelled using `macro_rules` because the amount of different Matrix dimensions will be a bitch to be baked in as const generics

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
macro_rules! struct_builder {
    ($name:ident, $($field:ident: $ty:ty),* $(,)?) => {
        pub struct $name {
            $(pub $field: $ty),*,
        }

        impl core::fmt::Debug for $name {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.debug_struct(stringify!($name))
                    $(.field(stringify!($field), &self.$field))*
                    .finish()
            }
        }
    };
}

#[macro_export]
macro_rules! diagonal {
    ($count:ident, $($val:expr),* $(,)?) => {{
        let mut m: Matrix<{ $count * $count }, $count, $count> = Matrix::ZERO;
        let mut _i = 0;
        $(
            m.data[_i * $count + _i] = $val;
            _i += 1;
        )*
        m
    }};
}

#[macro_export]
macro_rules! incident {
    ($count:expr, $nodes:expr, $($($n1:expr)?, $($n2:expr)?),* $(,)?) => {{
        $($(const _: () = debug_assert!($n1 < $nodes);)?)*
        $($(const _: () = debug_assert!($n2 < $nodes);)?)*

        let mut m: Matrix<{ $count * $nodes }, $count, $nodes> = Matrix::ZERO;
        let mut _i = 0;
        $(
            $(m.data[_i * $nodes + $n1] = 1.0;)?
            $(m.data[_i * $nodes + $n2] = -1.0;)?
            _i += 1;
        )*
        m
    }};
}

#[macro_export]
macro_rules! build_input {
    (
        $count:ident, $elem:ident, $name:ident,
        $(($($n1:expr)?, $($n2:expr)?)),* $(,)?
    ) => {
        pub struct $name;

        impl $name {
            pub const INCIDENT: Matrix<{ $count * $elem }, $count, $elem> =
                incident!($count, $elem, $($($n1)?, $($n2)?),*);

            pub const PAD_I: Matrix<{ $count * $elem }, $count, $elem> = {{
                let mut m = Matrix::<{ $count * $elem }, $count, $elem>::ZERO;
                let identity = Matrix::<{ $count * $count }, $count>::IDENTITY;
                m.const_add_mut(&identity, 0, $elem - $count);
                m
            }};
        }
    };
}

#[macro_export]
macro_rules! build_output {
    ($count:expr, $nodes:ident, $name:ident, $(($($n1:expr)?, $($n2:expr)?)),* $(,)?) => {
        pub struct $name;

        impl $name {
            pub const INCIDENT: Matrix<{ $count * $nodes }, $count, $nodes> =
                incident!($count, $nodes, $($($n1)?, $($n2)?),*);
        }
    };
}

#[macro_export]
macro_rules! build_switch { // Ali Bekir Yildiz's model
    (
        $count:ident, $nodes:ident, $name:ident {
            $(($closed:expr => $($n1:expr)?, $($n2:expr)?)),* $(,)?
        }
    ) => {
        pub struct $name;
        impl $name {
            pub const INCIDENT: Matrix<{ $count * ($nodes + $count) }, { $nodes + $count }, $count> =
                incident!($count, { $nodes + $count }, $($($n1)?, $($n2)?),*).const_transpose();
            pub const DATA: Matrix<{ $count * ($nodes + $count) }, $count, { $nodes + $count }> = {
                let mut stamps: Matrix<{ $count * ($nodes + $count) }, $count, { $nodes + $count }> = Matrix::ZERO;
                let mut _i = 0;
                $(
                    $(stamps.data[_i * ($nodes + $count) + $n1] = $closed as u8 as f64;)?
                    $(stamps.data[_i * ($nodes + $count) + $n2] = -($closed as u8 as f64);)?
                    stamps.data[_i * ($nodes + $count) + $nodes + _i] = 1.0 - ($closed as u8 as f64);
                    _i += 1;
                )*
                stamps
            };
        }
    };
}

#[macro_export]
macro_rules! build_resistor {
    (
        $count:ident, $nodes:ident, $name:ident: $ty:ident {
            $(($val:literal => $($n1:expr)?, $($n2:expr)?)),* $(,)?
        }
    ) => {
        pub struct $name;

        impl $name {
            pub const DIAGONAL: Matrix<{ $count * $count }, $count> =
                diagonal!($count, $($ty::new($val).g),*);
            pub const INCIDENT: Matrix<{ $count * $nodes }, $count, $nodes> =
                incident!($count, $nodes, $($($n1)?, $($n2)?),*);
            pub const STATE: Matrix<{ $nodes * $nodes }, $nodes> =
                build_component_state!(Self, $count, $nodes);
        }
    };
}

#[macro_export]
macro_rules! build_reactive {
    (
        $sign:literal, $count:ident, $nodes:ident, $sample_rate:expr, $name:ident: $ty:ident {
            $(($field:ident: $val:literal => $($n1:expr)?, $($n2:expr)?)),* $(,)?
        }
    ) => { // sign for capacitor = 1.0, sign for inductor = -1.0
        struct_builder!($name, $($field: $ty),*);
        build_reactive!(
            $sign, $count, $nodes, $sample_rate, $name,
            $(($field: $ty::new($val) => $($n1)?, $($n2)?)),*
        );
    };
    (
        $count:ident, $nodes:ident, $sample_rate:expr, $name:ident: $ty:ident {
            $(($field:ident: $val1:literal, $val2:literal => $($n1:expr)?, $($n2:expr)?)),* $(,)?
        }
    ) => { // folded resistor + inductor
        struct_builder!($name, $($field: $ty),*);
        build_reactive!(
            -1.0, $count, $nodes, $sample_rate, $name,
            $(($field: $ty::new($val1, $val2) => $($n1)?, $($n2)?)),*
        );
    };
    (
        $sign:literal, $count:ident, $nodes:ident, $sample_rate:expr, $name:ident,
        $(($field:ident: $reactive:expr => $($n1:expr)?, $($n2:expr)?)),* $(,)?
    ) => {
        impl $name {
            pub const INIT: Self = Self {
                $($field: $reactive),*,
            };
            pub const INCIDENT: Matrix<{ $count * $nodes }, $count, $nodes> =
                incident!($count, $nodes, $($($n1)?, $($n2)?),*);
            pub const DIAGONAL: Matrix<{ $count * $count }, $count> =
                diagonal!($count, $($reactive.get_conductance($sample_rate)),*);
            pub const Z: Matrix<{ $count * $count }, $count> = {{
                let mut z = Matrix::ZERO;
                let mut i = 0;
                while i < $count {
                    z.data[i * $count + i] = $sign;
                    i += 1;
                }
                z
            }};
            pub const STATE: Matrix<{ $nodes * $nodes }, $nodes> =
                build_component_state!(Self, $count, $nodes);

            pub fn stamp_history(&self, v: &mut Matrix<$nodes, $nodes, 1>) {
                let mut _i = 0;
                $(
                    $(v[$n1] += self.$field.z_state * $sign;)?
                    $(v[$n2] -= self.$field.z_state * $sign;)?
                    _i += 1;
                )*
            }

            pub fn update_history(&mut self, v: &Matrix<$nodes, $nodes, 1>, sample_rate: f64) {
                let branch_v = Self::INCIDENT.matmul::<$nodes, $nodes, 1>(v);
                let mut _i = 0;
                $(
                    self.$field.update_z_state(sample_rate, branch_v.data[_i]);
                    _i += 1;
                )*
            }
        }
    };
}

#[macro_export]
macro_rules! build_pot1 { // variable resistor
    (
        $count:ident, $nodes:ident, $name:ident: $ty:ident {
            $(($field:ident: $val1:literal, $val2:literal => $n1:expr, $($n2:expr)?)),* $(,)?
        }
    ) => {
        struct_builder!($name, $($field: $ty),*);

        impl $name {
            pub const INIT: Self = Self {
                $($field: $ty::new($val1, $val2)),*,
            };
            pub const INCIDENT: Matrix<{ $count * $nodes }, $count, $nodes> =
                incident!($count, $nodes, $($n1, $($n2)?),*);
            pub const T_INCIDENT: Matrix<{ $count * $nodes }, $nodes, $count> =
                Self::INCIDENT.const_transpose();

            pub const fn diagonal(&self) -> Matrix<{ $count * $count }, $count, $count> {
                diagonal!($count, $(self.$field.g),*)
            }

            pub const fn state(&self) -> Matrix<{ $nodes * $nodes }, $nodes> {
                Self::T_INCIDENT
                    .const_matmul::<{ $count * $nodes }, _, $count>(&self.diagonal())
                    .const_matmul::<{ $nodes * $nodes }, _, $nodes>(&Self::INCIDENT)
            }
        }
    };
}

#[macro_export]
macro_rules! build_pot2 {
    (
        $count:ident, $nodes:ident, $name:ident: $ty:ident {
            $(($field:ident: $val1:literal, $val2:literal => $n_top:expr, $n_mid:expr, $($n_bot:expr)?)),* $(,)?
        }
    ) => {
        struct_builder!($name, $($field: $ty),*);

        impl $name {
            pub const INIT: Self = Self {
                $($field: $ty::new($val1, $val2)),*,
            };
            pub const INCIDENT: Matrix<{ $count * 2 * $nodes }, { $count * 2 }, $nodes> = {{
                $(const _: () = debug_assert!($n_top < $nodes);)*
                $(const _: () = debug_assert!($n_mid < $nodes);)*
                $($(const _: () = debug_assert!($n_bot < $nodes);)?)*

                let mut m: Matrix<{ $count * 2 * $nodes }, { $count * 2 }, $nodes> = Matrix::ZERO;
                let mut _i = 0;
                $(
                    m.data[_i * $nodes + $n_top] = 1.0;
                    m.data[_i * $nodes + $n_mid] = -1.0;
                    $(
                        m.data[(_i + 1) * $nodes + $n_mid] = 1.0;
                        m.data[(_i + 1) * $nodes + $n_bot] = -1.0;
                    )?
                    _i += 2;
                )*
                m
            }};
            pub const T_INCIDENT: Matrix<{ $count * 2 * $nodes }, $nodes, { $count * 2 }> =
                Self::INCIDENT.const_transpose();

            pub const fn diagonal(&self) -> Matrix<{ $count * $count * 4 }, { $count * 2 }> {
                let mut m = Matrix::ZERO;
                let mut _i = 0;
                $(
                    m.data[_i * $count * 2 + _i] = self.$field.g_top;
                    m.data[(_i + 1) * $count * 2 + (_i + 1)] = self.$field.g_bot;
                    _i += 2;
                )*
                m
            }

            pub const fn state(&self) -> Matrix<{ $nodes * $nodes }, $nodes> {
                Self::T_INCIDENT
                    .const_matmul::<{ $count * 2 * $nodes }, _, { $count * 2 }>(&self.diagonal())
                    .const_matmul::<{ $nodes * $nodes }, _, $nodes>(&Self::INCIDENT)
            }
        }
    };
}

#[macro_export]
macro_rules! build_triode {
    (
        $count:ident, $nodes:ident, $name:ident
        $(($n_plate:expr, $n_grid:expr, $($n_cathode:expr)?)),* $(,)?
    ) => {
        pub struct $name;
        impl $name {
            pub const INCIDENT: Matrix<{ $count * 2 * $nodes }, { $count * 2 }, $nodes> = {{
                $(const _: () = debug_assert!($n_plate < $nodes);)*
                $(const _: () = debug_assert!($n_grid < $nodes);)*
                $($(const _: () = debug_assert!($n_cathode < $nodes);)?)*
                let mut m = Matrix::ZERO;
                let mut _i = 0;
                $(
                    m.data[_i * $nodes + $n_plate] = 1.0;
                    m.data[(_i + 1) * $nodes + $n_grid] = 1.0;
                    $(
                        m.data[_i * $nodes + $n_cathode] = -1.0;
                        m.data[(_i + 1) * $nodes + $n_cathode] = -1.0;
                    )?
                    _i += 2;
                )*
                m
            }};
            pub const T_INCIDENT: Matrix<{ $count * 2 * $nodes }, $nodes, { $count * 2 }> =
                Self::INCIDENT.const_transpose();
        }
    };
}

#[macro_export]
macro_rules! build_component_state {
    ($state:ident, $rows:ident, $cols:ident) => {
        build_component_state!($state::INCIDENT, $state::DIAGONAL, $rows, $cols)
    };
    ($incidence:expr, $diagonals:expr, $rows:expr, $cols:expr) => {{
        $incidence
            .const_transpose()
            .const_matmul::<{ $cols * $rows }, _, $rows>(&$diagonals)
            .const_matmul::<{ $cols * $cols }, _, $cols>(&$incidence)
    }};
}

#[macro_export]
macro_rules! build_s_factorized_matrix {
    (
        ($input:expr, $nodes:ident, $switch_count:expr),
        $(($switch_incident:expr, $switch_data:expr))?,
        $($mat:expr),* $(,)?
    ) => {{
        let mut m = Matrix::ZERO;
        let mut offset = $nodes + $switch_count;
        m.const_add_mut(&$input.const_transpose(), 0, offset);
        m.const_add_mut(&$input, offset, 0);
        $(
            m.const_add_mut(&$switch_incident, 0, $nodes);
            m.const_add_mut(&$switch_data, $nodes, 0);
        )?
        $(m.const_add_mut(&$mat, 0, 0);)*
        m.const_factorize().unwrap()
    }};
}

#[macro_export]
macro_rules! solve_incident {
    ($name:ident, $count:ident, $elem:ident, $lu_s:ident, $incident:expr) => {
        pub struct $name;
        impl $name {
            // pub const K: Matrix<{ $count * $elem }, $count, $elem> = {{
            pub const K: Matrix<{ $count * $elem }, $elem, $count> = {{
                let padded_incident: Matrix<{ $count * $elem }, $count, $elem> =
                    $incident.expand();
                // $lu_s.const_solve_mat_by_column(&padded_incident)
                $lu_s.const_solve_mat_generic(&padded_incident.const_transpose())
            }};
        }
    };
}

#[macro_export]
macro_rules! build_z_gx_nxp { // Z * Gx * Nxp
    ($name:ident, $count:ident, $elem:ident, $x:ident) => {
        pub struct $name;
        impl $name {
            pub const MAT: Matrix<{ $count * $elem }, $count, $elem> = {{
                let nxp: Matrix<{ $count * $elem }, $count, $elem> = $x::INCIDENT.expand();
                $x::Z.const_matmul::<{ $count * $count }, _, $count>(&$x::DIAGONAL)
                    .const_matmul(&nxp)
            }};
        }
    };
}

#[macro_export]
macro_rules! build_state_space {
    (
        $name:ident, $z_gx_nxp:ident, $z:expr,
        $num_cap:ident, $si_nxp:ident,
        $num_input:ident, $si_nup:ident,
    ) => {
        #[derive(Debug)]
        pub struct $name {
            pub a: Matrix<{ $num_cap * $num_cap }, $num_cap>,
            pub b: Matrix<{ $num_cap * $num_input }, $num_cap, $num_input>,
        }

        impl $name {
            pub const INIT: Self = {{
                let a = $z_gx_nxp::MAT
                    .const_matmul(&$si_nxp::K)
                    .const_scalar_mul(2.0)
                    .const_sub_by_mat(&$z);

                let b = $z_gx_nxp::MAT
                    .const_matmul(&$si_nup::K)
                    .const_scalar_mul(2.0);

                Self {
                    a, b
                }
            }};
        }
    };
}

#[cfg(test)]
mod state_test {
    #![allow(unused)]
    use math::matrix::Matrix;
    use math::lu::LUMatrix;
    use components::linear::*;

    const NUM_RES: usize = 2;
    const NUM_CAP: usize = 4;
    const NUM_POT1: usize = 2;
    const NUM_POT2: usize = 2;

    const SWITCHES: usize = 1;
    const VS: usize = 1;

    const NODES: usize = 8;
    const ELEM: usize = NODES + SWITCHES + VS;
    const LEN: usize = ELEM * ELEM;

    build_resistor!(
        NUM_RES, NODES,
        ResistorState: Resistor {
            (10e6 => 1, 2),
            (100e3 => 0, 5),
        }
    );

    build_reactive!(
        1.0, NUM_CAP, NODES, 48e3,
        CapacitorState: Capacitor {
            (c1: 750e-12 => 0, 1),
            (c2: 250e-12 => 0, 2),
            (c3: 0.1e-6 => 4, 5),
            (c4: 0.047e-6 => 5, 6),
        }
    );

    build_pot1!(
        NUM_POT1, NODES,
        Pot1State: Potentiometer1 {
            (bass: 250e3, 0.25 => 4, 6),
            (mid: 10e3, 0.33 => 6,),
        }
    );

    build_pot2!(
        NUM_POT2, NODES,
        Pot2State: Potentiometer2 {
            (treble: 250e3, 0.8 => 2, 3, 4),
            (gain: 1e6, 0.5 => 3, 7,),
        }
    );

    build_input!(
        VS, ELEM, InputState,
        (0, )
    );

    build_output!(
        1, NODES, CircuitOutput, (4, )
    );

    build_switch!(
        SWITCHES, NODES, SwitchState {
            (true => 1, 2),
        }
    );

    const S: LUMatrix<LEN, ELEM> = build_s_factorized_matrix!(
        (InputState::INCIDENT, NODES, SWITCHES),
        (SwitchState::INCIDENT, SwitchState::DATA),
        ResistorState::STATE,
        CapacitorState::STATE,
        Pot1State::INIT.state(),
        Pot2State::INIT.state(),
    );

    build_z_gx_nxp!(ZGxNxP, NUM_CAP, ELEM, CapacitorState);

    solve_incident!(NxP, NUM_CAP, ELEM, S, CapacitorState::INCIDENT);
    solve_incident!(NuP2, VS, ELEM, S, InputState::PAD_I);

    build_state_space!(
        StateSpace, ZGxNxP, CapacitorState::Z,
        NUM_CAP, NxP,
        VS, NuP2,
    );

    #[test]
    fn state_test() {
        println!("{:?}", StateSpace::INIT);
        println!("NxP: {:?}", NxP::K);
        println!("NuP: {:?}", NuP2::K);
    }
}
