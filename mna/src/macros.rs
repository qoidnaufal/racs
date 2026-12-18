#[macro_export]
macro_rules! build_nodes {
    ($name:ident { $($node:ident),* $(,)? }) => {
        #[derive(Clone, Copy)]
        enum $name {
            $($node,)*
        }
        use $name::*;

        impl $name {
            const NODE_COUNT: usize = {{
                let mut n = 0;
                $(
                    let _ = $node;
                    n += 1;
                )*
                n
            }};
        }

        impl core::ops::Mul<usize> for $name {
            type Output = usize;

            fn mul(self, rhs: usize) -> Self::Output {
                self as usize * rhs
            }
        }

        impl core::ops::Add<usize> for $name {
            type Output = usize;

            fn add(self, rhs: usize) -> Self::Output {
                self as usize + rhs
            }
        }

        impl core::ops::Add<$name> for usize {
            type Output = Self;

            fn add(self, rhs: $name) -> Self::Output {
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
        $($(const _: () = debug_assert!($n1 as usize != $n2 as usize);)?)*
        let mut m = Matrix::<{ $elem * $elem }, $elem, $elem>::ZERO;
        $(
            m.data[$n1 * $elem + $n1] += ($val as f64).recip();
            $(m.data[$n1 * $elem + $n2] -= ($val as f64).recip();)?
            $(m.data[$n2 * $elem + $n1] -= ($val as f64).recip();)?
            $(m.data[$n2 * $elem + $n2] += ($val as f64).recip();)?
        )*
        m
    }};
    (
        $stride:expr, $nodes:expr, $state:ident, {
            $($field:ident: $val:expr => ($n1:ident, $($n2:ident)?)),* $(,)?
        }
    ) => {{
        const _: () = debug_assert!($stride >= $nodes);
        $(const _: () = debug_assert!(($n1 as usize) < $nodes);)*
        $($(const _: () = debug_assert!(($n2 as usize) < $nodes);)?)*
        $($(const _: () = debug_assert!($n1 as usize != $n2 as usize);)?)*
        $(
            let g = 1.0 / ($val as f64);
            $state.constant_state[$n1 * $stride + $n1] += g;
            $($state.constant_state[$n1 * $stride + $n2] -= g;)?
            $($state.constant_state[$n2 * $stride + $n1] -= g;)?
            $($state.constant_state[$n2 * $stride + $n2] += g;)?
        )*
    }};
    (struct $name:ident, $state:ident, $nodes:expr, $elem:expr, $len:expr, {
        $($field:ident: $val:expr => ($n1:expr, $($n2:expr)?)),* $(,)?
    }) => {
        const _: () = debug_assert!($elem >= $nodes);
        $(const _: () = debug_assert!($n1 < $nodes);)*
        $($(const _: () = debug_assert!($n2 < $nodes);)?)*
        $($(const _: () = debug_assert!($n1 as usize != $n2 as usize);)?)*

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

#[macro_export]
/// Capacitor name, Mna State, stride, nodes
macro_rules! build_capacitors2 {
    (
        $(#[doc = $doc:literal])?
        $name:ident, $state:ty, $stride:expr, $nodes:expr, {
            $(
                $(#[doc = $field_doc:literal])?
                $field:ident: $val:expr => ($n1:expr, $($n2:expr)?)
            ),* $(,)?
        }
    ) => {
        const _: () = debug_assert!($stride >= $nodes);
        $(const _: () = debug_assert!(($n1 as usize) < $nodes);)*
        $($(const _: () = debug_assert!(($n2 as usize) < $nodes);)?)*
        $($(const _: () = debug_assert!($n1 as usize != $n2 as usize);)?)*

        $(#[doc = $doc])?
        struct $name {
            $(
                $(#[doc = $field_doc])?
                $field: (f64, f64),
            )*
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

            fn update_sample_rate(&mut self, new: f64, old: f64, state: &mut $state) {
                let scale = new/old;
                $(
                    let new_g = self.$field.0 * scale;
                    let delta = new_g - self.$field.0;
                    self.$field.0 = new_g;

                    state.constant_state[$n1 * $stride + $n1] += delta;
                    $(
                        state.constant_state[$n1 * $stride + $n2] -= delta;
                        state.constant_state[$n2 * $stride + $n1] -= delta;
                        state.constant_state[$n2 * $stride + $n2] += delta;
                    )?
                    // i += 1;
                )*
            }

            #[inline]
            fn stamp(&self, state: &mut $state) {
                $(
                    state.constant_state[$n1 * $stride + $n1] += self.$field.0;
                    $(
                        state.constant_state[$n1 * $stride + $n2] -= self.$field.0;
                        state.constant_state[$n2 * $stride + $n1] -= self.$field.0;
                        state.constant_state[$n2 * $stride + $n2] += self.$field.0;
                    )?
                )*
            }

            #[inline]
            fn stamp_z_state(&self, state: &mut $state) {
                let rhs = state.rhs();
                $(
                    rhs[$n1 as usize] += self.$field.1;
                    $(rhs[$n2 as usize] -= self.$field.1;)?
                )*
            }

            #[inline]
            fn update_z_state(&mut self, state: &$state) {
                $(
                    self.$field.1 = 2.0 * self.$field.0
                    * (state.get_voltage($n1 as usize) $(- state.get_voltage($n2 as usize))?)
                    - self.$field.1;
                )*
            }
        }
    };
}

#[macro_export]
/// Capacitor name, Mna State, stride, nodes
macro_rules! build_inductors2 {
    (
        $(#[doc = $doc:literal])?
        $name:ident, $state:ty, $stride:expr, $nodes:expr, {
            $($field:ident: $val:expr => ($n1:expr, $($n2:expr)?)),* $(,)?
        }
    ) => {
        const _: () = debug_assert!($stride >= $nodes);
        $(const _: () = debug_assert!(($n1 as usize) < $nodes);)*
        $($(const _: () = debug_assert!(($n2 as usize) < $nodes);)?)*
        $($(const _: () = debug_assert!($n1 as usize != $n2 as usize);)?)*

        $(#[doc = $doc])?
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

            fn update_sample_rate(&mut self, new: f64, old: f64, state: &mut $state) {
                let scale = old/new;
                $(
                    let new_sample_rate = self.$field.0 * scale;
                    let delta = new_sample_rate - self.$field.0;
                    self.$field.0 = new_sample_rate;

                    state.constant_state[$n1 * $stride + $n1] += delta;
                    $(
                        state.constant_state[$n1 * $stride + $n2] -= delta;
                        state.constant_state[$n2 * $stride + $n1] -= delta;
                        state.constant_state[$n2 * $stride + $n2] += delta;
                    )?
                )*
            }

            #[inline]
            fn stamp(&self, state: &mut $state) {
                $(
                    state.constant_state[$n1 * $stride + $n1] += self.$field.0;
                    $(
                        state.constant_state[$n1 * $stride + $n2] -= self.$field.0;
                        state.constant_state[$n2 * $stride + $n1] -= self.$field.0;
                        state.constant_state[$n2 * $stride + $n2] += self.$field.0;
                    )?
                )*
            }

            #[inline]
            fn stamp_z_state(&self, state: &mut $state) {
                let rhs = state.rhs();
                $(
                    rhs[$n1 as usize] -= self.$field.1;
                    $(rhs[$n2 as usize] += self.$field.1;)?
                )*
            }

            #[inline]
            fn update_z_state(&mut self, state: &$state) {
                $(
                    self.$field.1 += 2.0 * self.$field.0
                    * (state.get_voltage($n1 as usize) $(- state.get_voltage($n2 as usize))?);
                )*
            }
        }
    };
}
