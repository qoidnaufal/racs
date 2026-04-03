use math::vector::VecF;
use math::vecf;

// ================================================================
// Trait: WdfPort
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
// Trait: ChildrenPorts
// ================================================================

pub trait ChildrenPorts<const NP: usize> {
    fn port_resistances(&self, r_ports: &mut VecF<NP>);
    fn reflected_waves(&mut self, b: &mut VecF<NP>);
    fn set_members_incident(&mut self, a_parent: &VecF<NP>);
    fn update_members(&mut self);
}

// ================================================================
// Trait: WdfAdaptor
// ================================================================

pub trait WdfAdaptor<const NP: usize>: WdfPort {
    fn process_reflected(&self, bc: &VecF<NP>) -> f64;
}

// ================================================================
// Generic Port
// ================================================================

pub struct Port<const NP: usize, A, C> {
    pub adaptor: A,
    pub children: C,
    pub a: f64,
    pub b: f64,
    pub bc: VecF<NP>,
}

impl<const NP: usize, A, C> Port<NP, A, C>
where
    A: WdfAdaptor<NP>,
    C: ChildrenPorts<NP>,
{
    pub const fn new(adaptor: A, children: C) -> Self {
        Self {
            adaptor,
            children,
            a: 0.0,
            b: 0.0,
            bc: vecf!(),
        }
    }
}

impl<const NP: usize, A, C> WdfPort for Port<NP, A, C>
where
    A: WdfAdaptor<NP>,
    C: ChildrenPorts<NP>,
{
    #[inline(always)]
    fn port_resistance(&self) -> f64 {
        self.adaptor.port_resistance()
    }

    #[inline(always)]
    fn reflected(&mut self) -> f64 {
        self.children.reflected_waves(&mut self.bc);
        self.b = self.adaptor.process_reflected(&self.bc);
        self.b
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

macro_rules! impl_tuple_macro {
    ($macro:ident, $next:tt $(,)?) => {
        $macro!{$next}
    };
    ($macro:ident, $next:tt, $($rest:tt),* $(,)?) => {
        $macro!{$next, $($rest),*}
        impl_tuple_macro!{$macro, $($rest),*}
    };
}

macro_rules! impl_children_ports {
    ($($name:ident),*) => {
        impl<const NP: usize, $($name: WdfPort),*> ChildrenPorts<NP>
        for ($($name,)*) {
            #[inline(always)]
            fn port_resistances(&self, r_ports: &mut VecF<NP>) {
                #[allow(non_snake_case)]
                let ($($name,)*) = self;
                let mut count = 0;

                ($({
                    r_ports[count] = $name.port_resistance();
                    count += 1;
                },)*);

                let _ = count;
            }

            #[inline(always)]
            fn reflected_waves(&mut self, b: &mut VecF<NP>) {
                #[allow(non_snake_case)]
                let ($($name,)*) = self;
                let mut count = 0;

                ($({
                    b[count] = $name.reflected();
                    count += 1;
                },)*);

                let _ = count;
            }

            #[inline(always)]
            fn set_members_incident(&mut self, a_parent: &VecF<NP>) {
                #[allow(non_snake_case)]
                let ($($name,)*) = self;
                let mut count = 0;

                ($({
                    let a = a_parent[count];
                    count += 1;
                    $name.set_incident(a);
                },)*);

                let _ = count;
            }

            #[inline(always)]
            fn update_members(&mut self) {
                #[allow(non_snake_case)]
                let ($($name,)*) = self;

                ($($name.update(),)*);
            }
        }
    };
}

impl_tuple_macro!(
    impl_children_ports,
    A, B, C, D, E,
    F, G, H, I, J,
    K, L, M, N, O,
    P, Q, R, S, T,
    U, V, W, X, Y,
    Z,
);

#[cfg(test)]
mod mna_test {
    use super::*;

    #[test]
    pub fn abc() {
        use crate::adaptor::*;
        use crate::linear_elements::*;

        let c1 = Capacitor::new(0.047e-6, 48e3);
        let r1 = Resistor::new(15e3);
        let pa = ParallelAdaptor::new(c1, r1);

        let c2 = Capacitor::new(1e6, 48e3);
        let switch = SelectorSwitch::new(c2, 1.0, 1e9, true);
        // let sa = SeriesAdaptor::new(switch, pa);

        // let root = Resistor::new(1e6);
        // let mut port = Port::new(root, sa);
        // let b = port.reflected();
        // port.set_incident(b);

        let mut r = r_type::<2, 4>((switch, pa));
        assert!(r.port_resistance() == 0.0);
        r.update();
        assert!(r.port_resistance() != 0.0);
        println!("{}", r.port_resistance());
    }
}
