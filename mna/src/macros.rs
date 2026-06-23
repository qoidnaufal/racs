#[macro_export]
macro_rules! build_resistor {
    (
        $nodes:ident, $name:ident {
            $($field:ident: $val:expr => ($n1:ident, $($n2:ident)?)),* $(,)?
        }
    ) => {
        pub struct $name;

        impl $name {
            pub const STATE: Matrix<{ $nodes * $nodes }, $nodes, $nodes> = {{
                $(const _: () = debug_assert!($n1 < $nodes);)*
                $($(const _: () = debug_assert!($n2 < $nodes);)?)*
                let mut m = Matrix::ZERO;
                $(
                    m.data[$n1 * $nodes + $n1] += ($val as f64).recip();
                    $(m.data[$n1 * $nodes + $n2] -= ($val as f64).recip();)?
                    $(m.data[$n2 * $nodes + $n1] -= ($val as f64).recip();)?
                    $(m.data[$n2 * $nodes + $n2] += ($val as f64).recip();)?
                )*
                m
            }};
        }
    };
    (
        $nodes:expr, {
            $($field:ident: $val:expr => ($n1:ident, $($n2:ident)?)),* $(,)?
        }
    ) => {{
        $(const _: () = debug_assert!($n1 < $nodes);)*
        $($(const _: () = debug_assert!($n2 < $nodes);)?)*
        let mut m = Matrix::ZERO;
        $(
            m.data[$n1 * $nodes + $n1] += ($val as f64).recip();
            $(m.data[$n1 * $nodes + $n2] -= ($val as f64).recip();)?
            $(m.data[$n2 * $nodes + $n1] -= ($val as f64).recip();)?
            $(m.data[$n2 * $nodes + $n2] += ($val as f64).recip();)?
        )*
        m
    }};
    (
        $elem:expr, $nodes:expr, {
            $($field:ident: $val:expr => ($n1:ident, $($n2:ident)?)),* $(,)?
        }
    ) => {{
        const _: () = debug_assert!($elem >= $nodes);
        $(const _: () = debug_assert!($n1 < $nodes);)*
        $($(const _: () = debug_assert!($n2 < $nodes);)?)*
        let mut m = Matrix::ZERO;
        $(
            m.data[$n1 * $elem + $n1] += ($val as f64).recip();
            $(m.data[$n1 * $elem + $n2] -= ($val as f64).recip();)?
            $(m.data[$n2 * $elem + $n1] -= ($val as f64).recip();)?
            $(m.data[$n2 * $elem + $n2] += ($val as f64).recip();)?
        )*
        m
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
