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

#[cfg(test)]
mod wdf_test {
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
