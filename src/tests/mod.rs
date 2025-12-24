#[cfg(test)]
mod struct_test {
    use crate::matrix::Matrix;
    use crate::vector::Vector;

    #[test]
    fn vector_declaration() {
        let v = Vector::from([1., 2., 3.]);
        assert_eq!(v.len(), 3);
        assert_eq!(v[0], 1.);
        assert_eq!(v[1], 2.);
        assert_eq!(v[2], 3.);
    }
}

#[cfg(test)]
mod exe {
    use crate::matrix::Matrix;
    use crate::vector::Vector;
    use std::ops::{Add, Sub};

    #[test]
    fn exercice1() {
        let u = Vector::from([2., 3.]);
        let v = Vector::from([5., 7.]);
        let w = u.add(v);
        println!("{}", w);
        // [7.0]
        // [10.0]
        assert_eq!(w[0], 7.);
        assert_eq!(w[1], 10.);
        let u = Vector::from([2., 3.]);
        let v = Vector::from([5., 7.]);
        let w = u.sub(v);
        println!("{}", w);
        // [-3.0]
        // [-4.0]
        assert_eq!(w[0], -3.);
        assert_eq!(w[1], -4.);
        // let mut u = Vector::from([2., 3.]);
        // u.scl(2.);
        // println!("{}", u);
        // [4.0]
        // [6.0]

        let mut u = Matrix::from([
                                1., 2.
                                3., 4.
                                ]);
    }
}
