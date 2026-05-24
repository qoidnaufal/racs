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
//! Ux = Nx_p · Sⁱ · (Npot_p, Nswitch_p)ᵀ
//! Uo = No_p · Sⁱ · (Npot_p, Nswitch_p)ᵀ
//! Un = Nn_p · Sⁱ · (Npot_p, Nswitch_p)ᵀ
//! Uu = Nu_I · Sⁱ · (Npot_p, Nswitch_p)ᵀ
//! 
//! # Update
//! Variables: `Potentiometer`, `Switch`
//! 
//! ### Woodbury
//! (A + UCV)⁻¹ = A⁻¹ - A⁻¹U(C⁻¹ + VA⁻¹U)⁻¹VA⁻¹
//! UCV = │U₁ U₂│ . │ C₁ 0 │ . │V₁│
//!                 │ 0  C₂│   │V₂│
//! 
//! S  = S₀ + (Nvar_pᵀ · Rvarⁱ · Nvar_p)
//! Sⁱ = S₀ⁱ - S₀ⁱ · Nvar_pᵀ · (Rvarⁱ + Q)ⁱ · Nvar_p · S₀ⁱ
//! Rvar = diagonal of Pot & Identity
//! Q  = Nvar_p · (S₀ⁱ · Nvar_pᵀ) -> (Npot_p, Switchdata) · (S₀ⁱ · (Npot_p, Nswitch_p)ᵀ)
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
    ($count:expr, $($val:expr),* $(,)?) => {{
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
        $nodes:ident, $name:ident, $num_u:literal {
            $(($($n1:expr)?, $($n2:expr)?)),* $(,)?
        }
    ) => {
        pub struct $name {
            pub matrix: Matrix<$num_u, $num_u, 1>,
        }

        impl $name {
            pub const INIT: Self = Self {
                matrix: Matrix::ZERO,
            };

            pub const INCIDENT: Matrix<{ $num_u * $nodes }, $num_u, $nodes> = {{
                $($(const _: () = debug_assert!($n1 < $nodes);)?)*
                $($(const _: () = debug_assert!($n2 < $nodes);)?)*

                let mut m = Matrix::ZERO;
                let mut i = 0;
                $(
                    $(m.data[i * $nodes + $n1] = 1.0;)?
                    $(m.data[i * $nodes + $n2] = -1.0;)?
                    i += 1;
                )*
                m
            }};

            pub const T_INCIDENT: Matrix<{ $num_u * $nodes }, $nodes, $num_u> = Self::INCIDENT.const_transpose();
        }
    }
}

#[macro_export]
macro_rules! build_output {
    (
        $nodes:ident, $name:ident, $count:literal {
            $(($($n1:expr)?, $($n2:expr)?)),* $(,)?
        }
    ) => {
        pub struct $name;

        impl $name {
            pub const INCIDENT: Matrix<{ $count * $nodes }, $count, $nodes> =
                incident!($count, $nodes, $($($n1)?, $($n2)?),*);
        }
    };
}

#[macro_export]
macro_rules! build_resistor {
    (
        $nodes:ident, $name:ident, $count:literal {
            $($field:ident: $val:expr => ($($n1:expr)?, $($n2:expr)?)),* $(,)?
        }
    ) => {
        pub struct $name;

        impl $name {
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
macro_rules! build_reactive {
    (
        $nodes:ident, $name:ident,
        c: $num_c:literal {
            $($field_c:ident: $val_c:expr => ($($nc1:ident)?, $($nc2:ident)?)),* $(,)?
        }
        $(l: $num_l:literal {
            $($field_l:ident: $val_l:expr => ($($nl1:ident)?, $($nl2:ident)?)),* $(,)?
        })?
        $(rl: $num_rl:literal {
            $($field_rl:ident: $val_r:expr, $val_l2:expr => ($($nrl1:ident)?, $($nrl2:ident)?)),* $(,)?
        })?
    ) => {
        pub struct $name;

        impl $name {
            pub const Z: Matrix<
                { ($num_c $(+ $num_l)? $(+ $num_rl)?) * ($num_c $(+ $num_l)? $(+ $num_rl)?) },
                { $num_c $(+ $num_l)? $(+ $num_rl)? }
            > = {{
                let mut z = Matrix::IDENTITY;
                let mut i = $num_c;
                let n = $num_c $(+ $num_l)? $(+ $num_rl)?;
                while i < n {
                    z.data[i * n + i] = -1.0;
                    i += 1;
                }
                z
            }};

            pub const INCIDENT: Matrix<
                { ($num_c $(+ $num_l)? $(+ $num_rl)?) * $nodes },
                { $num_c $(+ $num_l)? $(+ $num_rl)? },
                $nodes
            > = {{
                $($(const _: () = debug_assert!($nc1 < $nodes);)?)*
                $($(const _: () = debug_assert!($nc2 < $nodes);)?)*
                $($($(const _: () = debug_assert!($nl1 < $nodes);)?)*)?
                $($($(const _: () = debug_assert!($nl2 < $nodes);)?)*)?
                $($($(const _: () = debug_assert!($nrl1 < $nodes);)?)*)?
                $($($(const _: () = debug_assert!($nrl2 < $nodes);)?)*)?

                let mut nx = Matrix::ZERO;
                let mut i = 0;
                $(
                    $(nx.data[i * $nodes + $nc1] = 1.0;)?
                    $(nx.data[i * $nodes + $nc2] = -1.0;)?
                    i += 1;
                )*
                $($(
                    $(nx.data[i * $nodes + $nl1] = 1.0;)?
                    $(nx.data[i * $nodes + $nl2] = -1.0;)?
                    i += 1;
                )*)?
                $($(
                    $(nx.data[i * $nodes + $nrl1] = 1.0;)?
                    $(nx.data[i * $nodes + $nrl2] = -1.0;)?
                    i += 1;
                )*)?
                nx
            }};

            pub const T_INCIDENT: Matrix<
                { ($num_c $(+ $num_l)? $(+ $num_rl)?) * $nodes },
                $nodes,
                { $num_c $(+ $num_l)? $(+ $num_rl)? },
            > = Self::INCIDENT.const_transpose();

            #[inline(always)]
            pub const fn diagonal(sample_rate: f64) -> Matrix<
                { ($num_c $(+ $num_l)? $(+ $num_rl)?) * ($num_c $(+ $num_l)? $(+ $num_rl)?) },
                { $num_c $(+ $num_l)? $(+ $num_rl)? }
            > {
                let mut gx = Matrix::ZERO;
                let mut i = 0;
                let offset = $num_c $(+ $num_l)? $(+ $num_rl)?;
                $(
                    gx.data[i * offset + i] = 2.0 * $val_c * sample_rate;
                    i += 1;
                )*
                $($(
                    gx.data[i * offset + i] = 1.0 / (2.0 * $val_l * sample_rate);
                    i += 1;
                )*)?
                $($(
                    gx.data[i * offset + i] = 1.0 / (2.0 * $val_l2 * sample_rate + $val_r);
                    i += 1;
                )*)?
                gx
            }

            #[inline(always)]
            pub const fn state(sample_rate: f64) -> Matrix<{ $nodes * $nodes }, $nodes> {
                Self::T_INCIDENT
                    .const_matmul::<
                        { ($num_c $(+ $num_l)? $(+ $num_rl)?) * $nodes }, _,
                        { $num_c $(+ $num_l)? $(+ $num_rl)? }
                    >(&Self::diagonal(sample_rate))
                    .const_matmul::<{ $nodes * $nodes }, _, $nodes>(&Self::INCIDENT)
            }
        }
    };
}

#[macro_export]
macro_rules! build_potentiometer {
    (
        $nodes:ident, $name:ident,
        $(p2: $count2:literal {
            $(
                $field2:ident, $update2:ident:
                $val2:literal, $scale2:literal => ($n_top:expr, $n_mid:expr, $($n_bot:expr)?)
            ),* $(,)?
        })?
        $(p1: $count1:literal {
            $(
                $field1:ident, $update1:ident:
                $val1:literal, $scale1:literal => ($n1:expr, $($n2:expr)?)
            ),* $(,)?
        })?
    ) => {
        #[derive(Debug)]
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

            pub fn diagonal_update(&self) -> Matrix<
                { (0 $(+ $count2 * 2)? $(+ $count1)?) * (0 $(+ $count2 * 2)? $(+ $count1)?) },
                { 0 $(+ $count2 * 2)? $(+ $count1)? },
            > {
                let offset = { 0 $(+ $count2 * 2)? $(+ $count1)? };
                let mut m = Matrix::ZERO;
                let mut i = 0;
                $($(
                    m.data[i * offset + i] = (1.0 / self.$field2.0) - (1.0 / $val2);
                    m.data[(i + 1) * offset + (i + 1)] = (1.0 / self.$field2.1) - (1.0 / $val2);
                    i += 2;
                )*)?
                $($(
                    m.data[i * offset + i] = (1.0 / self.$field1) - (1.0 / $val1);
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
        $nodes:ident, $name:ident, $count:literal {
            $($field:ident, $update_field:ident: $closed:literal => ($($n1:expr)?, $($n2:expr)?)),* $(,)?
        }
    ) => {
        #[derive(Debug)]
        pub struct $name {
            $($field: bool,)*
        }
        impl $name {
            pub const INIT: Self = Self {
                $($field: $closed,)*
            };

            pub const INCIDENT: Matrix<{ $count * ($nodes + $count) }, $count, { $nodes + $count }> =
                incident!($count, { $nodes + $count }, $($($n1)?, $($n2)?),*);

            pub const T_INCIDENT: Matrix<{ $count * ($nodes + $count) }, { $nodes + $count }, $count> =
                Self::INCIDENT.const_transpose();

            pub const DATA: Matrix<{ $count * ($nodes + $count) }, $count, { $nodes + $count }> = {{
                let mut m = Matrix::ZERO;
                let mut i = 0;
                $(
                    $(m.data[i * ($nodes + $count) + $n1] = $closed as u8 as f64;)?
                    $(m.data[i * ($nodes + $count) + $n2] = -($closed as u8 as f64);)?
                    m.data[i * ($nodes + $count) + $nodes + i] = 1.0 - ($closed as u8 as f64);
                    i += 1;
                )*
                m
            }};

            pub const fn data(&self) -> Matrix<{ $count * ($nodes + $count) }, $count, { $nodes + $count }> {
                let mut m = Matrix::ZERO;
                let mut i = 0;
                $(
                    let sc = self.$field as u8 as f64;
                    let ic = $closed as u8 as f64;
                    $(m.data[i * ($nodes + $count) + $n1] = sc - ic;)?
                    $(m.data[i * ($nodes + $count) + $n2] = -(sc - ic);)?
                    m.data[i * ($nodes + $count) + $nodes + i] = (1.0 - sc) - (1.0 - ic);
                    i += 1;
                )*
                m
            }

            $(
                pub fn $update_field(&mut self, active: bool) {
                    self.$field = active
                }
            )*
        }
    };
}

#[macro_export]
macro_rules! build_triode {
    (
        $nodes:ident, $name:ident, $count:literal {
            $(($n_grid:expr, $n_plate:expr, $($n_cathode:expr)?)),* $(,)?
        }
    ) => {
        pub struct $name;
        impl $name {
            pub const INCIDENT: Matrix<{ $count * 2 * $nodes }, { $count * 2 }, $nodes> = {{
                $(const _: () = debug_assert!($n_plate < $nodes);)*
                $(const _: () = debug_assert!($n_grid < $nodes);)*
                $($(const _: () = debug_assert!($n_cathode < $nodes);)?)*
                let mut m = Matrix::ZERO;
                let mut i = 0;
                $(
                    m.data[i * $nodes + $n_grid] = 1.0;
                    m.data[(i + 1) * $nodes + $n_plate] = 1.0;
                    $(
                        m.data[i * $nodes + $n_cathode] = -1.0;
                        m.data[(i + 1) * $nodes + $n_cathode] = -1.0;
                    )?
                    i += 2;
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
    ($incident:expr, $diagonal:expr, $rows:expr, $cols:expr) => {{
        $incident
            .const_transpose()
            .const_matmul::<{ $cols * $rows }, _, $rows>(&$diagonal)
            .const_matmul::<{ $cols * $cols }, _, $cols>(&$incident)
    }};
}

#[macro_export]
/// # Args
/// nodes, name,
/// r, num_r,
/// x, num_x,
/// u, num_u,
/// o, num_o,
/// n, num_n,
/// non-linear function,
/// pot: p, num_p1, num_p2,
/// switches: s, num_s,
/// 
/// # Non-linear function
/// non-linear function will take a Matrix<num_n * 2, num_n * 2, 1> as argument
/// and produces Matrix<num_n * 2, num_n * 2, 1> and Matrix<num_n * num_n * 4, num_n * 2>
macro_rules! create_state_space {
    (
        $nodes:ident, $name:ident,
        $r:ident, $num_r:literal,
        $x:ident, $num_x:literal,
        $u:ident, $num_u:literal,
        $o:ident, $num_o:literal,
        $n:ident, $num_n:literal,
        $f:ident,
        $(pot: $p:ident, $num_p1:literal, $num_p2:literal)? $(,)?
        $(switches: $s:ident, $num_s:literal)?
        $(,)?
    ) => {
        #[derive(Debug)]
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

            pub a: Matrix<{ $num_x * $num_x }, $num_x>,
            pub b: Matrix<{ $num_x * $num_u }, $num_x, $num_u>,
            pub c: Matrix<{ $num_x * $num_n * 2 }, $num_x, { $num_n * 2 }>,
            pub d: Matrix<{ $num_o * $num_x }, $num_o, $num_x>,
            pub e: Matrix<{ $num_o * $num_u }, $num_o, $num_u>,
            pub f: Matrix<{ $num_o * $num_n * 2 }, $num_o, { $num_n * 2 }>,
            pub g: Matrix<{ $num_n * 2 * $num_x }, { $num_n * 2 }, $num_x>,
            pub h: Matrix<{ $num_n * 2 * $num_u }, { $num_n * 2 }, $num_u>,
            pub k: Matrix<{ $num_n * 4 * $num_n }, { $num_n * 2 }>,

            pub z2gx: Matrix<{ $num_x * $num_x }, $num_x>,

            pub x: Matrix<$num_x, $num_x, 1>,
            pub u: Matrix<$num_u, $num_u, 1>,
            pub i: Matrix<{ $num_n * 2 }, { $num_n * 2 }, 1>,
            pub v: Matrix<{ $num_n * 2 }, { $num_n * 2 }, 1>,
            pub y: Matrix<$num_o, $num_o, 1>,

            pub si_nvar_t: Matrix<
                { ($nodes + $num_u $(+ $num_s)?) * (0 $(+ $num_p2 * 2 + $num_p1)? $(+ $num_s)?) },
                { $nodes + $num_u $(+ $num_s)? },
                { 0 $(+ $num_p2 * 2 + $num_p1)? $(+ $num_s)? }
            >,

            pub q_var: LUMatrix<
                { (0 $(+ $num_p2 * 2 + $num_p1)? $(+ $num_s)?) * (0 $(+ $num_p2 * 2 + $num_p1)? $(+ $num_s)?) },
                { 0 $(+ $num_p2 * 2 + $num_p1)? $(+ $num_s)? }
            >,

            pub ux: Matrix<
                { $num_x * (0 $(+ $num_p2 * 2 + $num_p1)? $(+$num_s)?) },
                 $num_x ,
                { 0 $(+ $num_p2 * 2 + $num_p1)? $(+ $num_s)? }
            >,
            pub uo: Matrix<
                { $num_o * (0 $(+ $num_p2 * 2 + $num_p1)? $(+$num_s)?) },
                $num_o,
                { 0 $(+ $num_p2 * 2 + $num_p1)? $(+ $num_s)? }
            >,
            pub un: Matrix<
                { $num_n * 2 * (0 $(+ $num_p2 * 2 + $num_p1)? $(+ $num_s)?) },
                { $num_n * 2 },
                { 0 $(+ $num_p2 * 2 + $num_p1)? $(+ $num_s)? }
            >,
            pub uu: Matrix<
                { $num_u * (0 $(+ $num_p2 * 2 + $num_p1)? $(+ $num_s)?) },
                $num_u,
                { 0 $(+ $num_p2 * 2 + $num_p1)? $(+ $num_s)? }
            >,

            pub ux_t: Matrix<
                { $num_x * (0 $(+ $num_p2 * 2 + $num_p1)? $(+ $num_s)?) },
                { 0 $(+ $num_p2 * 2 + $num_p1)? $(+ $num_s)? },
                $num_x
            >,
            pub uo_t: Matrix<
                { $num_o * (0 $(+ $num_p2 * 2 + $num_p1)? $(+$num_s)?) },
                { 0 $(+ $num_p2 * 2 + $num_p1)? $(+ $num_s)? },
                $num_o
            >,
            pub un_t: Matrix<
                { $num_n * 2 * (0 $(+ $num_p2 * 2 + $num_p1)? $(+ $num_s)?) },
                { 0 $(+ $num_p2 * 2 + $num_p1)? $(+ $num_s)? },
                { $num_n * 2 }
            >,
            pub uu_t: Matrix<
                { $num_u * (0 $(+ $num_p2 * 2 + $num_p1)? $(+ $num_s)?) },
                { 0 $(+ $num_p2 * 2 + $num_p1)? $(+ $num_s)? },
                $num_u
            >,

            $(pub potentiometers: $p,)?

            $(pub switches: $s,)?

            pub dirty: bool,
            pub converged: usize,
            pub diverged: usize,
            pub failed: usize,
        }

        const MAX_ITER: usize = 60;
        const RELATIVE_TOLERANCE: f64 = 1e-4 * 1e-4;
        const ABSOLUTE_TOLERANCE: f64 = 1e-6 * 1e-6;

        impl $name {
            pub fn init(sample_rate: f64, oversampling: f64) -> Self {
                const ELEM: usize = $nodes $(+ $num_s)? + $num_u;
                const LEN: usize = ELEM * ELEM;

                let nxp: Matrix<{ $num_x * ELEM }, $num_x, ELEM> = $x::INCIDENT.expand();
                let gx = $x::diagonal(sample_rate * oversampling);

                let z2gx: Matrix<{ $num_x * $num_x }, $num_x> = $x::Z
                    .scalar_mul(2.0)
                    .matmul::<{ $num_x * $num_x }, _, $num_x>(&gx);

                let z2gx_nxp: Matrix<{ $num_x * ELEM }, $num_x, ELEM> =
                    z2gx.const_matmul(&nxp);

                let mut m = Matrix::ZERO;
                m.const_add_mut(&$r::STATE, 0, 0);
                m.const_add_mut(&$x::state(sample_rate * oversampling), 0, 0);

                $(m.const_add_mut(&$p::STATE, 0, 0);)?
                $(m.const_add_mut(&$s::T_INCIDENT, 0, $nodes);)?
                $(m.const_add_mut(&$s::DATA, $nodes, 0);)?

                m.const_add_mut(&$u::T_INCIDENT, 0, ($nodes $(+ $num_s)?));
                m.const_add_mut(&$u::INCIDENT, ($nodes $(+ $num_s)?), 0);

                let mut si0 = LUMatrix::<LEN, ELEM>::INIT;
                let not_singular = si0.factorize_from(&m);
                debug_assert!(not_singular, "Matrix must not be singular");

                // let si0: LUMatrix<LEN, ELEM> = {
                //     let mut m = Matrix::ZERO;
                //     m.const_add_mut(&$r::STATE, 0, 0);
                //     m.const_add_mut(&$x::state(sample_rate * oversampling), 0, 0);

                //     $(m.const_add_mut(&$p::STATE, 0, 0);)?
                //     $(m.const_add_mut(&$s::T_INCIDENT, 0, $nodes);)?
                //     $(m.const_add_mut(&$s::DATA, $nodes, 0);)?

                //     m.const_add_mut(&$u::T_INCIDENT, 0, ($nodes $(+ $num_s)?));
                //     m.const_add_mut(&$u::INCIDENT, ($nodes $(+ $num_s)?), 0);

                //     m.const_factorize().expect("Matrix must not be singular")
                // };

                let si_nxpt: Matrix<{ $num_x * ELEM }, ELEM, $num_x> = si0
                    .solve_mat_generic(&$x::T_INCIDENT.expand::<{ ELEM * $num_x }, ELEM, $num_x>());

                let si_nupt: Matrix<{ $num_u * ELEM }, ELEM, $num_u> = si0
                    .solve_mat_generic(&$u::T_INCIDENT.expand::<{ ELEM * $num_u }, ELEM, $num_u>());

                let si_nnpt: Matrix<{ $num_n * 2 * ELEM }, ELEM, { $num_n * 2 }> = si0
                    .solve_mat_generic(&$n::T_INCIDENT.expand::<{ $num_n * 2 * ELEM }, ELEM, { $num_n * 2 }>());

                let a0 = z2gx_nxp.matmul(&si_nxpt) - $x::Z;
                let b0 = z2gx_nxp.matmul(&si_nupt);
                let c0 = z2gx_nxp.matmul(&si_nnpt);
                let d0 = $o::INCIDENT.expand::<{ $num_o * ELEM }, $num_o, ELEM>().matmul(&si_nxpt);
                let e0 = $o::INCIDENT.expand::<{ $num_o * ELEM }, $num_o, ELEM>().matmul(&si_nupt);
                let f0 = $o::INCIDENT.expand::<{ $num_o * ELEM }, $num_o, ELEM>().matmul(&si_nnpt);
                let g0 = $n::INCIDENT.expand::<{ $num_n * 2 * ELEM }, { $num_n * 2 }, ELEM>().matmul(&si_nxpt);
                let h0 = $n::INCIDENT.expand::<{ $num_n * 2 * ELEM }, { $num_n * 2 }, ELEM>().matmul(&si_nupt);
                let k0 = $n::INCIDENT.expand::<{ $num_n * 2 * ELEM }, { $num_n * 2 }, ELEM>().matmul(&si_nnpt);

                const NUM_POT: usize = 0 $(+ $num_p2 * 2 + $num_p1)?;
                const NUM_SWITCHES: usize = 0 $(+ $num_s)?;

                let mut nvar_t = Matrix::<{ ELEM * (NUM_POT + NUM_SWITCHES) }, ELEM, { NUM_POT + NUM_SWITCHES }>::ZERO;
                $(nvar_t.const_add_mut(&$p::T_INCIDENT, 0, 0);)?
                $(nvar_t.const_add_mut(&$s::T_INCIDENT, NUM_POT, NUM_POT);)?
                let si_nvar_t = si0.solve_mat_generic(&nvar_t);

                // let mut nvar = Matrix::<{ ELEM * (NUM_POT + NUM_SWITCHES) }, { NUM_POT + NUM_SWITCHES }, ELEM>::ZERO;
                // $(nvar.const_add_mut(&$p::INCIDENT, 0, 0);)?
                // $(nvar.const_add_mut(&$s::INCIDENT, NUM_POT, NUM_POT);)?

                // let si_nvar_t = si0.solve_mat_by_column(&nvar).transpose();

                let ux = $x::INCIDENT.expand::<{ $num_x * ELEM }, $num_x, ELEM>().matmul(&si_nvar_t);
                let uo = $o::INCIDENT.expand::<{ $num_o * ELEM }, $num_o, ELEM>().matmul(&si_nvar_t);
                let un = $n::INCIDENT.expand::<{ $num_n * 2 * ELEM }, { $num_n * 2 }, ELEM>().matmul(&si_nvar_t);
                let uu = $u::INCIDENT.expand::<{ $num_u * ELEM }, $num_u, ELEM>().matmul(&si_nvar_t);

                Self {
                    a0, b0, c0, d0, e0, f0, g0, h0, k0,
                    a: a0, b: b0, c: c0,
                    d: d0, e: e0, f: f0,
                    g: g0, h: h0, k: k0,

                    z2gx,

                    x: Matrix::ZERO,
                    u: Matrix::ZERO,
                    i: Matrix::ZERO,
                    v: Matrix::ZERO,
                    y: Matrix::ZERO,

                    si_nvar_t,
                    q_var: LUMatrix::INIT,
                    ux, uo, un, uu,
                    ux_t: ux.transpose(),
                    uo_t: uo.transpose(),
                    un_t: un.transpose(),
                    uu_t: uu.transpose(),
                    $(potentiometers: $p::INIT,)?
                    $(switches: $s::INIT,)?

                    dirty: false,
                    converged: 0,
                    diverged: 0,
                    failed: 0,
                }
            }

            #[inline(always)]
            pub fn reset(&mut self) {
                self.x = Matrix::ZERO;
                self.v = Matrix::ZERO;
                self.i = Matrix::ZERO;
                self.y = Matrix::ZERO;
            }

            #[inline(always)]
            pub fn set_input(&mut self, idx: usize, v: f64) {
                self.u[idx] = v;
            }

            #[inline(always)]
            pub fn update_c(&self) -> Matrix<
                { (0 $(+ $num_p2 * 2 + $num_p1)? $(+ $num_s)?) * (0 $(+ $num_p2 * 2 + $num_p1)? $(+ $num_s)?) },
                { 0 $(+ $num_p2 * 2 + $num_p1)? $(+ $num_s)? }
            > {
                let mut m = Matrix::ZERO;
                let d = self.potentiometers.diagonal_update();
                let offset = 0 $(+ $num_p2 * 2 + $num_p1)?;
                let stride = 0 $(+ $num_p2 * 2 + $num_p1)? $(+ $num_s)?;
                for i in 0..offset {
                    unsafe {
                        core::ptr::copy_nonoverlapping(
                            d.data.as_ptr().add(i * offset),
                            m.data.as_mut_ptr().add(i * stride),
                            offset
                        );
                    }
                }
                m
            }

            #[inline(always)]
            pub fn update_v(&self) -> Matrix<
                { (0 $(+ $num_p2 * 2 + $num_p1)? $(+ $num_s)?) * ($nodes + $num_u $(+ $num_s)?) },
                { 0 $(+ $num_p2 * 2 + $num_p1)? $(+ $num_s)? },
                { $nodes + $num_u $(+ $num_s)? },
            > {
                let mut m = Matrix::ZERO;
                $(m.const_add_mut(&$p::INCIDENT, 0, 0);)?
                let offset = 0 $(+ $num_p2 * 2 + $num_p1)?;
                $(
                    let _ = $num_s;
                    m.const_add_mut(&self.switches.data(), offset, 0);
                )?
                m
            }

            pub fn refresh(&mut self) {
                let n1 = 0 $(+ $num_p2 * 2 + $num_p1)?;
                let n2 = 0 $(+ $num_s)?;
                if n1 == 0 && n2 == 0 { return }

                let q = self.update_v().matmul(&self.si_nvar_t);
                self.q_var.matrix = self.update_c() + q;
                if !self.q_var.factorize() {
                    self.reset();
                    return;
                }

                let q_uxt = self.q_var.solve_mat_generic(&self.ux_t);
                let q_uut = self.q_var.solve_mat_generic(&self.uu_t);
                let q_unt = self.q_var.solve_mat_generic(&self.un_t);

                self.a = self.a0 - (self.z2gx.matmul(&self.ux.matmul::<{ $num_x * $num_x }, _, $num_x>(&q_uxt)));
                self.b = self.b0 - (self.z2gx.matmul(&self.ux.matmul::<{ $num_x * $num_u }, _, $num_u>(&q_uut)));
                self.c = self.c0 - (self.z2gx.matmul(&self.ux.matmul::<{ $num_x * $num_n * 2 }, _, { $num_n * 2 }>(&q_unt)));

                self.d = self.d0 - self.uo.matmul(&q_uxt);
                self.e = self.e0 - self.uo.matmul(&q_uut);
                self.f = self.f0 - self.uo.matmul(&q_unt);

                self.g = self.g0 - self.un.matmul(&q_uxt);
                self.h = self.h0 - self.un.matmul(&q_uut);
                self.k = self.k0 - self.un.matmul(&q_unt);
            }

            #[inline(always)]
            pub fn process(&mut self) {
                if self.dirty {
                    self.refresh();
                    self.dirty = false;
                }
                self.solve();
                self.y = self.d.matmul(&self.x) + self.e.matmul(&self.u) + self.f.matmul(&self.i);
                self.x = self.a.matmul(&self.x) + self.b.matmul(&self.u) + self.c.matmul(&self.i);
            }

            #[inline(always)]
            pub fn solve2(&mut self) {
                let p = self.g.matmul(&self.x) + self.h.matmul(&self.u);
                let mut v0 = self.v;
                let mut v1 = v0.scalar_add(2.0 * 0.05);

                for iter in 0..MAX_ITER {
                    v0 = v1;
                    let (i_nl, j_nl) = $f(&v1);
                    let residual = p + self.k.matmul(&i_nl) - v1;

                    let jk = self.k.matmul(&j_nl) - Matrix::IDENTITY;
                    let mut lu = LUMatrix::<{ $num_n * 4 * $num_n }, { $num_n * 2 }>::INIT;
                    if !lu.factorize_from(&jk) {
                        self.reset();
                        self.failed += 1;
                        return;
                    }

                    let delta = lu.solve_mat_generic(&residual);
                    v1 = v0 - delta;

                    let converge = delta.data.iter().any(|d| d.abs() < 0.05);

                    if converge {
                        self.v = v1;
                        self.i = $f(&self.v).0;

                        println!("--- converged: {}x iter ---", iter + 1);
                        println!("delta: {delta:?}");
                        self.converged += 1;
                        return;
                    } else if iter + 1 == MAX_ITER {
                        println!("--- diverged ---");
                        println!("delta: {delta:?}");
                    }
                }
                self.i = $f(&self.v).0;
                self.diverged +=1;
            }

            #[inline(always)]
            pub fn solve(&mut self) {
                let p = self.g.matmul(&self.x) + self.h.matmul(&self.u);
                // self.v = self.v.scalar_add(0.05);

                for iter in 0..1 {
                    let (i_nl, j_nl) = $f(&self.v);
                    let residual = p + self.k.matmul(&i_nl) - self.v;
                    let jk = self.k.matmul(&j_nl) - Matrix::IDENTITY;

                    let mut lu = LUMatrix::<{ $num_n * 4 * $num_n }, { $num_n * 2 }>::INIT;
                    if !lu.factorize_from(&jk) {
                        self.reset();
                        self.failed += 1;
                        return;
                    }

                    let delta = lu.solve_mat_generic(&residual);
                    self.v = self.v - delta;

                    // let delta_norm = delta.data.iter().all(|d| d.abs() < 1e-3);
                    // let residual_norm = residual.data.iter().all(|r| r.abs() < 1e-2);
                    let delta_norm = delta.data.iter().fold(1.0, |a, d| a * d * d);
                    let residual_norm = residual.data.iter().map(|r| r * r).sum::<f64>();
                    let converged = delta_norm < 1e-4 || residual_norm < 1e-3;

                    if converged {
                        self.converged += 1;
                        println!("--- converged: {}x iter ---", iter + 1);
                        println!("residual: {:?}", residual);
                        println!("delta: {:?}", delta);
                        self.i = $f(&self.v).0;

                        return;
                    } else if iter + 1 == 1 {
                        println!("--- diverged ---");
                        println!("residual: {:?}", residual);
                        println!("delta: {:?}", delta);
                        println!("delta_norm: {delta_norm}");
                    }
                }
                self.i = $f(&self.v).0;
                self.diverged +=1;
            }
        }
    };
}

// pub fn process<F>(&mut self, f: F)
// where
//     F: Fn(&Matrix<{ $num_n * 2 }, { $num_n * 2 }, 1>) -> (
//         Matrix<{ $num_n * 2 }, { $num_n * 2 }, 1>,
//         Matrix<{ $num_n * $num_n * 4 }, { $num_n * 2 }>,
//     ),
