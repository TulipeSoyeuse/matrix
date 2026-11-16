use std::{
    iter::Sum,
    ops::{Add, Div, Mul, Sub},
};

use num::ToPrimitive;

use crate::vector::Vector;

/// exercice 01 -> linear combinaison beetween a list of Vector<K> and coefs
/// the two arguments must be of the same lengh by generic implementation constrains
#[allow(dead_code)]
pub fn linear_combination<K, const N: usize>(
    u: &[Vector<K>; N],
    coefs: &[K; N],
) -> Result<Vector<K>, &'static str>
where
    K: Copy + Mul<Output = K> + Add<Output = K>,
{
    if u.len() == 0 {
        Err("empty vector")
    } else {
        Ok(u.into_iter()
            .zip(coefs.iter())
            .map(|(v, &coef)| v * coef)
            .sum())
    }
}

#[allow(dead_code)]
/// exercice 2 -> linear interpolation
pub fn lerp<V>(u: V, v: V, t: f32) -> V
where
    V: Mul<f32, Output = V> + Add<Output = V>,
{
    u * (1. - t) + v * t
}

#[allow(dead_code)]
/// exercice 05 -> compute cosine between two vector `u` and `v`
pub fn angle_cos<K>(u: &Vector<K>, v: &Vector<K>) -> f32
where
    K: Copy + ToPrimitive + Mul<Output = K> + Sum + Div<Output = K>,
{
    (u * v).to_f32().expect("cannot convert to f32") / (u.norm() * v.norm())
}

#[allow(dead_code)]
/// exercice 06 -> compute cross product
pub fn cross_product<K>(u: &Vector<K>, v: &Vector<K>) -> Vector<K>
where
    K: Copy + ToPrimitive + Mul<Output = K> + Sum + Div<Output = K> + Sub<Output = K>,
{
    Vector::from([
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ])
}
