use math::Sample;

// ================================================================
// Trait: WdfPort
// ================================================================

pub trait WdfPort {
    fn port_resistance(&self) -> Sample;
    fn reflected(&mut self) -> Sample;
    fn set_incident(&mut self, a_parent: Sample);
    fn update(&mut self);
    fn voltage(&self) -> Sample { 0.0 }
    fn current(&self) -> Sample { 0.0 }
}

// ================================================================
// Trait: ChildrenPorts
// ================================================================

// pub trait ChildrenPorts<const NP: usize> {
//     fn port_resistances(&self, r_ports: &mut VecF<NP>);
//     fn reflected_waves(&mut self, b: &mut VecF<NP>);
//     fn set_members_incident(&mut self, a_parent: &VecF<NP>);
//     fn update_members(&mut self);
// }

// ================================================================
// Macros
// ================================================================

// macro_rules! impl_tuple_macro {
//     ($macro:ident, $next:tt $(,)?) => {
//         $macro!{$next}
//     };
//     ($macro:ident, $next:tt, $($rest:tt),* $(,)?) => {
//         $macro!{$next, $($rest),*}
//         impl_tuple_macro!{$macro, $($rest),*}
//     };
// }

// macro_rules! impl_children_ports {
//     ($($name:ident),*) => {
//         impl<const NP: usize, $($name: WdfPort),*> ChildrenPorts<NP>
//         for ($($name,)*) {
//             #[inline(always)]
//             fn port_resistances(&self, r_ports: &mut VecF<NP>) {
//                 #[allow(non_snake_case)]
//                 let ($($name,)*) = self;
//                 let mut count = 0;

//                 ($({
//                     r_ports[count] = $name.port_resistance();
//                     count += 1;
//                 },)*);

//                 let _ = count;
//             }

//             #[inline(always)]
//             fn reflected_waves(&mut self, b: &mut VecF<NP>) {
//                 #[allow(non_snake_case)]
//                 let ($($name,)*) = self;
//                 let mut count = 0;

//                 ($({
//                     b[count] = $name.reflected();
//                     count += 1;
//                 },)*);

//                 let _ = count;
//             }

//             #[inline(always)]
//             fn set_members_incident(&mut self, a_parent: &VecF<NP>) {
//                 #[allow(non_snake_case)]
//                 let ($($name,)*) = self;
//                 let mut count = 0;

//                 ($({
//                     let a = a_parent[count];
//                     count += 1;
//                     $name.set_incident(a);
//                 },)*);

//                 let _ = count;
//             }

//             #[inline(always)]
//             fn update_members(&mut self) {
//                 #[allow(non_snake_case)]
//                 let ($($name,)*) = self;

//                 ($($name.update(),)*);
//             }
//         }
//     };
// }

// impl_tuple_macro!(
//     impl_children_ports,
//     A, B, C, D, E,
//     F, G, H, I, J,
//     K, L, M, N, O,
//     P, Q, R, S, T,
//     U, V, W, X, Y,
//     Z,
// );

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
        let mut sa = SeriesAdaptor::new(switch, pa);

        println!("{}", sa.reflected());
    }
}
