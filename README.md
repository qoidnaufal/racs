# RACS
Real Audio Circuit Simulation. This is a workspace which holds several different crates linked together to create guitar plugins.
The main idea is to be able to model real analog circuit using Modified Nodal Analysis (MNA).

### Core Crates
- [`Engines`](./engines) is where the core design of the analog instruments, whether it's an amp, or pedal.
- [`Pugins`](./plugins) is where the plugins are, based on the design from the [`Engines`](./engines).
- [`Mna`](./mna) is the implementation of Modified Nodal Analysis. You can find a decent explanation [`here`](https://lpsa.swarthmore.edu/Systems/Electrical/mna/MNA2.html)
- [`Math`](./math) is where the types necessary for linear algebra defined. Also some additional SIMD implementation (currently only Neon since i only own a macbook).
