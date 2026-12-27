//! Products, norms and solutions of small systems.

use crate::array::{Array, arr, axis_of, given};
use crate::dtype::Dt;
use crate::dtype::Elem;
use crate::ops::{Arith, One, Two, one};
use crate::typed;
use py::{Args, Class, R, T, Val, raise};
use std::ops::{Add, Div, Mul, Sub};
use std::rc::Rc;

/// `a @ b` for one or two axes.
pub fn matmul(a: &Array, b: &Array) -> R<Array> {
    let dt = a.dt.with(b.dt);
    if a.ndim() == 0 || b.ndim() == 0 {
        return raise(
            T::ValueError,
            "matmul: Input operand 0 does not have enough dimensions (has 0, gufunc core with signature (n?,k),(k,m?)->(n?,m?) requires 1)",
        );
    }
    if a.ndim() > 2 || b.ndim() > 2 {
        return raise(T::NotImplementedError, "matmul with more than two axes");
    }
    let (rows, k) = if a.ndim() == 1 { (1, a.shape[0]) } else { (a.shape[0], a.shape[1]) };
    let (l, cols) = if b.ndim() == 1 { (b.shape[0], 1) } else { (b.shape[0], b.shape[1]) };
    if k != l {
        return raise(
            T::ValueError,
            format!(
                "matmul: Input operand 1 has a mismatch in its core dimension 0, with gufunc signature (n?,k),(k,m?)->(n?,m?) (size {l} is different from {k})"
            ),
        );
    }
    let mut shape = vec![];
    if a.ndim() == 2 {
        shape.push(rows);
    }
    if b.ndim() == 2 {
        shape.push(cols);
    }
    let kind = match (rows, cols) {
        (1, 1) => Blas::Dot,
        (_, 1) => Blas::MatrixVector,
        (1, _) => Blas::VectorMatrix,
        _ => Blas::Matrices,
    };
    Ok(match dt {
        Dt::F64 => Array::from_vec(product(&a.get::<f64>(), &b.get::<f64>(), rows, k, cols, kind), shape),
        Dt::F32 => Array::from_vec(product(&a.get::<f32>(), &b.get::<f32>(), rows, k, cols, kind), shape),
        dt => typed!(dt, X => {
            let (x, y) = (a.get::<X>(), b.get::<X>());
            let mut out = vec![X::default(); rows * cols];
            for i in 0..rows {
                for j in 0..cols {
                    let mut s = X::default();
                    for m in 0..k {
                        s = X::two(Two::Add, s, X::two(Two::Mul, x[i * k + m], y[m * cols + j]));
                    }
                    out[i * cols + j] = s;
                }
            }
            Array::from_vec(out, shape)
        }),
    })
}

/// Which routine of BLAS NumPy calls; each has its own order of operations.
#[derive(Clone, Copy, PartialEq)]
enum Blas {
    Dot,
    MatrixVector,
    VectorMatrix,
    Matrices,
}

/// Products in the order in which OpenBLAS makes them on x86-64 with AVX2 and
/// FMA, found by comparing results: `tools/pyrs/checks/arrays.py`.
trait Real: Elem + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self> {
    /// Whether this is double precision.
    const DOUBLE: bool;
    fn fma(self, b: Self, c: Self) -> Self;
    fn wide(self) -> f64;
    fn narrow(v: f64) -> Self;
}
macro_rules! real {
    ($t:ident $double:literal) => {
        impl Real for $t {
            const DOUBLE: bool = $double;
            #[inline(always)]
            fn fma(self, b: $t, c: $t) -> $t {
                self.mul_add(b, c)
            }
            fn wide(self) -> f64 {
                self as f64
            }
            fn narrow(v: f64) -> $t {
                v as $t
            }
        }
    };
}
real!(f64 true);
real!(f32 false);

/// Adds neighbours until one is left.
fn halve<X: Real>(v: &mut [X]) -> X {
    let mut n = v.len();
    while n > 1 {
        n /= 2;
        for i in 0..n {
            v[i] = v[2 * i] + v[2 * i + 1];
        }
    }
    v[0]
}

/// Adds neighbouring vectors of `n` lanes until one is left, then its lanes.
fn halve_vectors<X: Real>(v: &mut [X], n: usize) -> X {
    let mut blocks = v.len() / n;
    while blocks > 1 {
        blocks /= 2;
        for i in 0..blocks * n {
            let (b, l) = (i / n, i % n);
            v[i] = v[2 * b * n + l] + v[(2 * b + 1) * n + l];
        }
    }
    halve(&mut v[..n])
}

/// Sums of products in `N` lanes over the whole blocks of `N`.
fn lanes<X: Real, const N: usize>(x: &[X], y: &[X]) -> [X; N] {
    let mut sums = [X::default(); N];
    for (x, y) in x.chunks_exact(N).zip(y.chunks_exact(N)) {
        for l in 0..N {
            sums[l] = x[l].fma(y[l], sums[l]);
        }
    }
    sums
}

fn plain<X: Real>(x: &[X], y: &[X], s: X) -> X {
    x.iter().zip(y).fold(s, |s, (x, y)| s + *x * *y)
}

fn dot_of<X: Real>(x: &[X], y: &[X]) -> X {
    if X::DOUBLE {
        let whole = x.len() - x.len() % 16;
        plain(&x[whole..], &y[whole..], halve_vectors(&mut lanes::<X, 16>(x, y), 2))
    } else {
        let whole = x.len() - x.len() % 32;
        let rest = x[whole..].iter().zip(&y[whole..]).fold(0.0, |s, (x, y)| s + (*x * *y).wide());
        X::narrow(rest + halve_vectors(&mut lanes::<X, 32>(x, y), 4).wide())
    }
}

fn row_by_vector<X: Real>(x: &[X], y: &[X]) -> X {
    let whole = x.len() - x.len() % 4;
    let v = lanes::<X, 4>(x, y);
    let (p, q) = (&x[whole..], &y[whole..]);
    if !X::DOUBLE {
        let rest = if p.is_empty() { X::default() } else { plain(&p[1..], &q[1..], p[0] * q[0]) };
        return if whole == 0 { rest } else { halve(&mut { v }) + rest };
    }
    let s = (v[0] + v[2]) + (v[1] + v[3]);
    match p.len() {
        0 => s,
        1 => p[0].fma(q[0], s),
        2 => s + p[0].fma(q[0], p[1] * q[1]),
        _ => s + p[2].fma(q[2], p[0].fma(q[0], p[1] * q[1])),
    }
}

fn vector_by_column<X: Real>(x: &[X], y: &[X], cols: usize, j: usize) -> X {
    if x.len() < 4 || j >= cols - cols % 4 && cols >= 4 {
        return plain(x, y, X::default());
    }
    let whole = x.len() - x.len() % 4;
    plain(&x[whole..], &y[whole..], halve(&mut lanes::<X, 4>(x, y)))
}

fn product<X: Real>(x: &[X], y: &[X], rows: usize, k: usize, cols: usize, kind: Blas) -> Vec<X> {
    let mut out = Vec::with_capacity(rows * cols);
    for i in 0..rows {
        let row = &x[i * k..][..k];
        for j in 0..cols {
            let column: Vec<X> = (0..k).map(|m| y[m * cols + j]).collect();
            out.push(match kind {
                Blas::Dot => dot_of(row, &column),
                Blas::MatrixVector => row_by_vector(row, &column),
                Blas::VectorMatrix => vector_by_column(row, &column, cols, j),
                Blas::Matrices => row.iter().zip(&column).fold(X::default(), |s, (x, y)| x.fma(*y, s)),
            });
        }
    }
    out
}

pub fn dot(args: Args) -> R {
    let [a, b] = args.bind("dot", ["a", "b"], 2)?;
    let (a, b) = (arr(&a)?, arr(&b)?);
    if a.ndim() == 0 || b.ndim() == 0 {
        return Ok(crate::ops::two(Two::Mul, &a, crate::array::Weak::No, &b, crate::array::Weak::No)?.result());
    }
    Ok(matmul(&a, &b)?.result())
}

pub fn error_class() -> Rc<Class> {
    py::thread_class!("LinAlgError", "numpy.linalg", T::ValueError)
}

fn singular<V>() -> R<V> {
    Err(py::raised(py::call(&Val::Class(error_class()), Args::from([Val::str("Singular matrix")]))?))
}

/// Solves by elimination with partial pivots, as LAPACK's `gesv` does, in
/// OpenBLAS's order: columns of the factors from left to right, each value
/// less one sum of products.
fn solve_in_place<X: Real>(a: &mut [X], b: &mut [X], n: usize, cols: usize) -> R<()> {
    let zero = X::default();
    let one = X::narrow(1.0);
    for j in 0..n {
        for i in 1..n {
            let sum = (0..i.min(j)).fold(zero, |s, k| s + a[i * n + k] * a[k * n + j]);
            if j > 0 {
                a[i * n + j] = a[i * n + j] - sum;
            }
        }
        let p =
            (j..n).rev().max_by(|p, q| a[p * n + j].wide().abs().total_cmp(&a[q * n + j].wide().abs())).unwrap_or(j);
        if a[p * n + j] == zero {
            return singular();
        }
        if p != j {
            (0..n).for_each(|c| a.swap(j * n + c, p * n + c));
            (0..cols).for_each(|c| b.swap(j * cols + c, p * cols + c));
        }
        let inverse = one / a[j * n + j];
        for i in j + 1..n {
            a[i * n + j] = a[i * n + j] * inverse;
        }
    }
    for c in 0..cols {
        for i in 0..n {
            for k in i + 1..n {
                b[k * cols + c] = (zero - b[i * cols + c]).fma(a[k * n + i], b[k * cols + c]);
            }
        }
        for i in (0..n).rev() {
            b[i * cols + c] = b[i * cols + c] * (one / a[i * n + i]);
            for k in 0..i {
                b[k * cols + c] = b[k * cols + c] - b[i * cols + c] * a[k * n + i];
            }
        }
    }
    Ok(())
}

pub fn inv(args: Args) -> R {
    let a = arr(&args.pos[0])?;
    let [n, m] = a.shape[..] else { return raise(T::NotImplementedError, "inv of a stack") };
    if n != m {
        return Err(py::raised(py::call(
            &Val::Class(error_class()),
            Args::from([Val::str("Last 2 dimensions of the array must be square")]),
        )?));
    }
    // Single precision is also solved in double.
    let mut x = a.get::<f64>().into_owned();
    let mut b = vec![0.0; n * n];
    (0..n).for_each(|i| b[i * n + i] = 1.0);
    solve_in_place(&mut x, &mut b, n, n)?;
    let dt = if a.dt == Dt::F32 { Dt::F32 } else { Dt::F64 };
    Ok(Array::from_vec(b, vec![n, n]).as_dt(dt).val())
}

pub fn solve(args: Args) -> R {
    let [a, b] = args.bind("solve", ["a", "b"], 2)?;
    let (a, b) = (arr(&a)?, arr(&b)?);
    let n = a.shape[0];
    let cols = if b.ndim() == 1 { 1 } else { b.shape[1] };
    let (mut x, mut y) = (a.get::<f64>().into_owned(), b.get::<f64>().into_owned());
    solve_in_place(&mut x, &mut y, n, cols)?;
    Ok(Array::from_vec(y, b.shape.clone()).val())
}

pub fn norm(args: Args) -> R {
    let [x, ord, axis, keep] = args.bind("norm", ["x", "ord", "axis", "keepdims"], 1)?;
    if given(&ord).is_some() {
        return raise(T::NotImplementedError, "norm with ord");
    }
    let a = arr(&x)?;
    let a = if a.dt.is_float() { a } else { a.astype(Dt::F64) };
    match given(&axis) {
        None => {
            let flat = a.reshape(&[-1])?;
            Ok(one(One::Sqrt, &matmul(&flat, &flat)?)?.result())
        }
        Some(axis) => {
            let d = axis_of(py::index_of(axis)?, a.ndim())?;
            let folded: Vec<bool> = (0..a.ndim()).map(|i| i == d).collect();
            let q = crate::ops::in_type(Two::Mul, &a, &a, a.dt)?;
            let s = crate::reduce::fold_axes(
                crate::reduce::Fold::Sum,
                &q,
                &folded,
                None,
                matches!(keep, Val::Bool(true)),
                None,
            )?;
            Ok(one(One::Sqrt, &s)?.result())
        }
    }
}

py::native_module!("numpy.linalg"; norm, inv, solve; LinAlgError = Val::Class(error_class()));
