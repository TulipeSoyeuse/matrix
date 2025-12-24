use std::fmt;
use std::ops::{self, Index};

#[derive(Debug, PartialEq, Eq)]
pub struct Vector<K> {
    val: Vec<K>,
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

impl<K> Vector<K> {
    pub fn len(&self) -> usize {
        self.val.len()
    }
}

impl<K> Index<usize> for Vector<K> {
    type Output = K;

    fn index(&self, idx: usize) -> &K {
        &self.val[idx]
    }
}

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
            .map(|(a, b)| *a + *b)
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
            .map(|(a, b)| *a - *b)
            .collect();

        Vector::from(val)
    }
}

/// * operator -> mul scalar to Vector<K>
impl<K> ops::Add<K> for Vector<K>
where
    K: ops::Mul<Output = K> + Copy,
{
    type Output = Self;

    fn add(self, rhs: K) -> Self::Output {
        let val: Vec<K> = self.val.iter().map(|a| *a * rhs).collect();

        Vector::from(val)
    }
}
