use std::ops::Index;

#[derive(Debug, PartialEq, Eq)]
pub struct Matrix<K> {
    size_line: usize,
    size_col: usize,
    val: Vec<K>,
}

impl<K, L: Clone, const N: usize> From<[K; N]> for Matrix<K> {
    fn from(value: [L; N]) -> Self {
        Matrix {
            val: value.iter().map(|e| e.to_vec()).collect(),
            size_col: value[0].len(),
            size_line: value.len(),
        }
    }
}

impl<K: Clone> Matrix<K> {
    pub fn from(args: &[&[K]]) -> Self {}
}

impl<K> Index<(usize, usize)> for Matrix<K> {
    type Output = K;

    fn index(&self, idx: (usize, usize)) -> &K {
        &self.val[idx.0 + idx.1]
    }
}
