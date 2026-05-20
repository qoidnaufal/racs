#[macro_export]
macro_rules! mat {
    () => {
        Matrix::ZERO
    };
    ($n:literal) => {
        Matrix::<{ $n * $n }, $n, $n>::ZERO
    };
    ($n:ident) => {
        Matrix::<{ $n * $n }, $n, $n>::ZERO
    };
    ($row:literal, $col:literal) => {
        Matrix::<{ $row * $col }, $row, $col>::ZERO
    };
    ($row:ident, $col:ident) => {
        Matrix::<{ $row * $col }, $row, $col>::ZERO
    };
    ($n:literal => $($val:literal),* $(,)?) => {
        Matrix::<{ $n * $n }, $n, $n> { data: [$($val as f64),*] }
    };
    ($n:ident => $($val:literal),* $(,)?) => {
        Matrix::<{ $n * $n }, $n, $n> { data: [$($val as f64),*] }
    };
    (($row:literal, $col:literal) => $($val:literal),* $(,)?) => {
        Matrix::<{ $row * $col }, $row, $col> { data: [$($val as f64),*] }
    };
    (($row:literal, $col:literal) => $($val:expr),* $(,)?) => {
        Matrix::<{ $row * $col }, $row, $col> { data: [$($val),*] }
    };
    (($row:ident, $col:ident) => $($val:literal),* $(,)?) => {
        Matrix::<{ $row * $col }, $row, $col> { data: [$($val as f64),*] }
    };
    ($n:literal => $arr:expr) => {
        Matrix::<{ $n * $n }, $n, $n> { data: $arr }
    };
    (($row:ident, $col:ident) => $arr:expr) => {
        Matrix::<{ $row * $col }, $row, $col> { data: $arr }
    };
    // (($row:literal, $col:literal) => $arr:expr) => {
    //     Matrix::<{ $row * $col }, $row, $col> { data: $arr }
    // };
}

#[macro_export]
macro_rules! incidence {
    (($rows:literal, $cols:literal) => $(($($c1:literal)? $(,$c2:literal)?)),* $(,)?) => {{
        $($(const _: () = debug_assert!($c1 < $cols);)?)*
        $($(const _: () = debug_assert!($c2 < $cols);)?)*

        let mut m: Matrix<{ $rows * $cols }, $rows, $cols> = Matrix::ZERO;
        let mut _i = 0usize;
        $(
            $(m.data[_i * $cols + $c1] = 1.0;)?
            $(m.data[_i * $cols + $c2] = -1.0;)?
            _i += 1;
        )*
        m
    }};
    (($rows:ident, $cols:ident) => $(($($c1:literal)? $(,$c2:literal)?)),* $(,)?) => {{
        $($(const _: () = debug_assert!($c1 < $cols);)?)*
        $($(const _: () = debug_assert!($c2 < $cols);)?)*

        let mut m: Matrix<{ $rows * $cols }, $rows, $cols> = Matrix::ZERO;
        let mut _i = 0usize;
        $(
            $(m.data[_i * $cols + $c1] = 1.0;)?
            $(m.data[_i * $cols + $c2] = -1.0;)?
            _i += 1;
        )*
        m
    }};
    (($rows:ident, $cols:ident) => $(($($c1:ident)? $(,$c2:ident)?)),* $(,)?) => {{
        $($(const _: () = debug_assert!($c1 < $cols);)?)*
        $($(const _: () = debug_assert!($c2 < $cols);)?)*

        let mut m: Matrix<{ $rows * $cols }, $rows, $cols> = Matrix::ZERO;
        let mut _i = 0usize;
        $(
            $(m.data[_i * $cols + $c1] = 1.0;)?
            $(m.data[_i * $cols + $c2] = -1.0;)?
            _i += 1;
        )*
        m
    }};
}

#[macro_export]
macro_rules! diagonal {
    (($rows:ident, $cols:ident) => $($val:expr),* $(,)?) => {{
        let mut m: Matrix<{ $rows * $cols }, $rows, $cols> = Matrix::ZERO;
        let mut _i = 0usize;
        $(
            m.data[_i * $cols + _i] = $val;
            _i += 1;
        )*
        m
    }};
}

#[macro_export]
macro_rules! create_mat {
    ($name:ident => $row:ident, $col:ident) => {
        type $name = Matrix<{ $row * $col }, $row, $col>;
    };
    ($name:ident => $row:expr, $col:expr) => {
        type $name = Matrix<{ $row * $col }, $row, $col>;
    };
}

#[macro_export]
macro_rules! create_lu {
    ($name:ident => $row:ident, $col:ident) => {
        type $name = LUMatrix<{ $row * $col }, $row, $col>;
    };
    ($name:ident => $row:expr, $col:expr) => {
        type $name = LUMatrix<{ $row * $col }, $row, $col>;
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

#[macro_export]
macro_rules! create_vec {
    ($name:ident => [f64; $n:literal]) => {
        type $name = VecF<$n>;
    };
    ($name:ident => [usize; $n:literal]) => {
        type $name = VecU<$n>;
    };
}
