#[macro_export]
macro_rules! create_circuit {
    (
        $name:ident, $nodes:expr, $vs:expr, $sample_rate:expr,
        $(
            r: $rty:ty, $num_r:expr, {
                $(($rval:literal, ($($rn1:expr)?, $($rn2:expr)?))),* $(,)?
            }
        )?
        $(
            p1: $p1ty:ty, $num_p1:expr, {
                $(($pfield:ident: $p1val:literal, $p1scale:literal, ($p1n1:expr, $($p1n2:expr)?))),* $(,)?
            }
        )?
        $(
            x: $num_x:expr, {
                $(($xfield:ident: $xty:ty, $sign:literal, ($xval:literal, $($xval2:literal)?), ($($xn1:expr)?, $($xn2:expr)?))),* $(,)?
            }
        )?
    ) => {
        #[derive(Debug)]
        pub struct $name {
            // $($(pub $xfield: $xty,)*)?
        }

        impl $name {
            // pub const INIT: Self = {{
            //     Self {
            //         $($($xfield: <$xty>::new($xval $(,$xval2)?),)*)?
            //     }
            // }};
            pub const INIT: Self = {{
            }};
        }
    };
}

// #[cfg(test)]
// mod circuit {
//     use math::matrix::Matrix;
//     use math::lu::LUMatrix;
//     use components::linear::*;

//     create_circuit!(
//         Stage1, 8, 2, 48e3,
//         r: Resistor, 2, {
//             (10e6, (1, 2)),
//             (100e3, (0, 5))
//         }
//         p1: Potentiometer1, 2, {
//             (bass: 250e3, 0.7, (4, 6)),
//         }
//         x: 4, {
//             (c1: Capacitor, 1.0, (750e-12,), (0, 1)),
//             (rl1: RInductor, -1.0, (1.5e3, 1.0), (2, 3)),
//         }
//     );

//     #[test]
//     fn create_circuit() {
//         let a = Stage1::INIT;
//         println!("{a:?}");
//     }
// }
