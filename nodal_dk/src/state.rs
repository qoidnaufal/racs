//! # Nodal-DK method
//! Modelled using `macro_rules` because the amount of different Matrix dimensions,
//! will be a bitch to be baked in as const generics
//!
//! # Fundamental
//! mna      -> G · φ = c
//! nodal-dk -> S·[φ, i] = M₁·x + M₂·u + M₃·i
//! 
//! ẋ = `state variable`
//! x = `linear state`
//! u = `input`
//! i = `non-linear state`
//! 
//! ẋ = A·x + B·u + C·i
//! y = D·x + E·u + F·i
//! v = G·x + H·u + K·i
//! i = f(v)
//!
//! # Constant StateSpace
//! S₀ = │ Nr·Gr·Nrᵀ + Nx·Gx·Nxᵀ + Nvar·Gvar·Nvarᵀ ...   Nuᵀ │         => N: incident, G: diagonals
//!      │                   Nu                           0  │
//!
//! A₀ = (2ZGx · Nx_p · Sⁱ · Nx_pᵀ) - Z   => determines the influence of `prev state` to `current state`
//! B₀ = (2ZGx · Nx_p · Sⁱ · Nu_Iᵀ)       => determines the influence of `input` to `state`
//! C₀ = (2ZGx · Nx_p · Sⁱ · Nn_pᵀ)       => determines the influence of the `non-linears`
//! D₀ = No_p · Sⁱ · Nx_pᵀ                => determines the influence of the `state to output`
//! E₀ = No_p · Sⁱ · Nu_Iᵀ                => determines how much the `input` goes `to` the `output`
//! F₀ = No_p · Sⁱ · Nn_pᵀ                => determines the influence of `non-linears` to `output`
//! G₀ = Nn_p · Sⁱ · Nx_pᵀ                => determines the influence of `state` to non-linears voltage
//! H₀ = Nn_p · Sⁱ · Nu_Iᵀ                => determines the influence of `input` to non-linears voltage
//! K₀ = Nn_p · Sⁱ · Nn_pᵀ                => interaction between non-lienars
//! 
//! Ux = Nx_p · Sⁱ · Nvar_pᵀ
//! Uo = No_p · Sⁱ · Nvar_pᵀ
//! Un = Nn_p · Sⁱ · Nvar_pᵀ
//! Uu = Nu_I · Sⁱ · Nvar_pᵀ
//! 
//! # Update
//! Variables: `Potentiometer`, `Switch`
//! 
//! S  = S₀ + Nvar_pᵀ · Rvarⁱ · Nvar_p
//! Sⁱ = S₀ⁱ - S₀ⁱ · Nvar_pᵀ · (Rvarⁱ + Q)ⁱ · Nvar_p · S₀ⁱ
//! Q  = Nvar_p · S₀ⁱ · Nvar_pᵀ
//!
//! A₁ = A₀ - (2ZGx · Ux · (Rvar + Q)ⁱ · Uxᵀ)
//! B₁ = B₀ - (2ZGx · Ux · (Rvar + Q)ⁱ · Uuᵀ)
//! C₁ = C₀ - (2ZGx · Ux · (Rvar + Q)ⁱ · Unᵀ)
//! D₁ = D₀ - Uo · (Rvar + Q)ⁱ · Uxᵀ
//! E₁ = E₀ - Uo · (Rvar + Q)ⁱ · Uuᵀ
//! F₁ = F₀ - Uo · (Rvar + Q)ⁱ · Unᵀ
//! G₁ = G₀ - Un · (Rvar + Q)ⁱ · Uxᵀ
//! H₁ = H₀ - Un · (Rvar + Q)ⁱ · Uuᵀ
//! K₁ = K₀ - Un · (Rvar + Q)ⁱ · Unᵀ

// some reuses:
// - 2ZGx
// - 2ZGxNx_p
// - Sⁱ · Nx_pᵀ
// - Sⁱ · Nu_I
// - Sⁱ · Nn_pᵀ
// - Sⁱ · Nvar_pᵀ
// - (Rvar + Q)ⁱ · Uxᵀ
// - (Rvar + Q)ⁱ · Uuᵀ
// - (Rvar + Q)ⁱ · Unᵀ
//
// discretization
// c = 2C/T; update = 2(2C/T) - prev          => g₀ = 2C;   g₀/T
// l = T/2L; update = -2(T/2L) + prev         => g₀ = 1/2L; g₀T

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
    (x => $name:ident, $($field:ident: $ty:ty),* $(,)?) => {
        pub struct $name {
            pub sample_rate: f64,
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
    (2 => $count:ident, $($val1:expr, $val2:expr),* $(,)?) => {{
        let mut m = Matrix::ZERO;
        let mut _i = 0;
        $(
            m.data[_i * $count * 2 + _i] = $val1;
            m.data[(_i + 1) * $count * 2 + (_i + 1)] = $val2;
            _i += 2;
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
    (2 => $count:expr, $nodes:expr, $($n_top:expr, $n_mid:expr, $($n_bot:expr)?),* $(,)?) => {{
        $(const _: () = debug_assert!($n_top < $nodes);)*
        $(const _: () = debug_assert!($n_mid < $nodes);)*
        $($(const _: () = debug_assert!($n_bot < $nodes);)?)*

        let mut m: Matrix<{ $count * 2 * $nodes }, { $count * 2 }, $nodes> = Matrix::ZERO;
        let mut _i = 0;
        $(
            m.data[_i * $nodes + $n_top] = 1.0;
            m.data[_i * $nodes + $n_mid] = -1.0;
            m.data[(_i + 1) * $nodes + $n_mid] = 1.0;
            $(m.data[(_i + 1) * $nodes + $n_bot] = -1.0;)?
            _i += 2;
        )*
        m
    }};
}

#[macro_export]
macro_rules! build_input {
    (
        $count:ident, $nodes:ident, $elem:ident, $name:ident,
        $(($($n1:expr)?, $($n2:expr)?)),* $(,)?
    ) => {
        pub struct $name;

        impl $name {
            pub const INCIDENT: Matrix<{ $count * $nodes }, $count, $nodes> =
                incident!($count, $nodes, $($($n1)?, $($n2)?),*);

            pub const PADDED: Matrix<{ $count * $elem }, $count, $elem> = {{
                let mut m = Matrix::<{ $count * $elem }, $count, $elem>::ZERO;
                let mut col = $elem - $count;
                let mut row = 0;
                while col < $elem {
                    m.data[row * $elem + col] = 1.0;
                    col += 1;
                    row += 1;
                }
                m
            }};
        }
    };
}

#[macro_export]
macro_rules! build_output {
    (
        $count:expr, $nodes:ident, $elem:ident, $name:ident,
        $(($($n1:expr)?, $($n2:expr)?)),* $(,)?
    ) => {
        pub struct $name;

        impl $name {
            pub const INCIDENT: Matrix<{ $count * $nodes }, $count, $nodes> =
                incident!($count, $nodes, $($($n1)?, $($n2)?),*);

            pub const PADDED: Matrix<{ $count * $elem }, $count, $elem> = Self::INCIDENT.expand();
        }
    };
}

#[macro_export]
macro_rules! build_resistor {
    (
        $count:ident, $nodes:ident, $name:ident {
            $($val:literal => ($($n1:expr)?, $($n2:expr)?)),* $(,)?
        }
    ) => {
        pub struct $name;

        impl $name {
            // pub const INCIDENT: Matrix<{ $count * $nodes }, $count, $nodes> =
            //     incident!($count, $nodes, $($($n1)?, $($n2)?),*);

            // pub const DIAGONAL: Matrix<{ $count * $count }, $count> =
            //     diagonal!($count, $(1.0 / $val),*);

            pub const STATE: Matrix<{ $nodes * $nodes }, $nodes> =
                build_component_state!(
                    incident!($count, $nodes, $($($n1)?, $($n2)?),*),
                    diagonal!($count, $(1.0 / $val),*),
                    $count,
                    $nodes
                );
        }
    };
}

#[macro_export]
/// sign for capacitor = 1.0, sign for inductor = -1.0
macro_rules! build_reactive {
    (
        $count:ident, $nodes:ident, $name:ident {
            $($sign:literal: $val:literal => ($($n1:expr)?, $($n2:expr)?)),* $(,)?
        }
    ) => {
        pub struct $name {
            pub diagonal: Matrix<{ $count * $count }, $count>,
        }
        impl $name {
            pub const INCIDENT: Matrix<{ $count * $nodes }, $count, $nodes> =
                incident!($count, $nodes, $($($n1)?, $($n2)?),*);
            pub const Z: Matrix<{ $count * $count }, $count> = {{
                let mut z = Matrix::ZERO;
                let mut i = 0;
                $(
                    z.data[i * $count + i] = $sign;
                    i += 1;
                )*
                z
            }};

            pub const fn init(sample_rate: f64, oversampling: f64) -> Self {
                let s = sample_rate * oversampling;
                Self {
                    diagonal: diagonal!($count, $(
                        if $sign == 1.0 {
                            2.0 * $val * s
                        } else {
                            1.0 / (2.0 * $val * s)
                        }),*
                    )
                }
            }

            pub const fn state(&self) -> Matrix<{ $nodes * $nodes }, $nodes> {
                build_component_state!(
                    Self::INCIDENT,
                    self.diagonal,
                    $count,
                    $nodes
                )
            }
        }
    };
}

#[macro_export]
macro_rules! build_potentiometer {
    (
        $nodes:ident, $name:ident,
        $(p2: $count2:ident {
            $(
                $field2:ident, $update2:ident:
                $val2:literal, $scale2:literal => ($n_top:expr, $n_mid:expr, $($n_bot:expr)?)
            ),* $(,)?
        })?
        $(p1: $count1:ident {
            $(
                $field1:ident, $update1:ident:
                $val1:literal, $scale1:literal => ($n1:expr, $($n2:expr)?)
            ),* $(,)?
        })?
    ) => {
        pub struct $name {
            $($(pub $field2: (f64, f64),)*)?
            $($(pub $field1: f64,)*)?
        }

        impl $name {
            pub const INIT: Self = Self {
                $($($field2: ({ $val2 * (1.0 - $scale2) }, { $val2 * $scale2 }),)*)?
                $($($field1: { $val1 * $scale1 },)*)?
            };

            pub const INCIDENT: Matrix<
                { $nodes $(* $count2 * 2)? $(* $count1)? },
                { 0 $(+ $count2 * 2)? $(+ $count1)? },
                $nodes
            > = {{
                $(
                    $(const _: () = debug_assert!($n_top < $nodes);)*
                    $(const _: () = debug_assert!($n_mid < $nodes);)*
                    $($(const _: () = debug_assert!($n_bot < $nodes);)?)*
                )?
                $(
                    $(const _: () = debug_assert!($n1 < $nodes);)*
                    $($(const _: () = debug_assert!($n2 < $nodes);)?)*
                )?

                let mut m = Matrix::ZERO;
                let mut i = 0;
                $($(
                    m.data[i * $nodes + $n_top] = 1.0;
                    m.data[i * $nodes + $n_mid] = -1.0;
                    m.data[(i + 1) * $nodes + $n_mid] = 1.0;
                    $(m.data[(i + 1) * $nodes + $n_bot] = -1.0;)?
                    i += 2;
                )*)?
                $($(
                    m.data[i * $nodes + $n1] = 1.0;
                    $(m.data[i * $nodes + $n2] = -1.0;)?
                    i += 1;
                )*)?
                m
            }};

            pub const T_INCIDENT: Matrix<
                { $nodes $(* $count2 * 2)? $(* $count1)? },
                $nodes,
                { 0 $(+ $count2 * 2)? $(+ $count1)? },
            > = Self::INCIDENT.const_transpose();

            pub const DIAGONAL: Matrix<
                { (0 $(+ $count2 * 2)? $(+ $count1)?) * (0 $(+ $count2 * 2)? $(+ $count1)?) },
                { 0 $(+ $count2 * 2)? $(+ $count1)? },
            > = {{
                let offset = { 0 $(+ $count2 * 2)? $(+ $count1)? };
                let mut m = Matrix::ZERO;
                let mut i = 0;
                $($(
                    m.data[i * offset + i] = 1.0 / $val2;
                    m.data[(i + 1) * offset + (i + 1)] = 1.0 / $val2;
                    i += 2;
                )*)?
                $($(
                    m.data[i * offset + i] = 1.0 / $val1;
                    i += 1;
                )*)?
                m
            }};

            pub const STATE: Matrix<{ $nodes * $nodes }, $nodes> =
                build_component_state!(
                    Self::INCIDENT,
                    Self::DIAGONAL,
                    { 0 $(+ $count2 * 2)? $(+ $count1)? },
                    $nodes
                );

            pub fn diagonal_r(&self) -> Matrix<
                { (0 $(+ $count2 * 2)? $(+ $count1)?) * (0 $(+ $count2 * 2)? $(+ $count1)?) },
                { 0 $(+ $count2 * 2)? $(+ $count1)? },
            > {
                let offset = { 0 $(+ $count2 * 2)? $(+ $count1)? };
                let mut m = Matrix::ZERO;
                let mut i = 0;
                $($(
                    m.data[i * offset + i] = self.$field2.0;
                    m.data[(i + 1) * offset + (i + 1)] = self.$field2.1;
                    i += 2;
                )*)?
                $($(
                    m.data[i * offset + i] = self.$field1;
                    i += 1;
                )*)?
                m
            }

            $($(
                pub fn $update2(&mut self, scale: f64) {
                    self.$field2.0 = $val2 * (1.0 - scale);
                    self.$field2.1 = $val2 * scale;
                }
            )*)?

            $($(
                pub fn $update1(&mut self, scale: f64) {
                    self.$field1 = $val1 * scale;
                }
            )*)?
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
macro_rules! build_triode {
    (
        $count:ident, $nodes:ident, $elem:ident, $name:ident,
        $(($n_grid:expr, $n_plate:expr, $($n_cathode:expr)?)),* $(,)?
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
            pub const PADDED: Matrix<{ $count * 2 * $elem }, { $count * 2 }, $elem> =
                Self::INCIDENT.expand();
        }
    };
}

#[macro_export]
macro_rules! build_component_state {
    ($state:ident, $rows:ident, $cols:ident) => {
        build_component_state!($state::INCIDENT, $state::DIAGONAL, $rows, $cols)
    };
    ($incident:expr, $diagonal:expr, $rows:expr, $cols:expr) => {{
        $incident
            .const_transpose()
            .const_matmul::<{ $cols * $rows }, _, $rows>(&$diagonal)
            .const_matmul::<{ $cols * $cols }, _, $cols>(&$incident)
    }};
}

#[macro_export]
/// input + resistors + reactives
macro_rules! build_s_matrix {
    ($nodes:ident, $input:expr, $($mat:expr),* $(,)?) => {{
        let mut m = Matrix::ZERO;
        $(m.const_add_mut(&$mat, 0, 0);)*
        m.const_add_mut(&$input.const_transpose(), 0, $nodes);
        m.const_add_mut(&$input, $nodes, 0);
        m.const_factorize().expect("Matrix must not be singular")
    }};
}

#[macro_export]
macro_rules! solve_incident {
    ($name:ident, $count:ident, $elem:ident, $lu_s:ident, $incident:expr) => {
        pub struct $name;
        impl $name {
            pub const MATRIX: Matrix<{ $count * $elem }, $elem, $count> = {{
                let pad_i_t: Matrix<{ $count * $elem }, $count, $elem> =
                    $incident.expand();
                $lu_s.const_solve_mat_generic(&pad_i_t.const_transpose())
            }};
        }
    };
}

#[macro_export]
macro_rules! z2gx { // 2 * Z * Gx
    ($name:ident, $count:ident, $z:expr, $gx:expr) => {
        const $name: Matrix<{ $count * $count }, $count> = {{
            $z.const_scalar_mul(2.0)
                .const_matmul::<{ $count * $count }, _, $count>(&$gx)
        }};
    };
}

#[macro_export]
macro_rules! z2gx_nxp {
    ($name:ident, $count:ident, $elem:ident, $z2gx:expr, $nxp:expr) => {
        const $name: Matrix<{ $count * $elem }, $count, $elem> = {{
            $z2gx.const_matmul(&$nxp)
        }};
    };
}

#[macro_export]
/// Q, Ux, Uo, Un, Uu
/// A, B, C, D, E, F, G, H, K
macro_rules! constant_state_space {
    (
        $name:ident, $nodes:ident,
        $num_r:ident, $r:ident,
        $num_x:ident, $x:ident,
        $num_u:ident, $u:ident,
        $num_o:ident, $o:ident,
        $num_n:ident, $n:ident,
        // $(pot: $num_p:ident, $p:ident,)?
        // $(switches: $num_s:ident, $s:ident,)?
    ) => {
        pub struct $name {
            pub a0: Matrix<{ $num_x * $num_x }, $num_x>,
            pub b0: Matrix<{ $num_x * $num_u }, $num_x, $num_u>,
            pub c0: Matrix<{ $num_x * $num_n * 2 }, $num_x, { $num_n * 2 }>,
            pub d0: Matrix<{ $num_o * $num_x }, $num_o, $num_x>,
            pub e0: Matrix<{ $num_o * $num_u }, $num_o, $num_u>,
            pub f0: Matrix<{ $num_o * $num_n * 2 }, $num_o, { $num_n * 2 }>,
            pub g0: Matrix<{ $num_n * 2 * $num_x }, { $num_n * 2 }, $num_x>,
            pub h0: Matrix<{ $num_n * 2 * $num_u }, { $num_n * 2 }, $num_u>,
            pub k0: Matrix<{ $num_n * 4 * $num_n }, { $num_n * 2 }>,

            // $(
            //     pub ux: Matrix<{ $num_x * $num_p }, $num_x, $num_p>,
            //     pub uo: Matrix<{ $num_o * $num_p }, $num_o, $num_p>,
            //     pub un: Matrix<{ $num_n * $num_p }, $num_n, $num_p>,
            //     pub uu: Matrix<{ $num_u * $num_p }, $num_u, $num_p>,
            //     pub potentiometers: $p,
            // )?

            // $(pub switches: $s,)?
        }

        impl $name {
            pub const fn init(sample_rate: f64, oversampling: f64) -> Self {
                // const ELEM: usize = $nodes $(+ $num_s)? + $num_u;
                const ELEM: usize = $nodes + $num_u;
                const LEN: usize = ELEM * ELEM;

                // $(let potentiometers = $p::INIT;)?
                // $(let switches = $s::INIT;)?

                let reactives = $x::init(sample_rate, oversampling);
                let nxp: Matrix<{ $num_x * ELEM }, $num_x, ELEM> = $x::INCIDENT.expand();

                let z2gx: Matrix<{ $num_x * $num_x }, $num_x> = $x::Z
                    .const_scalar_mul(2.0)
                    .const_matmul::<{ $num_x * $num_x }, _, $num_x>(&reactives.diagonal);

                let z2gx_nxp: Matrix<{ $num_x * ELEM }, $num_x, ELEM> =
                    z2gx.const_matmul(&nxp);

                let si0: LUMatrix<LEN, ELEM> = {
                    let mut m = Matrix::ZERO;
                    m.const_add_mut(&reactives.state(), 0, 0);
                    m.const_add_mut(&$r::STATE, 0, 0);
                    // $(m.const_add_mut(&$p::STATE, 0, 0);)?
                    m.const_add_mut(&$u::INCIDENT.const_transpose(), 0, $nodes);
                    m.const_add_mut(&$u::INCIDENT, $nodes, 0);
                    m.const_factorize().expect("Matrix must not be singular")
                };

                let si_nxpt: Matrix<{ $num_x * ELEM }, ELEM, $num_x> = si0
                    .const_solve_mat_generic(&nxp.const_transpose());

                let si_nupt: Matrix<{ $num_u * ELEM }, ELEM, $num_u> = si0
                    .const_solve_mat_generic(&$u::PADDED.const_transpose());

                let si_nnpt: Matrix<{ $num_n * 2 * ELEM }, ELEM, { $num_n * 2 }> = si0
                    .const_solve_mat_generic(&$n::PADDED.const_transpose());

                // $(
                //     let si_nppt: Matrix<{ $num_p * ELEM }, ELEM, $num_v> = si0
                //         .const_solve_mat_generic(&$p:PADDED.const_transpose());
                // )?

                Self {
                    a0: z2gx_nxp.const_matmul(&si_nxpt).const_sub_by_mat(&$x::Z),
                    b0: z2gx_nxp.const_matmul(&si_nupt),
                    c0: z2gx_nxp.const_matmul(&si_nnpt),
                    d0: $o::PADDED.const_matmul(&si_nxpt),
                    e0: $o::PADDED.const_matmul(&si_nupt),
                    f0: $o::PADDED.const_matmul(&si_nnpt),
                    g0: $n::PADDED.const_matmul(&si_nxpt),
                    h0: $n::PADDED.const_matmul(&si_nupt),
                    k0: $n::PADDED.const_matmul(&si_nnpt),

                    // $(
                    //     ux: $x::PADDED.const_matmul(&si_nppt),
                    //     uo: $o::PADDED.const_matmul(&si_nppt),
                    //     un: $n::PADDED.const_matmul(&si_nppt),
                    //     uu: $u::PADDED.const_matmul(&si_nppt),
                    //     potentiometers,
                    // )?

                    // $(switches)?
                }
            }
        }

        impl core::fmt::Debug for $name {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.debug_struct(stringify!($name))
                    .field("a0", &format!("Matrix<{}x{}>", $num_x, $num_x))
                    .field("b0", &format!("Matrix<{}x{}>", $num_x, $num_u))
                    .field("c0", &format!("Matrix<{}x{}>", $num_x, $num_n))
                    .field("d0", &format!("Matrix<{}x{}>", $num_o, $num_x))
                    .field("e0", &format!("Matrix<{}x{}>", $num_o, $num_u))
                    .field("f0", &format!("Matrix<{}x{}>", $num_o, $num_n))
                    .field("g0", &format!("Matrix<{}x{}>", $num_n, $num_x))
                    .field("h0", &format!("Matrix<{}x{}>", $num_n, $num_u))
                    .field("k0", &format!("Matrix<{}x{}>", $num_n, $num_n))
                    // $(
                    //     .field("ux", &format!("Matrix<{}x{}>", $num_x, $num_p))
                    //     .field("uo", &format!("Matrix<{}x{}>", $num_o, $num_p))
                    //     .field("un", &format!("Matrix<{}x{}>", $num_n, $num_p))
                    //     .field("uu", &format!("Matrix<{}x{}>", $num_u, $num_p))
                    // )?
                    .finish()
            }
        }
    };
}

// #[cfg(test)]
// mod state_test {
//     #![allow(unused)]
//     use math::matrix::Matrix;
//     use math::lu::LUMatrix;
//     use components::linear::*;

//     const NUM_R: usize = 4;
//     const NUM_X: usize = 2;
//     const NUM_N: usize = 1;
//     // const NUM_POT1: usize = 2;
//     // const NUM_POT2: usize = 2;

//     // const NUM_S: usize = 1;
//     const NUM_U: usize = 2;
//     const NUM_O: usize = 1;

//     const NODES: usize = 5;
//     const ELEM: usize = NODES + NUM_U;
//     // const ELEM: usize = NODES + NUM_S + NUM_U;
//     // const LEN: usize = ELEM * ELEM;

//     build_resistor!(
//         NUM_R, NODES,
//         ResistorState {
//             1e6 => (0, ),
//             1.5e3 => (1, ),
//             15e3 => (2, ),
//             150e3 => (3, 4),
//         }
//     );

//     build_reactive!(
//         NUM_X, NODES,
//         ReactiveState {
//             1.0: 0.047e-6 => (1, ),
//             1.0: 15e-6 => (1, 2),
//         }
//     );

//     // build_potentiometer!(
//     //     NODES, PotentiometerState,
//     //     p2: POT_2 {
//     //         treble, update_treble: 250e3, 0.8 => (2, 3, 4),
//     //         gain, update_gain: 1e6, 0.5 => (3, 7,),
//     //     }
//     //     p1: POT_1 {
//     //         bass, update_bass: 250e3, 0.25 => (4, 6),
//     //         mid, update_mid: 10e3, 0.33 => (6,),
//     //     }
//     // );

//     build_triode!(
//         NUM_N, NODES, ELEM, V1aState,
//         (0, 2, 1)
//     );

//     build_input!(NUM_U, NODES, ELEM, InputState, (0, ), (3, ));
//     build_output!(1, NODES, ELEM, CircuitOutput, (4, ));

//     // build_switch!(
//     //     NUM_SW, NODES, SwitchState {
//     //         (true => 1, 2),
//     //     }
//     // );

//     constant_state_space!(
//         StateSpace, NODES,
//         NUM_R, ResistorState,
//         NUM_X, ReactiveState,
//         NUM_U, InputState,
//         NUM_O, CircuitOutput,
//         NUM_N, V1aState,
//     );

//     #[test]
//     fn state_test() {
//         let s = StateSpace::init(48e3, 1.0);
//         println!("a0: {:?}", s.a0);
//         println!("b0: {:?}", s.b0);
//         println!("c0: {:?}", s.c0);
//         println!("d0: {:?}", s.d0);
//         println!("e0: {:?}", s.e0);
//         println!("f0: {:?}", s.f0);
//         println!("g0: {:?}", s.g0);
//         println!("h0: {:?}", s.h0);
//         println!("k0: {:?}", s.k0);
//         // println!("{:?}", StateSpace::init(48e3, 1.0));
//     }
// }

// #[macro_export]
// macro_rules! build_vari_resistor { // variable resistor
//     (
//         $count:ident, $nodes:ident, $name:ident {
//             $((
//                 $field:ident, $update_field:ident:
//                 $val1:literal, $val2:literal => $n1:expr, $($n2:expr)?
//             )),* $(,)?
//         }
//     ) => {
//         struct_builder!($name, $($field: f64),*);

//         impl $name {
//             pub const INIT: Self = Self {
//                 $($field: { $val1 * $val2 }),*,
//             };
//             pub const INCIDENT: Matrix<{ $count * $nodes }, $count, $nodes> =
//                 incident!($count, $nodes, $($n1, $($n2)?),*);

//             pub const T_INCIDENT: Matrix<{ $count * $nodes }, $nodes, $count> =
//                 Self::INCIDENT.const_transpose();

//             pub const DIAGONAL: Matrix<{ $count * $count }, $count> =
//                 diagonal!($count, $(1.0 / $val1),*);

//             pub const STATE: Matrix<{ $nodes * $nodes }, $nodes> =
//                 build_component_state!(
//                     Self::INCIDENT,
//                     Self::DIAGONAL,
//                     $count,
//                     $nodes
//                 );

//             pub const fn rv(&self) -> Matrix<{ $count * $count }, $count> {
//                 diagonal!($count, $(self.$field),*)
//             }

//             $(
//                 pub fn $update_field(&mut self, val: f64) {
//                     self.$field = $val1 * val
//                 }
//             )*
//         }
//     };
// }
