use nodal_dk::*;
use math::matrix::Matrix;
use math::lu::LUMatrix;
use components::triode;

const NODES: usize = 15;

const N003: usize = 0;
const N004: usize = 1;
const N005: usize = 2;
const N006: usize = 3;
const N007: usize = 4;
const N008: usize = 5;
const N009: usize = 6;
const N010: usize = 7;
const N011: usize = 8;

const N000: usize = 9;
const N001: usize = 10;
const N002: usize = 11;
const N013: usize = 12;
const N014: usize = 13;
const N015: usize = 14;

build_input!(NODES, InputState, 2 {
    (N000,), (N010,)
});

build_output!(NODES, OutputState, 1 {
    (N014, )
});

build_resistor!(
    NODES, ResistorState, 8 {
        r1: 1e6   => (N000,),
        r2: 1.5e3 => (N002,),
        r3: 15e3  => (N003,),
        r4: 150e3 => (N010, N001),
        r5: 100e3 => (N001, N004),
        r6: 10e6  => (N005, N006),
        r8: 100e3 => (N010, N014),
        r9: 1.5e3 => (N015,),
    }
);

build_reactive!(
    NODES, ReactiveState,
    c: 14 {
        c2: 0.47e-6          => (N002,),
        c3: 22e-6            => (N002, N003), // bass_shift -> 22e-6 / 15e6
        c4: 0.047e-6         => (N004, N009),
        c5: 0.1e-6           => (N004, N008),
        c6: 250e-12          => (N001, N006),
        c7: 750e-12          => (N001, N005),
        c9: 22e-6            => (N015,),      // v1b cathode bypass 22e-6 / 15e-6
        c_bright: 180e-12    => (N011, N013),

        v1a_cag: triode::CAG => (N001, N000),
        v1a_cak: triode::CAK => (N001, N002),
        v1a_cgk: triode::CGK => (N000, N002),
        v1b_cag: triode::CAG => (N014, N013),
        v1b_cak: triode::CAK => (N014, N015),
        v1b_cgk: triode::CGK => (N013, N015),
    }
);

build_potentiometer!(
    NODES, PotentiometerState,
    p2: 2 {
        vol, update_vol: 1e6, 0.7         => (N007, N013,),
        treble, update_treble: 250e3, 0.8 => (N006, N007, N008),
    }
    p1: 2 {
        bass, update_bass: 250e3, 0.2      => (N008, N009),
        mid, update_mid: 10e3, 0.33        => (N009,)
    }
);

build_switch!(
    NODES, SwitchState, 3 {
        bass_shift, toggle_bass_shift: false    => (N003,),
        treble_shift, toggle_treble_shift: true => (N005, N006),
        bright, toggle_bright: false            => (N007, N011),
    }
);

build_triode!(
    NODES, TriodeState, 2 {
        (N000, N001, N002),
        (N013, N014, N015),
    }
);

create_state_space!(
    NODES, StateSpace,
    ResistorState, 8,
    ReactiveState, 14,
    InputState, 2,
    OutputState, 1,
    TriodeState, 2,
    pot: PotentiometerState, 2, 2,
    switches: SwitchState, 3,
);

#[cfg(test)]
mod ndk {
    use super::*;

    // const ABC: StateSpace = StateSpace::init(48e3, 1.0);

    #[test]
    fn abc() {
        // println!("{ABC:#?}");
        // let mut s = StateSpace::init(48e3, 1.0);
    }
}
