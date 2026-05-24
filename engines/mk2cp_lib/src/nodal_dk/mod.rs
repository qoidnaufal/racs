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
        c3: 22e-6            => (N002, N003), // bass_shift: can be 22e-6 or 15e6
        c4: 0.047e-6         => (N004, N009),
        c5: 0.1e-6           => (N004, N008),
        c6: 250e-12          => (N001, N006),
        c7: 750e-12          => (N001, N005),
        c_bright: 180e-12    => (N011, N013),
        c9: 22e-6            => (N015,),      // v1b cathode bypass: can be 22e-6 or 15e-6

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
        bass, update_bass: 250e3, 0.2     => (N008, N009),
        mid, update_mid: 10e3, 0.33       => (N009,)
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

#[inline(always)]
fn nl(v: &Matrix<4, 4, 1>) -> (Matrix<4, 4, 1>, Matrix<16, 4>) {
    let vg_1a = v[0];
    let vp_1a = v[1];
    let vg_1b = v[2];
    let vp_1b = v[3];
    let triode::SimdState {
        ig,
        ip,
        g_grid,
        g_plate,
        g_m,
    } = triode::calc_simd_2(
        triode::TriodeModel::Rsd1,
        triode::TriodeModel::Rsd1,
        [vp_1a, vp_1b],
        [vg_1a, vg_1b],
    );

    let current = math::mat!((4, 1) => ig[0], ip[0], ig[1], ip[1]);
    let jacobian = math::mat!((4, 4) =>
        g_grid[0],  0.0,        0.0,        0.0,
        g_m[0],     g_plate[0], 0.0,        0.0,
        0.0,        0.0,        g_grid[1],  0.0,
        0.0,        0.0,        g_m[1],     g_plate[1],
    );

    (current, jacobian)
}

create_state_space!(
    NODES, StateSpace,
    ResistorState, 8,
    ReactiveState, 14,
    InputState, 2,
    OutputState, 1,
    TriodeState, 2,
    nl,
    pot: PotentiometerState, 2, 2,
    switches: SwitchState, 3,
);

#[cfg(test)]
mod ndk {
    use super::*;

    fn sine_wave() -> [f64; 10] {
        let mut b = [0f64; 10];
        (0..10).for_each(|n| {
            let t = n as f64 / 48e3;
            b[n] = (2.0 * core::f64::consts::PI * 440.0 * t).sin();
        });
        b
    }

    #[test]
    fn abc() {
        let mut s = StateSpace::init(48e3, 1.0);
        s.potentiometers.update_vol(0.75);
        s.potentiometers.update_treble(0.8);
        s.potentiometers.update_bass(0.25);
        s.potentiometers.update_mid(0.33);
        s.dirty = true;

        // s.set_input(0, 0.6);
        s.set_input(1, crate::VE3);

        use math::vector::VecF;
        let mut output: VecF<10> = math::vecf!();
        let b = sine_wave();
        for i in 0..10 {
            s.set_input(i, b[i]);
            s.process();
            output[i] = s.y[0];
        }

        // s.process();
        // let output = s.y[0];
        // let expected = [95.98190427728676, 103.78892841703865, 99.98565214737357, 106.91644427643938, 103.29039563509276, 109.61788066980868, 106.18719274238101, 111.9383411690554, 108.72180398829732, 113.90313690131308];

        println!(" sine_wave: {:?}", b);
        println!("    output: {:?}", output);
        println!("  expected: [95.98190427728676, 103.78892841703865, 99.98565214737357, 106.91644427643938, 103.29039563509276, 109.61788066980868, 106.18719274238101, 111.9383411690554, 108.72180398829732, 113.90313690131308]");
        println!(" converged: {}", s.converged);
        println!("  diverged: {}", s.diverged);
        println!("    failed: {}", s.failed);
    }
}

    // let ig_1a = ig[0] - g_grid[0] * vg_1a;
    // let ip_1a = ip[0] - g_plate[0] * vp_1a - g_m[0] * vg_1a;
    // let ig_1b = ig[1] - g_grid[1] * vg_1b;
    // let ip_1b = ip[1] - g_plate[1] * vp_1b - g_m[1] * vg_1b;
    // let current = math::mat!((4, 1) => ig_1a, ip_1a, ig_1b, ip_1b);
