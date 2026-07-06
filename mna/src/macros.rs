#[macro_export]
macro_rules! build_nodes {
    ($($node:ident),* $(,)?) => {
        #[derive(Clone, Copy)]
        enum Nodes {
            $($node,)*
        }
        use Nodes::*;

        impl core::ops::Mul<usize> for Nodes {
            type Output = usize;

            fn mul(self, rhs: usize) -> Self::Output {
                self as usize * rhs
            }
        }

        impl core::ops::Add<usize> for Nodes {
            type Output = usize;

            fn add(self, rhs: usize) -> Self::Output {
                self as usize + rhs
            }
        }

        impl core::ops::Add<Nodes> for usize {
            type Output = Self;

            fn add(self, rhs: Nodes) -> Self::Output {
                self + rhs as usize
            }
        }
    };
}

#[macro_export]
macro_rules! build_resistor {
    (
        $elem:expr, $nodes:expr, {
            $($field:ident: $val:expr => ($n1:ident, $($n2:ident)?)),* $(,)?
        }
    ) => {{
        const _: () = debug_assert!($elem >= $nodes);
        $(const _: () = debug_assert!(($n1 as usize) < $nodes);)*
        $($(const _: () = debug_assert!(($n2 as usize) < $nodes);)?)*
        let mut m = Matrix::<{ $elem * $elem }, $elem, $elem>::ZERO;
        $(
            m.data[$n1 * $elem + $n1] += ($val as f64).recip();
            $(m.data[$n1 * $elem + $n2] -= ($val as f64).recip();)?
            $(m.data[$n2 * $elem + $n1] -= ($val as f64).recip();)?
            $(m.data[$n2 * $elem + $n2] += ($val as f64).recip();)?
        )*
        m
    }};
    (struct $name:ident, $state:ident, $nodes:expr, $elem:expr, $len:expr, {
        $($field:ident: $val:expr => ($n1:expr, $($n2:expr)?)),* $(,)?
    }) => {
        const _: () = debug_assert!($elem >= $nodes);
        $(const _: () = debug_assert!($n1 < $nodes);)*
        $($(const _: () = debug_assert!($n2 < $nodes);)?)*

        struct $name {
            $($field: f64,)*
        }

        impl $name {
            fn new() -> Self {
                Self {
                    $($field: 1.0 / $val,)*
                }
            }

            #[inline]
            fn stamp(&self, state: &mut $state<$nodes, $elem, $len>) {
                $(
                    state.a[$n1 * $elem + $n1] += self.$field;
                    $(
                        state.a[$n1 * $elem + $n2] -= self.$field;
                        state.a[$n2 * $elem + $n1] -= self.$field;
                        state.a[$n2 * $elem + $n2] += self.$field;
                    )?
                )*
            }
        }
    };
}

#[macro_export]
macro_rules! build_capacitors {
    ($name:ident, $state:ident, $nodes:expr, $elem:expr, $len:expr, {
        $($field:ident: $val:expr => ($n1:expr, $($n2:expr)?)),* $(,)?
    }) => {
        const _: () = debug_assert!($elem >= $nodes);
        $(const _: () = debug_assert!(($n1 as usize) < $nodes);)*
        $($(const _: () = debug_assert!(($n2 as usize) < $nodes);)?)*

        struct $name {
            $($field: (f64, f64),)*
        }

        impl $name {
            fn new(sample_rate: f64) -> Self {
                Self {
                    $($field: (
                        2.0 * $val * sample_rate,
                        0.0
                    ),)*
                }
            }

            fn update_sample_rate(&mut self, new: f64, old: f64) {
                $(self.$field.0 *= new/old;)*
            }

            #[inline]
            fn stamp(&self, state: &mut $state<$nodes, $elem, $len>) {
                $(
                    state.a[$n1 * $elem + $n1] += self.$field.0;
                    $(
                        state.a[$n1 * $elem + $n2] -= self.$field.0;
                        state.a[$n2 * $elem + $n1] -= self.$field.0;
                        state.a[$n2 * $elem + $n2] += self.$field.0;
                    )?
                )*
            }

            #[inline]
            fn stamp_z_state(&self, state: &mut $state<$nodes, $elem, $len>) {
                $(
                    state.b[$n1 as usize] += self.$field.1;
                    $(state.b[$n2 as usize] -= self.$field.1;)?
                )*
            }

            #[inline]
            fn update_z_state(&mut self, state: &$state<$nodes, $elem, $len>) {
                $(self.$field.1 = 2.0 * self.$field.0 * (state.x[$n1 as usize] $(- state.x[$n2 as usize])?) - self.$field.1;)*
            }
        }
    };
}

#[macro_export]
macro_rules! build_capacitors2 {
    ($name:ident, $state:ident, $elem:expr, $nodes:expr, $switches:expr, $num_nl:expr, {
        $($field:ident: $val:expr => ($n1:expr, $($n2:expr)?)),* $(,)?
    }) => {
        const _: () = debug_assert!($elem >= $nodes);
        $(const _: () = debug_assert!(($n1 as usize) < $nodes);)*
        $($(const _: () = debug_assert!(($n2 as usize) < $nodes);)?)*

        struct $name {
            $($field: (f64, f64),)*
        }

        impl $name {
            fn new(sample_rate: f64) -> Self {
                Self {
                    $($field: (
                        2.0 * $val * sample_rate,
                        0.0
                    ),)*
                }
            }

            fn update_sample_rate(&mut self, new: f64, old: f64) {
                $(self.$field.0 *= new/old;)*
            }

            #[inline]
            fn stamp(&self, state: &mut $state<$elem, $nodes, $switches, $num_nl>) {
                $(
                    state.a[$n1 * $elem + $n1] += self.$field.0;
                    $(
                        state.a[$n1 * $elem + $n2] -= self.$field.0;
                        state.a[$n2 * $elem + $n1] -= self.$field.0;
                        state.a[$n2 * $elem + $n2] += self.$field.0;
                    )?
                )*
            }

            #[inline]
            fn stamp_z_state(&self, state: &mut $state<$elem, $nodes, $switches, $num_nl>) {
                $(
                    state.b[$n1 as usize] += self.$field.1;
                    $(state.b[$n2 as usize] -= self.$field.1;)?
                )*
            }

            #[inline]
            fn update_z_state(&mut self, state: &$state<$elem, $nodes, $switches, $num_nl>) {
                $(self.$field.1 = 2.0 * self.$field.0 * (state.x[$n1 as usize] $(- state.x[$n2 as usize])?) - self.$field.1;)*
            }
        }
    };
}

#[macro_export]
macro_rules! build_inductors {
    ($name:ident, $state:ident, $nodes:expr, $elem:expr, $len:expr, {
        $($field:ident: $val:expr => ($n1:expr, $($n2:expr)?)),* $(,)?
    }) => {
        const _: () = debug_assert!($elem >= $nodes);
        $(const _: () = debug_assert!($n1 < $nodes);)*
        $($(const _: () = debug_assert!($n2 < $nodes);)?)*

        struct $name {
            $($field: (f64, f64),)*
        }

        impl $name {
            fn new(sample_rate: f64) -> Self {
                Self {
                    $($field: (
                        1.0 / (2.0 * $val * sample_rate),
                        0.0
                    ),)*
                }
            }

            fn update_sample_rate(&mut self, new: f64, old: f64) {
                $(self.$field.0 *= old/new;)*
            }

            #[inline]
            fn stamp(&self, state: &mut $state<$nodes, $elem, $len>) {
                $(
                    state.a[$n1 * $elem + $n1] += self.$field.0;
                    $(
                        state.a[$n1 * $elem + $n2] -= self.$field.0;
                        state.a[$n2 * $elem + $n1] -= self.$field.0;
                        state.a[$n2 * $elem + $n2] += self.$field.0;
                    )?
                )*
            }

            #[inline]
            fn stamp_z_state(&self, state: &mut $state<$nodes, $elem, $len>) {
                $(
                    state.b[$n1] -= self.$field.1;
                    $(state.b[$n2] += self.$field.1;)?
                )*
            }

            #[inline]
            fn update_z_state(&mut self, state: &$state<$nodes, $elem, $len>) {
                $(self.$field.1 += 2.0 * self.$field.0 * (state.x[$n1] $(- state.x[$n2])?);)*
            }
        }
    };
}
