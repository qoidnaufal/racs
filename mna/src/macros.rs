#[macro_export]
macro_rules! build_linear {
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
}

#[macro_export]
macro_rules! build_reactive {
    (
        $nodes:expr, $name:ident,
        c: $num_c:literal {
            $($field_c:ident: $val_c:expr => ($($nc1:expr)?, $($nc2:expr)?)),* $(,)?
        }
        $(l: $num_l:literal {
            $($field_l:ident: $val_l:expr => ($($nl1:expr)?, $($nl2:expr)?)),* $(,)?
        })?
        $(rl: $num_rl:literal {
            $($field_rl:ident: $val_r:expr, $val_l2:expr => ($($nrl1:expr)?, $($nrl2:expr)?)),* $(,)?
        })?
    ) => {
        // pub struct $name {
        //     z_state: VecF<{ $num_c $(+ $num_l)? $(+ $num_rl)? }>,
        //     $(pub $field_c: f64,)*
        //     $($(pub $field_l: f64,)*)?
        //     $($(pub $field_rl: f64,)*)?
        // }

        pub struct $name;

        impl $name {
            // pub const INIT: Self = Self {
            //     z_state: VecF::ZERO,
            //     $($field_c: 0.0,)*
            //     $($($field_l: 0.0,)*)?
            //     $($($field_rl: 0.0,)*)?
            // };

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
                        { ($num_c $(+ $num_l)? $(+ $num_rl)?) * $nodes }
                        , _,
                        { $num_c $(+ $num_l)? $(+ $num_rl)? }
                    >(diagonal)
                    .const_matmul::<{ $nodes * $nodes }, _, $nodes>(&Self::NX)
            }

            // #[inline(always)]
            // pub fn stamp_z_state(&self, p: &mut VecF<$nodes>) {
            //     $(
            //         $(p[$nc1] += self.$field_c;)?
            //         $(p[$nc2] -= self.$field_c;)?
            //     )*
            //     $($(
            //         $(p[$nl1] -= self.$field_l;)?
            //         $(p[$nl2] += self.$field_l;)?
            //     )*)?
            //     $($(
            //         $(p[$nrl1] -= self.$field_rl;)?
            //         $(p[$nrl2] += self.$field_rl;)?
            //     )*)?
            // }

            // #[inline(always)]
            // pub fn update_z_state(&mut self, x: &VecF<$nodes>, sample_rate: f64) {
            //     $(
            //         self.$field_c = 2.0 * (2.0 * $val_c * sample_rate) * ($(x[$nc1])? $(- x[$nc2])?) - self.$field_c;
            //     )*
            //     $($(
            //         self.$field_l += (2.0 / (2.0 * $val_l * sample_rate)) * ($(x[$nl1])? $(- x[$nl2])?);
            //     )*)?
            //     $($(
            //         self.$field_rl += (2.0 / (2.0 * $val_l2 * sample_rate + $val_r)) * ($(x[$nrl1])? $(- x[$nrl2])?);
            //     )*)?
            // }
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
            pub const NU: Matrix<{ $num_u * $nodes }, $num_u, $nodes> = {{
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

            pub const NU_T: Matrix<{ $num_u * $nodes }, $nodes, $num_u> = Self::NU.const_transpose();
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
macro_rules! build_switch {
    (
        $nodes:ident, $name:ident, $count:literal {
            $($field:ident: $closed:literal => ($($n1:ident)?, $($n2:ident)?)),* $(,)?
        }
    ) => {
        pub struct $name {
            $(pub $field: bool,)*
        }

        impl $name {
            pub const U: Matrix<{ $count * ($nodes + $count) }, { $nodes + $count }, $count> = {{
                let mut m = Matrix::ZERO;
                let mut i = 0;
                $(
                    $(m.data[$n1 * $count + i] = 1.0;)?
                    $(m.data[$n2 * $count + i] = -1.0;)?
                )*
                m
            }};

            pub const V: Matrix<{ $count * ($nodes + $count) }, $count, { $nodes + $count }> = {{
                let mut m = Matrix::ZERO;
                let mut i = 0;
                let offset = $count + $nodes;
                $(
                    $(m.data[i * offset + $n1] = $closed as u8 as f64;)?
                    $(m.data[i * offset + $n2] = -($closed as u8 as f64);)?
                    $m.data[i * offset + $nodes + i] = 1.0 - ($closed as u8 as f64);
                )*
                m
            }};
        }
    };
}

#[macro_export]
macro_rules! build_resistor {
    (
        $nodes:ident, $name:ident,
        $num_r:literal {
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
