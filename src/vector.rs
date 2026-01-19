use std::error::Error;
use std::fmt::{self, Debug, Display};
use std::iter::Sum;
use std::ops::{self, Add, Index, Mul, Neg};
use std::slice::Iter;
use std::vec;

use num::{ToPrimitive, Zero, pow};

#[derive(Debug, PartialEq, Eq)]
pub struct Vector<K> {
    val: Vec<K>,
}

// ----- From -----
impl<K: Copy, const N: usize> From<&[K; N]> for Vector<K> {
    fn from(args: &[K; N]) -> Self {
        Vector { val: args.to_vec() }
    }
}

impl<K: Copy, const N: usize> From<[K; N]> for Vector<K> {
    fn from(args: [K; N]) -> Self {
        Vector { val: args.to_vec() }
    }
}

impl<K: Copy> From<Vec<K>> for Vector<K> {
    fn from(args: Vec<K>) -> Self {
        Vector { val: args }
    }
}

// ----- End From -----

impl<K> IntoIterator for Vector<K> {
    type Item = K;
    type IntoIter = vec::IntoIter<K>;

    fn into_iter(self) -> Self::IntoIter {
        self.val.into_iter()
    }
}

impl<K> Vector<K> {
    pub fn len(&self) -> usize {
        self.val.len()
    }

    pub fn iter(&self) -> Iter<'_, K> {
        self.val.iter()
    }
}

impl<K> Index<usize> for Vector<K> {
    type Output = K;

    fn index(&self, idx: usize) -> &K {
        &self.val[idx]
    }
}

impl<K> Sum for Vector<K>
where
    K: Add + Copy,
    Vector<K>: Add<Output = Vector<K>>,
{
    fn sum<I: Iterator<Item = Self>>(mut iter: I) -> Self {
        if let Some(mut base) = iter.next() {
            for i in iter {
                base = base + i;
            }
            base
        } else {
            Vector::from([])
        }
    }
}

//error
impl<K> Error for Vector<K> where K: Display + Debug {}

// display
impl<K: fmt::Display> fmt::Display for Vector<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "⟨")?;
        for (i, item) in self.val.iter().enumerate() {
            write!(f, "{}", item)?;
            if i + 1 != self.val.len() {
                write!(f, ", ")?;
            }
        }
        write!(f, "⟩")
    }
}

/// + operator -> add Vector<K> to Vector<K>
impl<K> ops::Add for Vector<K>
where
    K: ops::Add<Output = K> + Copy,
{
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        let val: Vec<K> = self
            .val
            .iter()
            .zip(rhs.val.iter())
            .map(|(&a, &b)| a + b)
            .collect();

        Vector::from(val)
    }
}

impl<'a, 'b, K> ops::Add<&'b Vector<K>> for &'a Vector<K>
where
    K: ops::Add<Output = K> + Copy,
{
    type Output = Vector<K>;

    fn add(self, rhs: &'b Vector<K>) -> Self::Output {
        let val: Vec<K> = self
            .val
            .iter()
            .zip(rhs.val.iter())
            .map(|(&a, &b)| a + b)
            .collect();

        Vector::from(val)
    }
}

/// - operator -> sub Vector<K> to Vector<K>
impl<K> ops::Sub for Vector<K>
where
    K: ops::Sub<Output = K> + Copy,
{
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        let val: Vec<K> = self
            .val
            .iter()
            .zip(rhs.val.iter())
            .map(|(&a, &b)| a - b)
            .collect();

        Vector::from(val)
    }
}

impl<'a, 'b, K> ops::Sub<&'b Vector<K>> for &'a Vector<K>
where
    K: ops::Sub<Output = K> + Copy,
{
    type Output = Vector<K>;

    fn sub(self, rhs: &'b Vector<K>) -> Self::Output {
        let val: Vec<K> = self
            .val
            .iter()
            .zip(rhs.val.iter())
            .map(|(&a, &b)| a - b)
            .collect();

        Vector::from(val)
    }
}

/// * operator -> mul scalar to Vector<K>
impl<K> ops::Mul<K> for &Vector<K>
where
    K: ops::Mul<Output = K> + Copy,
{
    type Output = Vector<K>;

    fn mul(self, rhs: K) -> Self::Output {
        let val: Vec<K> = self.val.iter().map(|&a| a * rhs).collect();

        Vector::from(val)
    }
}

impl<K> ops::Mul<K> for Vector<K>
where
    K: ops::Mul<Output = K> + Copy,
{
    type Output = Vector<K>;

    fn mul(self, rhs: K) -> Self::Output {
        let val: Vec<K> = self.val.iter().map(|&a| a * rhs).collect();

        Vector::from(val)
    }
}

// ----- Dot -----
impl<K> Vector<K>
where
    K: Mul<K, Output = K> + Copy + Sum,
{
    /// dot product
    pub fn dot(&self, v: &Vector<K>) -> Result<K, &'static str> {
        if self.len() != v.len() {
            Err("not the same size")
        } else {
            Ok(self
                .val
                .iter()
                .zip(v.val.iter())
                .map(|(&a, &b)| a * b)
                .sum())
        }
    }
}

impl<K> ops::Mul<&Vector<K>> for &Vector<K>
where
    K: ops::Mul<Output = K> + Copy + Sum,
{
    type Output = K;

    fn mul(self, rhs: &Vector<K>) -> Self::Output {
        self.val
            .iter()
            .zip(rhs.val.iter())
            .map(|(&a, &b)| a * b)
            .sum()
    }
}
// ----- End Dot -----

impl<K> Vector<K>
where
    K: Copy + Zero + Neg<Output = K> + PartialOrd,
{
    /// Absolute value of `vector<K>`
    pub fn abs(&self) -> Self {
        let abs_vec: Vec<K> = self
            .val
            .iter()
            .map(|&v| if v < K::zero() { -v } else { v })
            .collect();

        Vector::from(abs_vec)
    }
}

// ----- Norm -----
impl<K> Vector<K>
where
    K: Copy + Zero + PartialOrd + Neg<Output = K> + ToPrimitive,
{
    /// some of absolute value of `Vector<K>`
    pub fn norm_1(&self) -> f32 {
        self.val
            .iter()
            .fold(K::zero(), |acc, &v| {
                acc + { if v < K::zero() { -v } else { v } }
            })
            .to_f32()
            .expect("conversion to f32 failed")
    }
}

impl<K> Vector<K>
where
    K: Copy + ToPrimitive,
{
    pub fn norm(&self) -> f32 {
        self.val
            .iter()
            .map(|v| {
                let x = v.to_f32().expect("conversion to f32 failed");
                pow(x, 2)
            })
            .sum::<f32>()
            .sqrt()
    }
}

impl<K> Vector<K>
where
    K: ToPrimitive + Zero + PartialOrd + Neg<Output = K> + Copy,
{
    pub fn norm_inf(&self) -> f32 {
        self.val
            .iter()
            .map(|&v| {
                { if v < K::zero() { -v } else { v } }
                    .to_f32()
                    .expect("conversion failed")
            })
            .fold(0., f32::max)
    }
}
// ----- End Norm -----
