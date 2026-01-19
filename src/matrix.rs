use std::fmt::Display;
use std::iter::Sum;
use std::ops::{self, Index};

use num::{ToPrimitive, Zero};

use crate::vector::Vector;

#[derive(Debug, PartialEq, Eq)]
pub struct Matrix<K> {
    val: Vec<Vec<K>>,
    i: usize,
    j: usize,
}

// ------- From -------
impl<K: Copy, const N: usize, const M: usize> From<&[[K; N]; M]> for Matrix<K> {
    fn from(value: &[[K; N]; M]) -> Self {
        Matrix {
            val: value.iter().map(|e| e.to_vec()).collect(),
            i: N,
            j: M,
        }
    }
}

impl<K: Copy, const N: usize, const M: usize> From<[[K; N]; M]> for Matrix<K> {
    fn from(value: [[K; N]; M]) -> Self {
        Matrix {
            val: value.iter().map(|e| e.to_vec()).collect(),
            i: N,
            j: M,
        }
    }
}

impl<K> From<Vec<Vec<K>>> for Matrix<K> {
    fn from(value: Vec<Vec<K>>) -> Self {
        Matrix {
            i: value.len(),
            j: value[0].len(),
            val: value,
        }
    }
}
// ------- End From -------

impl<K> Index<(usize, usize)> for Matrix<K> {
    type Output = K;

    fn index(&self, idx: (usize, usize)) -> &K {
        &self.val[idx.0][idx.1]
    }
}

// display
impl<K: Display> Display for Matrix<K> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[")?;
        for (i, item) in self.val.iter().enumerate() {
            write!(f, "⟨")?;
            for (j, v) in item.iter().enumerate() {
                write!(f, "{}", v)?;
                if j + 1 != item.len() {
                    write!(f, ", ")?;
                }
            }
            if i + 1 != self.val.len() {
                write!(f, "⟩, ")?;
            } else {
                write!(f, "⟩")?;
            }
        }
        write!(f, "]")
    }
}

/// + operator -> add `Matrix<K>` to `Matrix<K>`
impl<K> ops::Add<Matrix<K>> for Matrix<K>
where
    K: ops::Add<Output = K> + Copy,
{
    type Output = Matrix<K>;

    fn add(self, rhs: Matrix<K>) -> Self::Output {
        let val: Vec<Vec<K>> = self
            .val
            .iter()
            .zip(rhs.val.iter())
            .map(|(row_l, row_r)| {
                let v: Vec<K> = row_l
                    .iter()
                    .zip(row_r.iter())
                    .map(|(&i, &j)| i + j)
                    .collect();
                v
            })
            .collect();

        Matrix::from(val)
    }
}

/// - operator -> sub `Matrix<K>` to `Matrix<K>`
impl<K> ops::Sub<Matrix<K>> for Matrix<K>
where
    K: ops::Sub<Output = K> + Copy,
{
    type Output = Matrix<K>;

    fn sub(self, rhs: Matrix<K>) -> Self::Output {
        let val: Vec<Vec<K>> = self
            .val
            .iter()
            .zip(rhs.val.iter())
            .map(|(row_l, row_r)| {
                let v: Vec<K> = row_l
                    .iter()
                    .zip(row_r.iter())
                    .map(|(&i, &j)| i - j)
                    .collect();
                v
            })
            .collect();

        Matrix::from(val)
    }
}

/// * operator -> mul `Matrix<K>` by `K`
impl<K> ops::Mul<K> for &Matrix<K>
where
    K: ops::Mul<Output = K> + Copy,
{
    type Output = Matrix<K>;

    fn mul(self, rhs: K) -> Self::Output {
        let val: Vec<Vec<K>> = self
            .val
            .iter()
            .map(|row| row.iter().map(|&v| v * rhs).collect())
            .collect();

        Matrix::from(val)
    }
}

impl<K> ops::Mul<K> for Matrix<K>
where
    K: ops::Mul<Output = K> + Copy,
{
    type Output = Matrix<K>;

    fn mul(self, rhs: K) -> Self::Output {
        let val: Vec<Vec<K>> = self
            .val
            .iter()
            .map(|row| row.iter().map(|&v| v * rhs).collect())
            .collect();

        Matrix::from(val)
    }
}

impl<K> ops::Mul<&Vector<K>> for &Matrix<K>
where
    K: ops::Mul<Output = K> + Copy + Zero + Sum,
{
    type Output = Vector<K>;

    fn mul(self, rhs: &Vector<K>) -> Self::Output {
        let val: Vec<K> = self
            .val
            .iter()
            .zip(rhs.iter())
            .map(|(a, &x)| a.iter().map(|&i| i * x).sum())
            .collect();

        Vector::from(val)
    }
}
