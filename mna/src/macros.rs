#[macro_export]
macro_rules! build_resistor {
    (
        $nodes:ident, $name:ident, $num_r:literal {
            $($field:ident: $val:expr => ($($n1:ident)?, $($n2:ident)?)),* $(,)?
        }
    ) => {
        pub struct $name;

        impl $name {
            pub const STATE: Matrix<{ $nodes * $nodes }, $nodes, $nodes> = {{
                $($(const _: () = debug_assert!($n1 < $nodes);)?)*
                $($(const _: () = debug_assert!($n2 < $nodes);)?)*
                let mut nr: Matrix<{ $num_r * $nodes }, $num_r, $nodes> = Matrix::ZERO;
                let mut i = 0;
                $(
                    $(nr.data[i * $nodes + $n1] = 1.0;)?
                    $(nr.data[i * $nodes + $n2] = -1.0;)?
                    i += 1;
                )*

                let mut gr: Matrix<{ $num_r * $num_r }, $num_r> = Matrix::ZERO;
                let mut j = 0;
                $(
                    gr.data[j * $num_r + j] = 1.0 / $val;
                    j += 1;
                )*

                nr.const_transpose()
                    .const_matmul::<{ $num_r * $nodes }, _, $num_r>(&gr)
                    .const_matmul::<{ $nodes * $nodes }, _, $nodes>(&nr)
            }};
        }
    };
    (
        $nodes:ident, $num_r:literal {
            $($field:ident: $val:expr => ($($n1:ident)?, $($n2:ident)?)),* $(,)?
        }
    ) => {{
        $($(const _: () = debug_assert!($n1 < $nodes);)?)*
        $($(const _: () = debug_assert!($n2 < $nodes);)?)*
        let mut nr: Matrix<{ $num_r * $nodes }, $num_r, $nodes> = Matrix::ZERO;
        let mut i = 0;
        $(
            $(nr.data[i * $nodes + $n1] = 1.0;)?
            $(nr.data[i * $nodes + $n2] = -1.0;)?
            i += 1;
        )*

        let mut gr: Matrix<{ $num_r * $num_r }, $num_r> = Matrix::ZERO;
        let mut j = 0;
        $(
            gr.data[j * $num_r + j] = 1.0 / $val;
            j += 1;
        )*

        nr.const_transpose()
            .const_matmul::<{ $num_r * $nodes }, _, $num_r>(&gr)
            .const_matmul::<{ $nodes * $nodes }, _, $nodes>(&nr)
            .expand()
    }};
}

#[macro_export]
macro_rules! build_reactive {
    (
        $nodes:expr, $name:ident,
        c: $num_c:literal { // capacitors
            $($field_c:ident: $val_c:expr => ($($nc1:expr)?, $($nc2:expr)?)),* $(,)?
        }
        $(l: $num_l:literal { // inductors
            $($field_l:ident: $val_l:expr => ($($nl1:expr)?, $($nl2:expr)?)),* $(,)?
        })?
        $(rl: $num_rl:literal { // folded resistor + inductor
            $($field_rl:ident: $val_r:expr, $val_l2:expr => ($($nrl1:expr)?, $($nrl2:expr)?)),* $(,)?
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

            pub const NX: Matrix<
                { ($num_c $(+ $num_l)? $(+ $num_rl)?) * $nodes },
                { $num_c $(+ $num_l)? $(+ $num_rl)? },
                $nodes
            > = {{
                $($(const _: () = debug_assert!($nc1 < $nodes);)?)*
                $($(const _: () = debug_assert!($nc2 < $nodes);)?)*
                $($($(const _: () = debug_assert!($nl1 < $nodes);)?)*)?
                $($($(const _: () = debug_assert!($nl2 < $nodes);)?)*)?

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

            pub const NX_T: Matrix<
                { ($num_c $(+ $num_l)? $(+ $num_rl)?) * $nodes },
                $nodes,
                { $num_c $(+ $num_l)? $(+ $num_rl)? },
            > = Self::NX.const_transpose();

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

            pub fn z2gx(
                diagonal: &Matrix<
                    { ($num_c $(+ $num_l)? $(+ $num_rl)?) * ($num_c $(+ $num_l)? $(+ $num_rl)?) },
                    { $num_c $(+ $num_l)? $(+ $num_rl)? }
                >
            ) -> Matrix<
                { ($num_c $(+ $num_l)? $(+ $num_rl)?) * ($num_c $(+ $num_l)? $(+ $num_rl)?) },
                { $num_c $(+ $num_l)? $(+ $num_rl)? }
            > {
                Self::Z.scalar_mul(2.0)
                    .matmul::<
                        { ($num_c $(+ $num_l)? $(+ $num_rl)?) * ($num_c $(+ $num_l)? $(+ $num_rl)?) },
                        _, _
                    >(diagonal)
            }

            #[inline(always)]
            pub const fn state(
                diagonal: &Matrix<
                    { ($num_c $(+ $num_l)? $(+ $num_rl)?) * ($num_c $(+ $num_l)? $(+ $num_rl)?) },
                    { $num_c $(+ $num_l)? $(+ $num_rl)? }
                >
            ) -> Matrix<{ $nodes * $nodes }, $nodes> {
                Self::NX_T
                    .const_matmul::<
                        { ($num_c $(+ $num_l)? $(+ $num_rl)?) * $nodes }, _,
                        { $num_c $(+ $num_l)? $(+ $num_rl)? }
                    >(diagonal)
                    .const_matmul::<{ $nodes * $nodes }, _, $nodes>(&Self::NX)
            }
        }
    };
}

#[macro_export]
macro_rules! build_input {
    (
        $nodes:ident, $num_u:ident, $name:ident {
            $(($($n1:expr)?, $($n2:expr)?)),* $(,)?
        }
    ) => {
        pub struct $name;
        impl $name {
            pub const INCIDENT: Matrix<{ $num_u * $nodes }, $num_u, $nodes> = {{
                $($(const _: () = debug_assert!($n1 < $nodes);)?)*
                $($(const _: () = debug_assert!($n2 < $nodes);)?)*

                let mut m = Matrix::ZERO;
                let mut i = 0;
                $(
                    $(m.data[i * $nodes + $n1] = 1.0;)?
                    $(m.data[i * $nodes + $n2] = -1.0;)?
                )*
                m
            }};

            pub const T_INCIDENT: Matrix<{ $num_u * $nodes }, $nodes, $num_u> =
                Self::INCIDENT.const_transpose();
        }
    }
}

#[macro_export]
macro_rules! build_opamp {
    (
        $nodes:ident, $name:ident, $count:literal {
            $($field:ident: $a_ol:literal, $r_out:literal => ($no:ident, $($np:ident)?, $($nn:ident)?)),* $(,)?
        }
    ) => {
        pub struct $name;
        impl $name {
            pub const U: Matrix<{ $count * $nodes }, $nodes, $count> = {{
                let mut m = Matrix::ZERO;
                let mut i = 0;
                $(
                    m.data[$no * $count + i] = 1.0;
                )*
                m
            }};

            pub const V: Matrix<{ $count * $nodes }, $count, $nodes> = {{
                let mut m = Matrix::ZERO;
                let mut i = 0;
                $(
                    m.data[i * $nodes + $no] = 1.0 / $a_ol;
                    $(m.data[i * $nodes + $np] = 1.0;)?
                    $(m.data[i * $nodes + $nn] = -1.0;)?
                    $(m.data[i * $nodes + $nn] = $r_out / $a_ol;)?
                )*
                m
            }};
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

            pub const T_INCIDENT: Matrix<{ $count * ($nodes + $count) }, $count, { $nodes + $count }> = {{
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

            $(
                #[inline(always)]
                pub fn $update_field(&mut self, active: bool) {
                    self.$field = active
                }
            )*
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
                $val2:expr, $scale2:expr => ($n_top:expr, $n_mid:expr, $($n_bot:expr)?)
            ),* $(,)?
        })?
        $(p1: $count1:literal {
            $(
                $field1:ident, $update1:ident:
                $val1:expr, $scale1:expr => ($n1:expr, $($n2:expr)?)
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
                { $nodes * (0 $(+ $count2 * 2)? $(+ $count1)?) },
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
                { $nodes * (0 $(+ $count2 * 2)? $(+ $count1)?) },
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

            pub const STATE: Matrix<{ $nodes * $nodes }, $nodes> = {{
                Self::T_INCIDENT
                    .const_matmul::<
                        { (0 $(+ $count2 * 2)? $(+ $count1)?) * $nodes },
                        _,
                        { 0 $(+ $count2 * 2)? $(+ $count1)? }
                    >(&Self::DIAGONAL)
                    .const_matmul::<{ $nodes * $nodes }, _, $nodes>(&Self::INCIDENT)
            }};

            $($(
                #[inline(always)]
                pub fn $update2(&mut self, scale: f64) {
                    self.$field2.0 = ($val2 * (1.0 - scale)).max(1e-3);
                    self.$field2.1 = ($val2 * scale).max(1e-3);
                }
            )*)?

            $($(
                #[inline(always)]
                pub fn $update1(&mut self, scale: f64) {
                    self.$field1 = ($val1 * scale).max(1e-3);
                }
            )*)?
        }
    };
}
