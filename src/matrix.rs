use std::fmt::{Debug, Display};
use std::iter::Sum;
use std::ops::{self, Add, AddAssign, Div, Index, Mul, Sub};

use approx::{AbsDiffEq, RelativeEq};
use num::{One, Signed, Zero};

use crate::vector::Vector;

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Matrix<K> {
    val: Vec<Vec<K>>,
    m: usize, // line
    n: usize, // col
}

impl<K> Matrix<K> {
    pub fn is_squared(&self) -> bool {
        self.n == self.m
    }
}

impl<K: Zero + One + Copy> Matrix<K> {
    pub fn identity(size: usize) -> Self {
        let mut m: Vec<Vec<K>> = vec![Vec::new(); size];
        for i in 0..size {
            for j in 0..size {
                m[i].push(if i == j { K::one() } else { K::zero() })
            }
        }
        Matrix::from(m)
    }
}

impl<K: AbsDiffEq> AbsDiffEq for Matrix<K>
where
    K::Epsilon: Copy,
{
    type Epsilon = K::Epsilon;

    fn default_epsilon() -> Self::Epsilon {
        K::default_epsilon()
    }

    fn abs_diff_eq(&self, other: &Self, epsilon: Self::Epsilon) -> bool {
        //size
        if self.m != other.m || self.n != other.n {
            return false;
        }

        for i in 0..self.m {
            for j in 0..self.n {
                if !self[(i, j)].abs_diff_eq(&other[(i, j)], epsilon) {
                    return false;
                }
            }
        }
        true
    }
}

impl<K: RelativeEq> RelativeEq for Matrix<K>
where
    K::Epsilon: Copy,
{
    fn default_max_relative() -> Self::Epsilon {
        K::default_max_relative()
    }

    fn relative_eq(
        &self,
        other: &Self,
        epsilon: Self::Epsilon,
        max_relative: Self::Epsilon,
    ) -> bool {
        //size
        if self.m != other.m || self.n != other.n {
            return false;
        }

        for i in 0..self.m {
            for j in 0..self.n {
                if !self[(i, j)].relative_eq(&other[(i, j)], epsilon, max_relative) {
                    return false;
                }
            }
        }
        true
    }
}

// ------- From -------
impl<K: Copy, const N: usize, const M: usize> From<&[[K; N]; M]> for Matrix<K> {
    fn from(value: &[[K; N]; M]) -> Self {
        Matrix {
            val: value.iter().map(|e| e.to_vec()).collect(),
            m: M,
            n: N,
        }
    }
}

impl<K: Copy, const N: usize, const M: usize> From<[[K; N]; M]> for Matrix<K> {
    fn from(value: [[K; N]; M]) -> Self {
        Matrix {
            val: value.iter().map(|e| e.to_vec()).collect(),
            m: M,
            n: N,
        }
    }
}

impl<K> From<Vec<Vec<K>>> for Matrix<K> {
    fn from(value: Vec<Vec<K>>) -> Self {
        // size check
        assert!(value.len() > 1);
        for i in value.iter() {
            assert!(i.len() > 1)
        }
        Matrix {
            n: value[0].len(),
            m: value.len(),
            val: value,
        }
    }
}

impl<K: Copy> From<&Matrix<K>> for Matrix<K> {
    fn from(value: &Matrix<K>) -> Self {
        Matrix {
            n: value.n,
            m: value.m,
            val: value.val.clone(),
        }
    }
}

impl<K> From<&Vec<Vec<K>>> for Matrix<K>
where
    K: Copy,
{
    fn from(value: &Vec<Vec<K>>) -> Self {
        // size check
        assert!(value.len() > 1);
        for i in value.iter() {
            assert!(i.len() > 1)
        }
        Matrix {
            n: value[0].len(),
            m: value.len(),
            val: value.clone(),
        }
    }
}
// ------- End From -------

// indexing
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
        write!(f, "]")?;
        write!(f, "\nline(m):{}, col(n):{}\n", self.m, self.n)?;
        Ok(())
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

/// * operator -> mul `&Matrix<K>` by `K`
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

/// * operator -> mul `Matrix<K>` by `K`
impl<K> ops::Mul<K> for Matrix<K>
where
    K: ops::Mul<Output = K> + Copy,
{
    type Output = Matrix<K>;

    fn mul(self, rhs: K) -> Self::Output {
        &self * rhs
    }
}

/// * operator -> mul `&Matrix<K>` by `&Vector<K>`
impl<K> ops::Mul<&Vector<K>> for &Matrix<K>
where
    K: ops::Mul<Output = K> + Copy + Zero + Sum,
{
    type Output = Vector<K>;

    fn mul(self, rhs: &Vector<K>) -> Self::Output {
        if rhs.len() != self.n {
            panic!(
                "vector and matrix size don't match for product rhs:{}, self:({},{})",
                rhs.len(),
                self.m,
                self.n
            )
        }
        let mut val = Vec::with_capacity(self.m);
        for m in 0..self.m {
            val.push(
                self.val[m]
                    .iter()
                    .zip(rhs.iter())
                    .map(|(&a, &b)| a * b)
                    .sum(),
            )
        }

        Vector::from(val)
    }
}

/// * operator -> mul `&Matrix<K>` by `Vector<K>`
impl<K> ops::Mul<Vector<K>> for &Matrix<K>
where
    K: ops::Mul<Output = K> + Copy + Zero + Sum,
{
    type Output = Vector<K>;

    fn mul(self, rhs: Vector<K>) -> Self::Output {
        self * &rhs
    }
}

/// * operator -> mul `&Matrix<K>` by `Matrix<K>`
impl<K> ops::Mul<&Matrix<K>> for &Matrix<K>
where
    K: ops::Mul<Output = K> + Copy + Zero + Sum + AddAssign,
{
    type Output = Matrix<K>;

    /// time complexity: 3 loop -> O(nmp)
    /// space complexity: 1 matrix of size m x p so O(mp)
    fn mul(self, rhs: &Matrix<K>) -> Self::Output {
        if self.n != rhs.m {
            panic!(
                "matrix size don't match for porduct ({},{}) : ({},{})",
                self.m, self.n, rhs.m, rhs.n
            )
        }

        let mut val = vec![Vec::with_capacity(rhs.n); self.m];
        for m in 0..self.m {
            for p in 0..rhs.n {
                let mut subval = K::zero();
                for n in 0..self.n {
                    subval += self[(m, n)] * rhs[(n, p)]
                }
                val[m].push(subval);
            }
        }

        Matrix::from(val)
    }
}

/// * operator -> mul `&Matrix<K>` by `Matrix<K>`
impl<K> ops::Mul<Matrix<K>> for Matrix<K>
where
    K: ops::Mul<Output = K> + Copy + Zero + Sum + AddAssign,
{
    type Output = Matrix<K>;

    fn mul(self, rhs: Matrix<K>) -> Self::Output {
        &self * &rhs
    }
}

/// * operator -> mul `&Matrix<K>` by `Matrix<K>`
impl<K> ops::Mul<Matrix<K>> for &Matrix<K>
where
    K: ops::Mul<Output = K> + Copy + Zero + Sum + AddAssign,
{
    type Output = Matrix<K>;

    fn mul(self, rhs: Matrix<K>) -> Self::Output {
        self * &rhs
    }
}

/// * operator -> mul `&Matrix<K>` by `Matrix<K>`
impl<K> ops::Mul<&Matrix<K>> for Matrix<K>
where
    K: ops::Mul<Output = K> + Copy + Zero + Sum + AddAssign,
{
    type Output = Matrix<K>;

    fn mul(self, rhs: &Matrix<K>) -> Self::Output {
        &self * rhs
    }
}

//exercice 08 trace
impl<K> Matrix<K>
where
    K: Zero + AddAssign + Copy + Display + Debug,
{
    pub fn trace(&self) -> K {
        if self.n != self.m {
            panic!("trace of non squared matrix")
        }

        let mut acc = K::zero();
        for a in 0..self.n {
            acc += self[(a, a)];
        }

        acc
    }

    /// exercice 09: transpose
    // TODO: conjugate transpose for complex
    pub fn transpose(&self) -> Matrix<K> {
        let mut val = vec![Vec::with_capacity(self.m); self.n];
        for n in 0..self.n {
            for m in 0..self.m {
                val[n].push(self[(m, n)]);
            }
        }
        Matrix::from(val)
    }
}

impl<K> Matrix<K>
where
    K: Copy
        + Zero
        + One
        + Signed
        + PartialEq
        + PartialOrd
        + RelativeEq<Epsilon = K>
        + Add
        + Mul
        + Sub
        + Div
        + Display
        + Debug,
{
    pub fn row_echelon(&self) -> Matrix<K> {
        let mut res = self.clone();
        let (rows, cols) = (res.m, res.n);

        let mut max_abs = K::zero();
        for row in &res.val {
            for &x in row {
                if x.abs() > max_abs {
                    max_abs = x.abs();
                }
            }
        }
        let mut dim = K::zero();
        for _ in 0..rows.max(cols) {
            dim = dim + K::one();
        }

        // init tolerance and zero check
        let tol = K::default_epsilon() * max_abs * dim;
        let is_zero = |x: K| x.abs() <= tol;

        let mut pivot_row = 0;
        for pivot_col in 0..cols {
            if pivot_row >= rows {
                break;
            }

            // find largest value in a row
            let mut best = pivot_row;
            for r in (pivot_row + 1)..rows {
                if res.val[r][pivot_col].abs() > res.val[best][pivot_col].abs() {
                    best = r;
                }
            }

            // best col is 0 -> clean
            if is_zero(res.val[best][pivot_col]) {
                for r in pivot_row..rows {
                    res.val[r][pivot_col] = K::zero();
                }
                continue;
            }

            res.val.swap(best, pivot_row);

            // normalize the pivot row
            let pivot = res.val[pivot_row][pivot_col];
            for c in pivot_col..cols {
                res.val[pivot_row][c] = res.val[pivot_row][c] / pivot;
            }
            res.val[pivot_row][pivot_col] = K::one();

            // eliminate column in every other row
            for r in 0..rows {
                if r == pivot_row {
                    continue;
                }
                let factor = res.val[r][pivot_col];
                if factor.is_zero() {
                    continue;
                }
                for c in pivot_col..cols {
                    res.val[r][c] = res.val[r][c] - factor * res.val[pivot_row][c];
                }
                res.val[r][pivot_col] = K::zero();
            }

            pivot_row += 1;
        }

        // set exact zero
        for row in res.val.iter_mut() {
            for x in row.iter_mut() {
                if is_zero(*x) {
                    *x = K::zero();
                }
            }
        }

        res
    }

    pub fn inverse(&self) -> Result<Matrix<K>, &'static str> {
        if !self.is_squared() {
            return Err("not squared");
        }

        let id: Matrix<K> = Matrix::identity(self.n);
        let rows: Vec<Vec<K>> = (0..self.n)
            .map(|i| {
                let mut r = self.val[i].clone();
                r.extend_from_slice(&id.val[i]);
                r
            })
            .collect();
        let reduced = Matrix::from(rows).row_echelon();
        for i in 0..self.n {
            if !reduced[(i, i)].relative_eq(&K::one(), K::default_epsilon(), K::default_epsilon()) {
                return Err("singular matrix, cannot compute inverse");
            }
        }
        Ok(Matrix::from(
            reduced
                .val
                .iter()
                .map(|r| r[self.n..].to_vec())
                .collect::<Vec<_>>(),
        ))
    }

    pub fn rank(&self) -> usize {
        self.row_echelon()
            .val
            .iter()
            .map(|row| {
                row.iter().all(|&el| {
                    el.relative_eq(&K::zero(), K::default_epsilon(), K::default_epsilon())
                })
            })
            .fold(self.m, |acc, bo| acc - bo as usize)
    }
}

// determinant
impl<K> Matrix<K>
where
    K: Mul<Output = K> + Sub<Output = K> + Zero + Copy + Display,
{
    pub fn determinant(&self) -> K {
        if !self.is_squared() {
            panic!("non squared matrix")
        }
        if self.m > 4 {
            panic!("matrix to large")
        }
        if self.n == 1 {
            self[(0, 0)]
        } else if self.n == 2 {
            self[(0, 0)] * self[(1, 1)] - self[(1, 0)] * self[(0, 1)]
        } else if self.n == 3 {
            self[(0, 0)] * self[(1, 1)] * self[(2, 2)]
                + self[(0, 1)] * self[(1, 2)] * self[(2, 0)]
                + self[(0, 2)] * self[(1, 0)] * self[(2, 1)]
                - self[(0, 2)] * self[(1, 1)] * self[(2, 0)]
                - self[(0, 1)] * self[(1, 0)] * self[(2, 2)]
                - self[(0, 0)] * self[(1, 2)] * self[(2, 1)]
        } else if self.n == 4 {
            let subm_det = |row: usize| {
                let mut matrix = [[K::zero(); 3]; 3];
                let mut r = 0;
                for m in 0..4 {
                    if m == row {
                        continue;
                    }
                    let mut c = 0;
                    for n in 1..4 {
                        println!("n:{}, m:{}, c:{}, r:{}", n, m, c, r);
                        matrix[r][c] = self[(m, n)];
                        c += 1;
                    }
                    r += 1;
                }
                Matrix::from(matrix).determinant()
            };

            self[(0, 0)] * subm_det(0) - self[(1, 0)] * subm_det(1) + self[(2, 0)] * subm_det(2)
                - self[(3, 0)] * subm_det(3)
        } else {
            K::zero()
        }
    }
}
