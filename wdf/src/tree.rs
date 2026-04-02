// ================================================================
// Trait
// ================================================================

pub trait WdfPort {
    fn port_resistance(&self) -> f64;
    fn reflected(&mut self) -> f64;
    fn set_incident(&mut self, a_parent: f64);
    fn update(&mut self);
    fn voltage(&self) -> f64 { 0.0 }
    fn current(&self) -> f64 { 0.0 }
}

// ================================================================
// Generic Port
// ================================================================

pub struct Port<R, C> {
    pub root: R,
    pub child: C,
}

impl<R, C> Port<R, C>
where
    R: WdfPort,
    C: WdfPort,
{
    pub const fn new(root: R, child: C) -> Self {
        Self {
            root,
            child,
        }
    }
}

impl<R: WdfPort, C: WdfPort> WdfPort for Port<R, C> {
    #[inline(always)]
    fn port_resistance(&self) -> f64 {
        todo!()
    }

    #[inline(always)]
    fn reflected(&mut self) -> f64 {
        todo!()
    }

    #[inline(always)]
    fn set_incident(&mut self, _a_parent: f64) {
        todo!()
    }

    #[inline(always)]
    fn update(&mut self) {
        todo!()
    }

    #[inline(always)]
    fn voltage(&self) -> f64 {
        todo!()
    }

    #[inline(always)]
    fn current(&self) -> f64 {
        todo!()
    }
}

// ================================================================
// Macros
// ================================================================

use math::vector::VecF;

pub trait RTypeMembers<const NP: usize, const LEN: usize> {
    fn port_resistances(&self) -> VecF<NP>;
    fn reflected_waves(&mut self) -> VecF<NP>;
    fn set_members_incident(&mut self, a_parent: &VecF<NP>);
    fn update_members(&mut self, r_ports: &mut VecF<NP>);
}

macro_rules! impl_tuple_macro {
    ($macro:ident, $next:tt $(,)?) => {
        $macro!{$next}
    };
    ($macro:ident, $next:tt, $($rest:tt),* $(,)?) => {
        $macro!{$next, $($rest),*}
        impl_tuple_macro!{$macro, $($rest),*}
    };
}

macro_rules! impl_r_type_children {
    ($($name:ident),*) => {
        impl<const NP: usize, const LEN: usize, $($name: WdfPort),*> RTypeMembers<NP, LEN>
        for ($($name,)*) {
            fn port_resistances(&self) -> VecF<NP> {
                #[allow(non_snake_case, clippy::too_many_arguments)]
                #[inline(always)]
                fn for_each<$($name: WdfPort),*>(
                    $($name: &$name,)*
                    mut f: impl FnMut(&dyn WdfPort)
                ) {
                    ($(f($name),)*);
                }

                let mut r_ports = VecF::ZERO;

                #[allow(non_snake_case)]
                let ($($name,)*) = self;
                let mut count = 0;

                for_each($($name,)* |port| {
                    r_ports[count] = port.port_resistance();
                    count += 1;
                });

                r_ports
            }

            fn reflected_waves(&mut self) -> VecF<NP> {
                #[allow(non_snake_case, clippy::too_many_arguments)]
                #[inline(always)]
                fn for_each<$($name: WdfPort),*>(
                    $($name: &mut $name,)*
                    mut f: impl FnMut(&mut dyn WdfPort)
                ) {
                    ($(f($name),)*);
                }

                let mut b = VecF::ZERO;

                #[allow(non_snake_case)]
                let ($($name,)*) = self;
                let mut count = 0;

                for_each($($name,)* |port| {
                    b[count] = port.reflected();
                    count += 1;
                });

                b
            }

            fn set_members_incident(&mut self, a_parent: &VecF<NP>) {
                #[allow(non_snake_case, clippy::too_many_arguments)]
                #[inline(always)]
                fn for_each<$($name: WdfPort),*>(
                    $($name: &mut $name,)*
                    mut f: impl FnMut(&mut dyn WdfPort)
                ) {
                    ($(f($name),)*);
                }

                #[allow(non_snake_case)]
                let ($($name,)*) = self;
                let mut count = 0;

                for_each($($name,)* |port| {
                    let a = a_parent[count];
                    port.set_incident(a);
                    count += 1;
                });
            }

            fn update_members(&mut self, r_ports: &mut VecF<NP>) {
                #[allow(non_snake_case, clippy::too_many_arguments)]
                #[inline(always)]
                fn for_each<$($name: WdfPort),*>(
                    $($name: &mut $name,)*
                    mut f: impl FnMut(&mut dyn WdfPort)
                ) {
                    ($(f($name),)*);
                }

                #[allow(non_snake_case)]
                let ($($name,)*) = self;
                let mut count = 0;

                for_each($($name,)* |port| {
                    port.update();
                    r_ports[count] = port.port_resistance();
                    count += 1;
                });
            }
        }
    };
}

impl_tuple_macro!(
    impl_r_type_children,
    A, B, C, D, E,
    F, G, H, I, J,
    K, L, M, N, O,
    P, Q, R, S, T,
    U, V, W, X, Y,
    Z,
);

pub fn abc() {
    use crate::adaptor::*;
    use crate::linear_elements::*;

    let c1 = Capacitor::new(0.047e-6, 48e3);
    let r1 = Resistor::new(15e3);
    let pa = ParallelAdaptor::new(c1, r1);

    let c2 = Capacitor::new(1e6, 48e3);
    let switch = SelectorSwitch::new(c2, 1.0, 1e9, true);
    let sa = SeriesAdaptor::new(switch, pa);

    let root = Resistor::new(1e6);
    let mut port = Port::new(root, sa);
    let b = port.reflected();
    port.set_incident(b);
}
