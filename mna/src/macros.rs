#[macro_export]
macro_rules! build_resistor {
    (
        $nodes:ident, $elem:ident, $count:literal {
            $($field:ident: $val:literal => ($($n1:ident)?, $($n2:ident)?)),* $(,)?
        }
    ) => {{
        $($(const _: () = debug_assert!($n1 < $nodes);)?)*
        $($(const _: () = debug_assert!($n2 < $nodes);)?)*
        let mut nr: Matrix<{ $count * $nodes }, $count, $nodes> = Matrix::ZERO;
        let mut i = 0;
        $(
            $(nr.data[i * $nodes + $n1] = 1.0;)?
            $(nr.data[i * $nodes + $n2] = -1.0;)?
            i += 1;
        )*

        let mut gr: Matrix<{ $count * $count }, $count> = Matrix::ZERO;
        let mut j = 0;
        $(
            gr.data[j * $count + j] = 1.0 / $val;
            j += 1;
        )*

        nr.const_transpose()
            .const_matmul::<{ $count * $nodes }, _, $count>(&gr)
            .const_matmul::<{ $nodes * $nodes }, _, $nodes>(&nr)
            .expand()
    }};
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
    ) => {
        pub struct $name {
            $(pub $field_c: f64,)*
            $($(pub $field_l: f64,)*)?
        }

        impl $name {
            pub const INIT: Self = Self {
                $($field_c: 0.0,)*
                $($($field_l: 0.0,)*)?
            };

            pub const Z: Matrix<
                { ($num_c $(+ $num_l)?) * ($num_c $(+ $num_l)?) },
                { $num_c $(+ $num_l)? }
            > = {{
                let mut z = Matrix::IDENTITY;
                let mut i = $num_c;
                let n = $num_c $(+ $num_l)?;
                while i < n {
                    z.data[i * n + i] = -1.0;
                    i += 1;
                }
                z
            }};

            pub const NX: Matrix<{ ($num_c $(+ $num_l)?) * $nodes }, { $num_c $(+ $num_l)? }, $nodes> = {{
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
                nx
            }};

            pub const NX_T: Matrix<
                { ($num_c $(+ $num_l)?) * $nodes },
                $nodes,
                { $num_c $(+ $num_l)? },
            > = Self::NX.const_transpose();

            #[inline(always)]
            pub const fn diagonal(sample_rate: f64) -> Matrix<
                { ($num_c $(+ $num_l)?) * ($num_c $(+ $num_l)?) },
                { $num_c $(+ $num_l)? }
            > {
                let mut gx = Matrix::ZERO;
                let mut i = 0;
                let offset = $num_c $(+ $num_l)?;
                $(
                    gx.data[i * offset + i] = 2.0 * $val_c * sample_rate;
                    i += 1;
                )*
                $($(
                    gx.data[i * offset + i] = 1.0 / (2.0 * $val_l * sample_rate);
                    i += 1;
                )*)?
                gx
            }

            #[inline(always)]
            pub const fn state(sample_rate: f64) -> Matrix<{ $nodes * $nodes }, $nodes> {
                Self::NX_T
                    .const_matmul::<{ ($num_c $(+ $num_l)?) * $nodes }, _, { $num_c $(+ $num_l)? }>(&Self::diagonal(sample_rate))
                    .const_matmul::<{ $nodes * $nodes }, _, $nodes>(&Self::NX)
            }

            #[inline(always)]
            pub fn stamp_z_state<const ELEM: usize>(&self, b: &mut VecF<ELEM>) {
                $(
                    $(b[$nc1] += self.$field_c;)?
                    $(b[$nc2] -= self.$field_c;)?
                )*
                $($(
                    $(b[$nl1] -= self.$field_l;)?
                    $(b[$nl2] += self.$field_l;)?
                )*)?
            }

            #[inline(always)]
            pub fn update_z_state<const ELEM: usize>(&mut self, x: &VecF<ELEM>, sample_rate: f64) {
                $(
                    self.$field_c = 4.0 * $val_c * sample_rate * ($(x[$nc1])? $(- x[$nc2])?) - self.$field_c;
                )*
                $($(
                    self.$field_l += (1.0 / ($val_l * sample_rate)) * ($(x[$nl1])? $(- x[$nl2])?);
                )*)?
            }
        }
    };
}
