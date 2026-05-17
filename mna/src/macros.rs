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

        let mut g: Matrix<{ $count * $count }, $count> = Matrix::ZERO;
        let mut j = 0;
        $(
            g.data[j * $count + j] = 1.0 / $val;
            j += 1;
        )*

        nr.const_transpose()
            .const_matmul::<{ $count * $nodes }, _, $count>(&g)
            .const_matmul::<{ $nodes * $nodes }, _, $nodes>(&nr)
            .expand()
    }};
}

#[macro_export]
macro_rules! build_reactive {
    (
        $nodes:ident, $elem:ident, $name:ident, $num_c:literal {
            $($field_c:ident: $val_c:literal => ($($nc1:ident)?, $($nc2:ident)?)),* $(,)?
        }
    ) => {
        pub struct $name {
            $($field_c: f64)*
        }

        impl $name {
            pub const INCIDENT: Matrix<{ $num_c * $nodes }, $num_c, $nodes> = {{
                $($(const _: () = debug_assert!($nc1 < $nodes);)?)*
                $($(const _: () = debug_assert!($nc2 < $nodes);)?)*

                let mut nc: Matrix<{ $num_c * $nodes }, $num_c, $nodes> = Matrix::ZERO;
                let mut i = 0;
                $(
                    $(nc.data[i * $nodes + $nc1] = 1.0;)?
                    $(nc.data[i * $nodes + $nc2] = -1.0;)?
                    i += 1;
                )*
                nc
            }};

            pub const T_INCIDENT: Matrix<{ $num_c * $nodes }, $nodes, $num_c> = Self::INCIDENT.const_transpose();

            #[inline(always)]
            pub const fn diagonal(sample_rate: f64) -> Matrix<{ $num_c * $num_c }, $num_c> {
                let mut gc: Matrix<{ $num_c * $num_c }, $num_c> = Matrix::ZERO;
                let mut j = 0;
                $(
                    gc.data[j * $num_c + j] = 2.0 * $val * sample_rate;
                    j += 1;
                )*
                gc
            }

            #[inline(always)]
            pub const fn state(sample_rate: f64) -> Matrix<{ $elem * $elem }, $elem> {
                Self::T_INCIDENT
                    .const_matmul::<{ $num_c * $nodes }, _, $num_c>(&Self::diagonal(sample_rate))
                    .const_matmul::<{ $nodes * $nodes }, _, $nodes>(&Self::INCIDENT)
                    .expand()
            }

            #[inline(always)]
            pub fn stamp_z_state(&self, b: &mut VecF<$elem>) {
                $(
                    $(b[$nc1] += self.$field;)?
                    $(b[$nc2] -= self.$field;)?
                )*
            }

            #[inline(always)]
            pub fn update_z_state(&mut self, x: &VecF<$elem>, sample_rate: f64) {
                $(
                    self.$field = 2.0 * $val * sample_rate * ($(x[$nc1])? $(- x[$nc2])?) - self.$field;
                )*
            }
        }
    };
}
