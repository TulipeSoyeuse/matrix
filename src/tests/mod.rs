#[cfg(test)]
mod struct_test {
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
    use approx::assert_relative_eq;

    use crate::functions::{angle_cos, cross_product, lerp, linear_combination};
    use crate::matrix::Matrix;
    use crate::vector::Vector;

    #[test]
    fn exercice00() {
        // vector
        // test 1
        {
            let u = Vector::from([2., 3.]);
            let v = Vector::from([5., 7.]);
            let w = Vector::from([7., 10.]); // result
            assert_eq!(u + v, w);
        }
        // test 2
        {
            let u = Vector::from([2., 3.]);
            let v = Vector::from([5., 7.]);
            let w = Vector::from([-3., -4.]); // result
            assert_eq!(u - v, w);
        }
        // test 3
        {
            let u = Vector::from([2., 3.]);
            let w = Vector::from([4., 6.]); // result
            assert_eq!(u * 2., w);
        }

        // matrix
        // test 1
        {
            let u = Matrix::from([[1., 2.], [3., 4.]]);
            let v = Matrix::from([[7., 4.], [-2., 2.]]);
            let w = Matrix::from([[8., 6.], [1., 6.]]); // result
            assert_eq!(u + v, w);
        }
        // test 2
        {
            let u = Matrix::from([[1., 2.], [3., 4.]]);
            let v = Matrix::from([[7., 4.], [-2., 2.]]);
            let w = Matrix::from([[-6., -2.], [5., 2.]]); // result
            assert_eq!(u - v, w);
        }
        // test 3
        {
            let u = Matrix::from([[1., 2.], [3., 4.]]);
            let w = Matrix::from([[2., 4.], [6., 8.]]); // result
            assert_eq!(u * 2., w);
        }
    }

    #[test]
    fn exercice01() {
        // test 1
        {
            let e1 = Vector::from([1., 0., 0.]);
            let e2 = Vector::from([0., 1., 0.]);
            let e3 = Vector::from([0., 0., 1.]);
            let v1 = Vector::from([1., 2., 3.]);
            let v2 = Vector::from([0., 10., -100.]);

            let w1 = Vector::from([10., -2., 0.5]); // result
            let w2 = Vector::from([10., 0., 230.]);

            assert_eq!(linear_combination(&[e1, e2, e3], &[10., -2., 0.5]), Ok(w1));
            assert_eq!(linear_combination(&[v1, v2], &[10., -2.]), Ok(w2));
        }
    }

    #[test]
    fn exercice02() {
        // test 1
        {
            assert_eq!(0., lerp(0., 1., 0.));
            assert_eq!(1., lerp(0., 1., 1.));
            assert_eq!(0.5, lerp(0., 1., 0.5));
            assert_eq!(27.3, lerp(21., 42., 0.3));
        }

        // test 2
        {
            let w1 = Vector::from([2.6, 1.3]);
            assert_eq!(
                w1,
                lerp(Vector::from([2., 1.]), Vector::from([4., 2.]), 0.3)
            );
        }

        // test 3
        {
            let w2 = Matrix::from([[11., 5.5], [16.5, 22.]]);
            assert_eq!(
                w2,
                lerp(
                    Matrix::from([[2., 1.], [3., 4.]]),
                    Matrix::from([[20., 10.], [30., 40.]]),
                    0.5
                )
            );
        }
    }

    #[test]
    fn exercice03() {
        // test 1
        {
            let u = Vector::from([0., 0.]);
            let v = Vector::from([1., 1.]);
            assert_eq!(0., u.dot(&v).unwrap());
        }

        // test 2
        {
            let u = Vector::from([1., 1.]);
            let v = Vector::from([1., 1.]);
            assert_eq!(2., u.dot(&v).unwrap());
        }

        // test 3
        {
            let u = Vector::from([-1., 6.]);
            let v = Vector::from([3., 2.]);
            assert_eq!(9., u.dot(&v).unwrap());
        }
    }

    #[test]
    fn exercice04() {
        // test 1
        {
            let u = Vector::from([0., 0., 0.]);
            assert_eq!(0., u.norm_1());
            assert_eq!(0., u.norm());
            assert_eq!(0., u.norm_inf());
        }

        // test 2
        {
            let u = Vector::from([1., 2., 3.]);
            assert_eq!(6., u.norm_1());
            assert_eq!(3.74165738, u.norm());
            assert_eq!(3., u.norm_inf());
        }

        // test 3
        {
            let u = Vector::from([-1., -2.]);
            assert_eq!(3., u.norm_1());
            assert_eq!(2.236067977, u.norm());
            assert_eq!(2., u.norm_inf());
        }
    }

    #[test]
    fn exercice05() {
        // test 1
        {
            let u = Vector::from([1., 0.]);
            let v = Vector::from([1., 0.]);
            assert_relative_eq!(1., angle_cos(&u, &v));
        }

        // test 2
        {
            let u = Vector::from([1., 0.]);
            let v = Vector::from([0., 1.]);
            assert_relative_eq!(0., angle_cos(&u, &v));
        }

        // test 3
        {
            let u = Vector::from([-1., 1.]);
            let v = Vector::from([1., -1.]);
            assert_relative_eq!(-1., angle_cos(&u, &v));
        }

        // test 4
        {
            let u = Vector::from([2., 1.]);
            let v = Vector::from([4., 2.]);
            assert_relative_eq!(1., angle_cos(&u, &v));
        }

        // test 5
        {
            let u = Vector::from([1., 2., 3.]);
            let v = Vector::from([4., 5., 6.]);
            assert_relative_eq!(0.974631846, angle_cos(&u, &v));
        }
        // relative 1.10e-16 tolerance
        assert_relative_eq!(0.0000000000000001, 0.);
    }

    #[test]
    fn exercice06() {
        // test 1
        {
            let u = Vector::from([0., 0., 1.]);
            let v = Vector::from([1., 0., 0.]);
            let w = Vector::from([0., 1., 0.]);
            assert_eq!(w, cross_product(&u, &v));
        }

        // test 2
        {
            let u = Vector::from([1., 2., 3.]);
            let v = Vector::from([4., 5., 6.]);
            let w = Vector::from([-3., 6., -3.]);
            assert_eq!(w, cross_product(&u, &v));
        }

        // test 3
        {
            let u = Vector::from([4., 2., -3.]);
            let v = Vector::from([-2., -5., 16.]);
            let w = Vector::from([17., -58., -16.]);
            assert_eq!(w, cross_product(&u, &v));
        }
    }
}
