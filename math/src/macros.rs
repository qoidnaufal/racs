#[macro_export]
macro_rules! mat {
    () => {
        Matrix::ZERO
    };
    ($n:literal) => {
        Matrix::<{ $n * $n }, $n, $n>::ZERO
    };
    ($row:literal, $col:literal) => {
        Matrix::<{ $row * $col }, $row, $col>::ZERO
    };
    ($n:literal => $($val:literal),* $(,)?) => {
        Matrix::<{ $n * $n }, $n, $n> { data: [$($val as f64),*] }
    };
    ($n:literal => $arr:expr) => {
        Matrix::<{ $n * $n }, $n, $n> { data: $arr }
    };
    (($len:ident, $n:ident) => $arr:expr) => {
        Matrix::<$len, $n, $n> { data: $arr }
    }
}

#[macro_export]
macro_rules! create_vec {
    ($name:ident => [f64; $n:literal]) => {
        type $name = VecF<$n>;
    };
    ($name:ident => [usize; $n:literal]) => {
        type $name = VecU<$n>;
    };
}

#[macro_export]
macro_rules! vecf {
    () => {
        VecF { data: [0.0; _] }
    };
    ([$val:literal; $n:literal]) => {
        VecF { data: [$val as f64; $n] }
    };
    ($n:literal => $($val:literal),* $(,)?) => {
        VecF::<$n> { data: [$($val as f64),*] }
    };
    ($n:literal => $($val:ident),* $(,)?) => {
        VecF::<$n> { data: [$($val),*] }
    };
    ($arr:expr) => {
        VecF { data: $arr }
    };
}

#[macro_export]
macro_rules! vecu {
    () => {
        VecU { data: [0; _] }
    };
    (($n:literal)) => {
        VecU::<$n> { data: [0; $n] }
    };
    ($n:literal => $($val:literal),* $(,)?) => {
        VecU::<$n> { data: [$($val as usize),*] }
    };
}

#[macro_export]
macro_rules! vecb {
    () => {
        VecBool { data: [false; _] }
    };
    ([$val:literal; $n:literal]) => {
        VecBool { data: [$val; $n] }
    };
    ($n:literal => $($val:literal),* $(,)?) => {
        VecBool::<$n> { data: [$($val),*] }
    };
    ($arr:expr) => {
        VecBool { data: $arr }
    };
}
