use std::fmt::{Debug, Display};
use std::iter::Sum;
use std::ops::{self, Add, AddAssign, Div, Index, Mul, Sub};

use approx::{AbsDiffEq, RelativeEq, relative_eq};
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
                self.m, self.n, rhs.m, self.n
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

// row echelon form
impl<K> Matrix<K>
where
    K: Copy
        + Zero
        + One
        + Signed
        + PartialEq
        + RelativeEq
        + Add
        + Mul
        + Sub
        + Div
        + Display
        + Debug,
{
    fn swap(&mut self, index1: usize, index2: usize) {
        self.val.swap(index1, index2);
    }

    fn row_addition(&mut self, index: [usize; 2], scalar: [K; 2]) {
        self.val[index[0]] = self.val[index[0]]
            .iter()
            .zip(self.val[index[1]].iter())
            .map(|(&v, &w)| scalar[0] * v + scalar[1] * w)
            .collect();
    }

    fn row_product_by(&mut self, row: usize, val: K) {
        self.val[row] = self.val[row].iter().map(|&w| val * w).collect();
    }

    pub fn row_echelon(&self) -> Matrix<K> {
        let mut res = self.clone();
        let mut pivot_row = 0;

        for pivot_col in 0..res.n {
            if pivot_row >= res.m {
                break;
            }

            // -- col check --
            let mut r = pivot_row;
            while r < res.m
                && res.val[r][pivot_col].relative_eq(
                    &K::zero(),
                    K::default_epsilon(),
                    K::default_epsilon(),
                )
            {
                r += 1;
            }
            if r == res.m {
                continue;
            }
            // ------

            if r != pivot_row {
                res.swap(r, pivot_row);
            }

            let pivot = res.val[pivot_row][pivot_col];
            for row in (pivot_row + 1)..res.m {
                let factor = res.val[row][pivot_col] / pivot;

                if factor.relative_eq(&K::zero(), K::default_epsilon(), K::default_epsilon()) {
                    continue;
                }
                res.row_addition([row, pivot_row], [K::one(), -factor]);
            }
            let pivot = res.val[pivot_row][pivot_col];
            // self check
            if !pivot.relative_eq(&K::one(), K::default_epsilon(), K::default_epsilon()) {
                res.row_product_by(pivot_row, K::one() / pivot);
            }

            for rollback_line in 0..pivot_row {
                let val = res.val[rollback_line][pivot_col];
                if !val.relative_eq(&K::zero(), K::default_epsilon(), K::default_epsilon()) {
                    // println!("L{}:{:?}", rollback_line, res.val[rollback_line]);
                    // println!(
                    //     "reducing L{}: {} * {} + {} * ({})",
                    //     rollback_line,
                    //     rollback_line,
                    //     pivot_row,
                    //     K::one(),
                    //     -val
                    // );
                    res.row_addition([rollback_line, pivot_row], [K::one(), -val]);
                    // println!("reduced L{}:{:?}", rollback_line, res.val[rollback_line]);
                }
            }

            pivot_row += 1;
        }

        res
    }

    pub fn inverse(&self) -> Result<Matrix<K>, &'static str> {
        // -----
        let fusion = || {
            let mut res = vec![Vec::new(); self.n];
            let identity = Matrix::identity(self.n);

            for i in 0..self.n {
                res[i].append(&mut self.val[i].clone());
                res[i].append(&mut identity.val[i].clone());
            }

            let v = Matrix::from(res);
            println!("post fusion: {}", v);
            v
        };
        let break_m = |m: Matrix<K>| {
            println!("pre break: {}", m);
            let mut res = vec![Vec::new(); self.n];
            println!("range: {} - {}", (self.m / 2), self.m,);
            for i in 0..m.m {
                for j in (m.n / 2)..m.n {
                    println!("i: {}, j: {}", i, j);
                    res[i].push(m[(i, j)]);
                }
            }
            let v = Matrix::from(res);
            println!("post break: {}", v);
            v
        };
        // -----

        if !self.is_squared() {
            Err("not squared")
        } else if relative_eq!(self.determinant(), K::zero()) {
            Err("singular matrix, cannot compute inverse")
        } else {
            Ok(break_m(fusion().row_echelon()))
        }
    }

    pub fn rank(&self) -> usize {
        self.row_echelon()
            .val
            .iter()
            //.inspect(|f| println!("about to map row: {:?}", f))
            .map(|row| row.iter().all(|&el| el == K::zero()))
            //.inspect(|f| println!("map result: {}", f))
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
