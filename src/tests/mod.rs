#[cfg(test)]
mod struct_test {
    use crate::{matrix::Matrix, vector::Vector};

    #[test]
    fn vector_declaration() {
        let v = Vector::from([1., 2., 3.]);
        assert_eq!(v.len(), 3);
        assert_eq!(v[0], 1.);
        assert_eq!(v[1], 2.);
        assert_eq!(v[2], 3.);
    }

    #[test]
    fn identity() {
        //test 1
        {
            let u: Matrix<f32> = Matrix::identity(3);
            let v = Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
            assert_eq!(u, v);
        }

        //test 2
        {
            let u: Matrix<f32> = Matrix::identity(5);
            let v = Matrix::from([
                [1., 0., 0., 0., 0.],
                [0., 1., 0., 0., 0.],
                [0., 0., 1., 0., 0.],
                [0., 0., 0., 1., 0.],
                [0., 0., 0., 0., 1.],
            ]);
            assert_eq!(u, v);
        }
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

    #[test]
    fn exercice07() {
        // vec * matrix 1
        {
            let u = Matrix::from([[1., 0.], [0., 1.]]);
            let v = Vector::from([4., 2.]);
            assert_eq!(&u * &v, v)
        }

        // vec * matrix 2
        {
            let u = Matrix::from([[2., 0.], [0., 2.]]);
            let v = Vector::from([4., 2.]);
            let w = Vector::from([8., 4.]);
            assert_eq!(&u * &v, w)
        }

        // vec * matrix 3
        {
            let u = Matrix::from([[2., -2.], [-2., 2.]]);
            let v = Vector::from([4., 2.]);
            let w = Vector::from([4., -4.]);
            assert_eq!(&u * &v, w)
        }

        // matrix * matrix 1
        {
            let u = Matrix::from([[1., 0.], [0., 1.]]);
            let v = Matrix::from([[1., 0.], [0., 1.]]);
            let w = Matrix::from([[1., 0.], [0., 1.]]);
            assert_eq!(u * v, w);
        }

        // matrix * matrix 2
        {
            let u = Matrix::from([[1., 0.], [0., 1.]]);
            let v = Matrix::from([[2., 1.], [4., 2.]]);
            let w = Matrix::from([[2., 1.], [4., 2.]]);
            assert_eq!(u * v, w);
        }

        // matrix * matrix 3
        {
            let u = Matrix::from([[3., -5.], [6., 8.]]);
            let v = Matrix::from([[2., 1.], [4., 2.]]);
            let w = Matrix::from([[-14., -7.], [44., 22.]]);
            assert_eq!(u * v, w);
        }
    }

    #[test]
    fn exercice08() {
        // test 1
        {
            let u = Matrix::from([[1., 0.], [0., 1.]]);
            assert_eq!(u.trace(), 2.0);
        }

        // test 2
        {
            let u = Matrix::from([[2., -5., 0.], [4., 3., 7.], [-2., 3., 4.]]);
            assert_eq!(u.trace(), 9.0);
        }

        // test 3
        {
            let u = Matrix::from([[-2., -8., 4.], [1., -23., 4.], [0., 6., 4.]]);
            assert_eq!(u.trace(), -21.0);
        }
    }

    #[test]
    fn exercice09() {
        // test 1
        {
            let u = Matrix::from([[1., 2.], [3., 4.]]);
            let w = Matrix::from([[1., 3.], [2., 4.]]);
            assert_eq!(u.transpose(), w);
        }

        // test 2
        {
            let u = Matrix::from([[1., 2.], [3., 4.], [5., 6.], [7., 8.]]);
            let w = Matrix::from([[1., 3., 5., 7.], [2., 4., 6., 8.]]);
            assert_eq!(u.transpose(), w);
        }

        //test 3
        {
            let u = Matrix::from([
                [4., 24., -5., 15., 0., 5.],
                [6., 7., -1., -5., -2., -4.],
                [19., -12., -2., 5., 8., 4.],
                [-4., 3., 7., 6., -14., 9.],
            ]);
            let w = Matrix::from([
                [4., 6., 19., -4.],
                [24., 7., -12., 3.],
                [-5., -1., -2., 7.],
                [15., -5., 5., 6.],
                [0., -2., 8., -14.],
                [5., -4., 4., 9.],
            ]);
            assert_eq!(u.transpose(), w);
        }
    }

    #[test]
    fn exercice10() {
        // test 1
        {
            let u = Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
            let w = Matrix::from([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);

            assert_eq!(u.row_echelon(), w);
        }

        // test 2
        {
            let u = Matrix::from([[1., 2.], [3., 4.]]);
            let w = Matrix::from([[1.0, 0.0], [0.0, 1.0]]);
            assert_eq!(u.row_echelon(), w);
        }

        // test 3
        {
            let u = Matrix::from([[1., 2.], [2., 4.]]);
            let w = Matrix::from([[1.0, 2.0], [0.0, 0.0]]);
            assert_eq!(u.row_echelon(), w);
        }

        // test 4
        {
            let u: Matrix<f32> = Matrix::from([
                [8., 5., -2., 4., 28.],
                [4., 2.5, 20., 4., -4.],
                [8., 5., 1., 4., 17.],
            ]);
            let w: Matrix<f32> = Matrix::from([
                [1.0, 0.625, 0.0, 0.0, -12.1666667],
                [0.0, 0.0, 1.0, 0.0, -3.6666667],
                [0.0, 0.0, 0.0, 1.0, 29.5],
            ]);
            assert_relative_eq!(u.row_echelon(), w, epsilon = 1e-6);
        }

        // test 5
        {
            let u: Matrix<f32> = Matrix::from([
                [3., 0., -3., 6.],
                [2., 0., -4., 2.],
                [0., 1., 1., 3.],
                [1., 1., -2., 1.],
            ]);
            let w: Matrix<f32> = Matrix::from([
                [1., 0., 0., 0.],
                [0., 1., 0., 0.],
                [0., 0., 1., 0.],
                [0., 0., 0., 1.],
            ]);
            assert_relative_eq!(u.row_echelon(), w, epsilon = 1e-6);
        }
    }

    #[test]
    fn exercice11() {
        // test 2x2
        {
            let u = Matrix::from([[1., -1.], [-1., 1.]]);
            assert_eq!(u.determinant(), 0.);
        }

        // test 3x3 1
        {
            let u = Matrix::from([[2., 0., 0.], [0., 2., 0.], [0., 0., 2.]]);
            assert_eq!(u.determinant(), 8.);
        }

        // test 3x3 2
        {
            let u = Matrix::from([[1., 2., 3.], [4., 5., 6.], [7., 8., 9.]]);
            assert_eq!(u.determinant(), 0.);
        }

        // test 3x3 3
        {
            let u = Matrix::from([[8., 5., -2.], [4., 7., 20.], [7., 6., 1.]]);
            assert_eq!(u.determinant(), -174.);
        }

        // test 4x4 1
        {
            let u = Matrix::from([
                [8., 5., -2., 4.],
                [4., 2.5, 20., 4.],
                [8., 5., 1., 4.],
                [28., -4., 17., 1.],
            ]);
            assert_eq!(u.determinant(), 1032.);
        }

        // test 4x4 2
        {
            let u = Matrix::from([
                [4., -2., 7., 8.],
                [12., 9., -15., 0.],
                [7., -3., -21., 14.],
                [7., -3., 2., -8.],
            ]);
            assert_eq!(u.determinant(), 41202.);
        }
    }

    #[test]
    fn exercice12() {
        // test 1
        {
            let u = Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
            let w = Matrix::from([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);

            assert_eq!(u.inverse(), Ok(w));
        }
        // test 2
        {
            let u = Matrix::from([[2., 0., 0.], [0., 2., 0.], [0., 0., 2.]]);
            let w = Matrix::from([[0.5, 0.0, 0.0], [0.0, 0.5, 0.0], [0.0, 0.0, 0.5]]);

            assert_eq!(u.inverse(), Ok(w));
        }

        // test 3
        {
            let u = Matrix::from([[8., 5., -2.], [4., 7., 20.], [7., 6., 1.]]);
            let w = Matrix::from([
                [0.649425287, 0.097701149, -0.655172414],
                [-0.781609195, -0.126436782, 0.965517241],
                [0.143678161, 0.074712644, -0.206896552],
            ]);
            assert_relative_eq!(u.inverse().unwrap(), w, epsilon = 1e-6);
        }

        // test 4
        {
            let u = Matrix::from([
                [8., 1., -2., 5.],
                [-3., 1., 0., -3.],
                [7., -1., 3., 4.],
                [1., -1., -2., 5.],
            ]);
            let w: Matrix<f32> = Matrix::from([
                [2. / 23., -1. / 2., -3. / 23., -13. / 46.],
                [9. / 46., 7. / 4., 21. / 46., 45. / 92.],
                [-5. / 46., 3. / 4., 19. / 46., 21. / 92.],
                [-1. / 46., 3. / 4., 13. / 46., 41. / 92.],
            ]);
            assert_relative_eq!(u.inverse().unwrap(), w);
        }
    }

    #[test]
    fn exercice13() {
        // test 1
        {
            let u = Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
            assert_eq!(u.rank(), 3);
        }
        // test 2
        {
            let u = Matrix::from([[1., 2., 0., 0.], [2., 4., 0., 0.], [-1., 2., 1., 1.]]);
            assert_eq!(u.rank(), 2);
        }
        // test 3
        {
            let u = Matrix::from([[8., 5., -2.], [4., 7., 20.], [7., 6., 1.], [21., 18., 7.]]);
            assert_eq!(u.rank(), 3);
        }
    }
}

// tests from the evaluation scale
#[cfg(test)]
mod eval {
    use approx::assert_relative_eq;

    use crate::functions::{angle_cos, cross_product, lerp, linear_combination};
    use crate::matrix::Matrix;
    use crate::vector::Vector;

    #[test]
    fn exercice00() {
        // vector add
        // test 1
        {
            let u = Vector::from([0., 0.]);
            let v = Vector::from([0., 0.]);
            let w = Vector::from([0., 0.]); // result
            assert_eq!(u + v, w);
        }
        // test 2
        {
            let u = Vector::from([1., 0.]);
            let v = Vector::from([0., 1.]);
            let w = Vector::from([1., 1.]); // result
            assert_eq!(u + v, w);
        }
        // test 3
        {
            let u = Vector::from([1., 1.]);
            let v = Vector::from([1., 1.]);
            let w = Vector::from([2., 2.]); // result
            assert_eq!(u + v, w);
        }
        // test 4
        {
            let u = Vector::from([21., 21.]);
            let v = Vector::from([21., 21.]);
            let w = Vector::from([42., 42.]); // result
            assert_eq!(u + v, w);
        }
        // test 5
        {
            let u = Vector::from([-21., 21.]);
            let v = Vector::from([21., -21.]);
            let w = Vector::from([0., 0.]); // result
            assert_eq!(u + v, w);
        }
        // test 6
        {
            let u = Vector::from([0., 1., 2., 3., 4., 5., 6., 7., 8., 9.]);
            let v = Vector::from([9., 8., 7., 6., 5., 4., 3., 2., 1., 0.]);
            let w = Vector::from([9., 9., 9., 9., 9., 9., 9., 9., 9., 9.]); // result
            assert_eq!(u + v, w);
        }

        // matrix add
        // test 1
        {
            let u = Matrix::from([[0., 0.], [0., 0.]]);
            let v = Matrix::from([[0., 0.], [0., 0.]]);
            let w = Matrix::from([[0., 0.], [0., 0.]]); // result
            assert_eq!(u + v, w);
        }
        // test 2
        {
            let u = Matrix::from([[1., 0.], [0., 1.]]);
            let v = Matrix::from([[0., 0.], [0., 0.]]);
            let w = Matrix::from([[1., 0.], [0., 1.]]); // result
            assert_eq!(u + v, w);
        }
        // test 3
        {
            let u = Matrix::from([[1., 1.], [1., 1.]]);
            let v = Matrix::from([[1., 1.], [1., 1.]]);
            let w = Matrix::from([[2., 2.], [2., 2.]]); // result
            assert_eq!(u + v, w);
        }
        // test 4
        {
            let u = Matrix::from([[21., 21.], [21., 21.]]);
            let v = Matrix::from([[21., 21.], [21., 21.]]);
            let w = Matrix::from([[42., 42.], [42., 42.]]); // result
            assert_eq!(u + v, w);
        }

        // vector sub
        // test 1
        {
            let u = Vector::from([0., 0.]);
            let v = Vector::from([0., 0.]);
            let w = Vector::from([0., 0.]); // result
            assert_eq!(u - v, w);
        }
        // test 2
        {
            let u = Vector::from([1., 0.]);
            let v = Vector::from([0., 1.]);
            let w = Vector::from([1., -1.]); // result
            assert_eq!(u - v, w);
        }
        // test 3
        {
            let u = Vector::from([1., 1.]);
            let v = Vector::from([1., 1.]);
            let w = Vector::from([0., 0.]); // result
            assert_eq!(u - v, w);
        }
        // test 4
        {
            let u = Vector::from([21., 21.]);
            let v = Vector::from([21., 21.]);
            let w = Vector::from([0., 0.]); // result
            assert_eq!(u - v, w);
        }
        // test 5
        {
            let u = Vector::from([-21., 21.]);
            let v = Vector::from([21., -21.]);
            let w = Vector::from([-42., 42.]); // result
            assert_eq!(u - v, w);
        }
        // test 6
        {
            let u = Vector::from([0., 1., 2., 3., 4., 5., 6., 7., 8., 9.]);
            let v = Vector::from([9., 8., 7., 6., 5., 4., 3., 2., 1., 0.]);
            let w = Vector::from([-9., -7., -5., -3., -1., 1., 3., 5., 7., 9.]); // result
            assert_eq!(u - v, w);
        }

        // matrix sub
        // test 1
        {
            let u = Matrix::from([[0., 0.], [0., 0.]]);
            let v = Matrix::from([[0., 0.], [0., 0.]]);
            let w = Matrix::from([[0., 0.], [0., 0.]]); // result
            assert_eq!(u - v, w);
        }
        // test 2
        {
            let u = Matrix::from([[1., 0.], [0., 1.]]);
            let v = Matrix::from([[0., 0.], [0., 0.]]);
            let w = Matrix::from([[1., 0.], [0., 1.]]); // result
            assert_eq!(u - v, w);
        }
        // test 3
        {
            let u = Matrix::from([[1., 1.], [1., 1.]]);
            let v = Matrix::from([[1., 1.], [1., 1.]]);
            let w = Matrix::from([[0., 0.], [0., 0.]]); // result
            assert_eq!(u - v, w);
        }
        // test 4
        {
            let u = Matrix::from([[21., 21.], [21., 21.]]);
            let v = Matrix::from([[21., 21.], [21., 21.]]);
            let w = Matrix::from([[0., 0.], [0., 0.]]); // result
            assert_eq!(u - v, w);
        }

        // vector scale
        // test 1
        {
            let u = Vector::from([0., 0.]);
            let w = Vector::from([0., 0.]); // result
            assert_eq!(u * 1., w);
        }
        // test 2
        {
            let u = Vector::from([1., 0.]);
            let w = Vector::from([1., 0.]); // result
            assert_eq!(u * 1., w);
        }
        // test 3
        {
            let u = Vector::from([1., 1.]);
            let w = Vector::from([2., 2.]); // result
            assert_eq!(u * 2., w);
        }
        // test 4
        {
            let u = Vector::from([21., 21.]);
            let w = Vector::from([42., 42.]); // result
            assert_eq!(u * 2., w);
        }
        // test 5
        {
            let u = Vector::from([42., 42.]);
            let w = Vector::from([21., 21.]); // result
            assert_eq!(u * 0.5, w);
        }

        // matrix scale
        // test 1
        {
            let u = Matrix::from([[0., 0.], [0., 0.]]);
            let w = Matrix::from([[0., 0.], [0., 0.]]); // result
            assert_eq!(u * 0., w);
        }
        // test 2
        {
            let u = Matrix::from([[1., 0.], [0., 1.]]);
            let w = Matrix::from([[1., 0.], [0., 1.]]); // result
            assert_eq!(u * 1., w);
        }
        // test 3
        {
            let u = Matrix::from([[1., 2.], [3., 4.]]);
            let w = Matrix::from([[2., 4.], [6., 8.]]); // result
            assert_eq!(u * 2., w);
        }
        // test 4
        {
            let u = Matrix::from([[21., 21.], [21., 21.]]);
            let w = Matrix::from([[10.5, 10.5], [10.5, 10.5]]); // result
            assert_eq!(u * 0.5, w);
        }
    }

    #[test]
    fn exercice01() {
        // test 1
        {
            let v = Vector::from([-42., 42.]);
            let w = Vector::from([42., -42.]); // result
            assert_eq!(linear_combination(&[v], &[-1.]), Ok(w));
        }
        // test 2
        {
            let v1 = Vector::from([-42.]);
            let v2 = Vector::from([-42.]);
            let v3 = Vector::from([-42.]);
            let w = Vector::from([0.]); // result
            assert_eq!(linear_combination(&[v1, v2, v3], &[-1., 1., 0.]), Ok(w));
        }
        // test 3
        {
            let v1 = Vector::from([-42., 42.]);
            let v2 = Vector::from([1., 3.]);
            let v3 = Vector::from([10., 20.]);
            let w = Vector::from([-62., -8.]); // result
            assert_eq!(linear_combination(&[v1, v2, v3], &[1., -10., -1.]), Ok(w));
        }
        // test 4
        {
            let v1 = Vector::from([-42., 100., -69.5]);
            let v2 = Vector::from([1., 3., 5.]);
            let w = Vector::from([-52., 70., -119.5]); // result
            assert_eq!(linear_combination(&[v1, v2], &[1., -10.]), Ok(w));
        }
    }

    #[test]
    fn exercice02() {
        // test 1
        {
            assert_eq!(0., lerp(0., 1., 0.));
            assert_eq!(1., lerp(0., 1., 1.));
            assert_eq!(21., lerp(0., 42., 0.5));
            assert_eq!(0., lerp(-42., 42., 0.5));
        }

        // test 2
        {
            let w = Vector::from([0., 0.]); // result
            assert_eq!(
                w,
                lerp(Vector::from([-42., 42.]), Vector::from([42., -42.]), 0.5)
            );
        }
    }

    #[test]
    fn exercice03() {
        // test 1
        {
            let u = Vector::from([0., 0.]);
            let v = Vector::from([0., 0.]);
            assert_eq!(0., u.dot(&v).unwrap());
        }

        // test 2
        {
            let u = Vector::from([1., 0.]);
            let v = Vector::from([0., 0.]);
            assert_eq!(0., u.dot(&v).unwrap());
        }

        // test 3
        {
            let u = Vector::from([1., 0.]);
            let v = Vector::from([1., 0.]);
            assert_eq!(1., u.dot(&v).unwrap());
        }

        // test 4
        {
            let u = Vector::from([1., 0.]);
            let v = Vector::from([0., 1.]);
            assert_eq!(0., u.dot(&v).unwrap());
        }

        // test 5
        {
            let u = Vector::from([1., 1.]);
            let v = Vector::from([1., 1.]);
            assert_eq!(2., u.dot(&v).unwrap());
        }

        // test 6
        {
            let u = Vector::from([4., 2.]);
            let v = Vector::from([2., 1.]);
            assert_eq!(10., u.dot(&v).unwrap());
        }
    }

    #[test]
    fn exercice04() {
        // euclidean norm
        // test 1
        {
            let u = Vector::from([0.]);
            assert_eq!(0., u.norm());
        }
        // test 2
        {
            let u = Vector::from([1.]);
            assert_eq!(1., u.norm());
        }
        // test 3
        {
            let u = Vector::from([0., 0.]);
            assert_eq!(0., u.norm());
        }
        // test 4
        {
            let u = Vector::from([1., 0.]);
            assert_eq!(1., u.norm());
        }
        // test 5
        {
            let u = Vector::from([2., 1.]);
            assert_relative_eq!(2.236067977, u.norm(), epsilon = 1e-9);
        }
        // test 6
        {
            let u = Vector::from([4., 2.]);
            assert_relative_eq!(4.472135955, u.norm(), epsilon = 1e-9);
        }
        // test 7
        {
            let u = Vector::from([-4., -2.]);
            assert_relative_eq!(4.472135955, u.norm(), epsilon = 1e-9);
        }

        // manhattan norm
        // test 1
        {
            let u = Vector::from([0.]);
            assert_eq!(0., u.norm_1());
        }
        // test 2
        {
            let u = Vector::from([1.]);
            assert_eq!(1., u.norm_1());
        }
        // test 3
        {
            let u = Vector::from([0., 0.]);
            assert_eq!(0., u.norm_1());
        }
        // test 4
        {
            let u = Vector::from([1., 0.]);
            assert_eq!(1., u.norm_1());
        }
        // test 5
        {
            let u = Vector::from([2., 1.]);
            assert_eq!(3., u.norm_1());
        }
        // test 6
        {
            let u = Vector::from([4., 2.]);
            assert_eq!(6., u.norm_1());
        }
        // test 7
        {
            let u = Vector::from([-4., -2.]);
            assert_eq!(6., u.norm_1());
        }

        // supremum norm
        // test 1
        {
            let u = Vector::from([0., 0.]);
            assert_eq!(0., u.norm_inf());
        }
        // test 2
        {
            let u = Vector::from([2., 1.]);
            assert_eq!(2., u.norm_inf());
        }
        // test 3
        {
            let u = Vector::from([-4., -2.]);
            assert_eq!(4., u.norm_inf());
        }
        // test 4
        {
            let u = Vector::from([1., -3., 7., 2.]);
            assert_eq!(7., u.norm_inf());
        }
    }

    #[test]
    fn exercice05() {
        // test 1
        {
            let u = Vector::from([1., 0.]);
            let v = Vector::from([0., 1.]);
            assert_relative_eq!(0., angle_cos(&u, &v), epsilon = 1e-9);
            assert_relative_eq!(0., angle_cos(&v, &u), epsilon = 1e-9);
        }

        // test 2
        {
            let u = Vector::from([8., 7.]);
            let v = Vector::from([3., 2.]);
            assert_relative_eq!(0.9914542955425437, angle_cos(&u, &v), epsilon = 1e-9);
            assert_relative_eq!(0.9914542955425437, angle_cos(&v, &u), epsilon = 1e-9);
        }

        // test 3
        {
            let u = Vector::from([1., 1.]);
            let v = Vector::from([1., 1.]);
            assert_relative_eq!(1., angle_cos(&u, &v), epsilon = 1e-9);
            assert_relative_eq!(1., angle_cos(&v, &u), epsilon = 1e-9);
        }

        // test 4
        {
            let u = Vector::from([4., 2.]);
            let v = Vector::from([1., 1.]);
            assert_relative_eq!(0.9486832980505138, angle_cos(&u, &v), epsilon = 1e-9);
            assert_relative_eq!(0.9486832980505138, angle_cos(&v, &u), epsilon = 1e-9);
        }

        // test 5
        {
            let u = Vector::from([-7., 3.]);
            let v = Vector::from([6., 4.]);
            assert_relative_eq!(-0.5462677805469223, angle_cos(&u, &v), epsilon = 1e-9);
            assert_relative_eq!(-0.5462677805469223, angle_cos(&v, &u), epsilon = 1e-9);
        }
    }

    #[test]
    fn exercice06() {
        // test 1
        {
            let u = Vector::from([0., 0., 0.]);
            let v = Vector::from([0., 0., 0.]);
            let w = Vector::from([0., 0., 0.]);
            assert_eq!(w, cross_product(&u, &v));
        }

        // test 2
        {
            let u = Vector::from([1., 0., 0.]);
            let v = Vector::from([0., 0., 0.]);
            let w = Vector::from([0., 0., 0.]);
            assert_eq!(w, cross_product(&u, &v));
        }

        // test 3
        {
            let u = Vector::from([1., 0., 0.]);
            let v = Vector::from([0., 1., 0.]);
            let w = Vector::from([0., 0., 1.]);
            assert_eq!(w, cross_product(&u, &v));
        }

        // test 4
        {
            let u = Vector::from([8., 7., -4.]);
            let v = Vector::from([3., 2., 1.]);
            let w = Vector::from([15., -20., -5.]);
            assert_eq!(w, cross_product(&u, &v));
        }

        // test 5
        {
            let u = Vector::from([1., 1., 1.]);
            let v = Vector::from([0., 0., 0.]);
            let w = Vector::from([0., 0., 0.]);
            assert_eq!(w, cross_product(&u, &v));
        }

        // test 6
        {
            let u = Vector::from([1., 1., 1.]);
            let v = Vector::from([1., 1., 1.]);
            let w = Vector::from([0., 0., 0.]);
            assert_eq!(w, cross_product(&u, &v));
        }
    }

    #[test]
    fn exercice07() {
        // vec * matrix 1
        {
            let u = Matrix::from([[0., 0.], [0., 0.]]);
            let v = Vector::from([4., 2.]);
            let w = Vector::from([0., 0.]);
            assert_eq!(&u * &v, w)
        }

        // vec * matrix 2
        {
            let u = Matrix::from([[0., 0.], [0., 0.]]);
            let v = Vector::from([-3., 7.]);
            let w = Vector::from([0., 0.]);
            assert_eq!(&u * &v, w)
        }

        // vec * matrix 3
        {
            let u = Matrix::from([[1., 0.], [0., 1.]]);
            let v = Vector::from([4., 2.]);
            assert_eq!(&u * &v, v)
        }

        // vec * matrix 4
        {
            let u = Matrix::from([[1., 0.], [0., 1.]]);
            let v = Vector::from([-3., 7.]);
            assert_eq!(&u * &v, v)
        }

        // vec * matrix 5
        {
            let u = Matrix::from([[1., 1.], [1., 1.]]);
            let v = Vector::from([4., 2.]);
            let w = Vector::from([6., 6.]);
            assert_eq!(&u * &v, w)
        }

        // vec * matrix 6
        {
            let u = Matrix::from([[2., 0.], [0., 2.]]);
            let v = Vector::from([2., 1.]);
            let w = Vector::from([4., 2.]);
            assert_eq!(&u * &v, w)
        }

        // vec * matrix 7
        {
            let u = Matrix::from([[0.5, 0.], [0., 0.5]]);
            let v = Vector::from([4., 2.]);
            let w = Vector::from([2., 1.]);
            assert_eq!(&u * &v, w)
        }
    }

    #[test]
    fn exercice08() {
        // test 1
        {
            let u = Matrix::from([[0., 0.], [0., 0.]]);
            assert_eq!(u.trace(), 0.0);
        }

        // test 2
        {
            let u = Matrix::from([[1., 0.], [0., 1.]]);
            assert_eq!(u.trace(), 2.0);
        }

        // test 3
        {
            let u = Matrix::from([[1., 2.], [3., 4.]]);
            assert_eq!(u.trace(), 5.0);
        }

        // test 4
        {
            let u = Matrix::from([[8., -7.], [4., 2.]]);
            assert_eq!(u.trace(), 10.0);
        }

        // test 5
        {
            let u = Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
            assert_eq!(u.trace(), 3.0);
        }
    }

    #[test]
    fn exercice09() {
        // test 1
        {
            let u = Matrix::from([[0., 0.], [0., 0.]]);
            let w = Matrix::from([[0., 0.], [0., 0.]]);
            assert_eq!(u.transpose(), w);
        }

        // test 2
        {
            let u = Matrix::from([[1., 0.], [0., 1.]]);
            let w = Matrix::from([[1., 0.], [0., 1.]]);
            assert_eq!(u.transpose(), w);
        }

        // test 3
        {
            let u = Matrix::from([[1., 2.], [3., 4.]]);
            let w = Matrix::from([[1., 3.], [2., 4.]]);
            assert_eq!(u.transpose(), w);
        }

        // test 4
        {
            let u = Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
            let w = Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
            assert_eq!(u.transpose(), w);
        }

        // test 5
        {
            let u = Matrix::from([[1., 2.], [3., 4.], [5., 6.]]);
            let w = Matrix::from([[1., 3., 5.], [2., 4., 6.]]);
            assert_eq!(u.transpose(), w);
        }
    }

    #[test]
    fn exercice10() {
        // test 1
        {
            let u: Matrix<f64> = Matrix::from([[0., 0.], [0., 0.]]);
            let w: Matrix<f64> = Matrix::from([[0., 0.], [0., 0.]]);
            assert_relative_eq!(u.row_echelon(), w, epsilon = 1e-9);
        }

        // test 2
        {
            let u: Matrix<f64> = Matrix::from([[1., 0.], [0., 1.]]);
            let w: Matrix<f64> = Matrix::from([[1., 0.], [0., 1.]]);
            assert_relative_eq!(u.row_echelon(), w, epsilon = 1e-9);
        }

        // test 3
        {
            let u: Matrix<f64> = Matrix::from([[4., 2.], [2., 1.]]);
            let w: Matrix<f64> = Matrix::from([[1., 0.5], [0., 0.]]);
            assert_relative_eq!(u.row_echelon(), w, epsilon = 1e-9);
        }

        // test 4
        {
            let u: Matrix<f64> = Matrix::from([[-7., 2.], [4., 8.]]);
            let w: Matrix<f64> = Matrix::from([[1., 0.], [0., 1.]]);
            assert_relative_eq!(u.row_echelon(), w, epsilon = 1e-9);
        }

        // test 5
        {
            let u: Matrix<f64> = Matrix::from([[1., 2.], [4., 8.]]);
            let w: Matrix<f64> = Matrix::from([[1., 2.], [0., 0.]]);
            assert_relative_eq!(u.row_echelon(), w, epsilon = 1e-9);
        }
    }

    #[test]
    fn exercice11() {
        // test 1
        {
            let u = Matrix::from([[0., 0.], [0., 0.]]);
            assert_relative_eq!(u.determinant(), 0., epsilon = 1e-9);
        }

        // test 2
        {
            let u = Matrix::from([[1., 0.], [0., 1.]]);
            assert_relative_eq!(u.determinant(), 1., epsilon = 1e-9);
        }

        // test 3
        {
            let u = Matrix::from([[2., 0.], [0., 2.]]);
            assert_relative_eq!(u.determinant(), 4., epsilon = 1e-9);
        }

        // test 4
        {
            let u = Matrix::from([[1., 1.], [1., 1.]]);
            assert_relative_eq!(u.determinant(), 0., epsilon = 1e-9);
        }

        // test 5
        {
            let u = Matrix::from([[0., 1.], [1., 0.]]);
            assert_relative_eq!(u.determinant(), -1., epsilon = 1e-9);
        }

        // test 6
        {
            let u = Matrix::from([[1., 2.], [3., 4.]]);
            assert_relative_eq!(u.determinant(), -2., epsilon = 1e-9);
        }

        // test 7
        {
            let u = Matrix::from([[-7., 5.], [4., 6.]]);
            assert_relative_eq!(u.determinant(), -62., epsilon = 1e-9);
        }

        // test 8
        {
            let u = Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
            assert_relative_eq!(u.determinant(), 1., epsilon = 1e-9);
        }
    }

    #[test]
    fn exercice12() {
        // test 1
        {
            let u: Matrix<f64> = Matrix::from([[1., 0.], [0., 1.]]);
            let w: Matrix<f64> = Matrix::from([[1., 0.], [0., 1.]]);
            assert_relative_eq!(u.inverse().unwrap(), w, epsilon = 1e-9);
        }

        // test 2
        {
            let u: Matrix<f64> = Matrix::from([[2., 0.], [0., 2.]]);
            let w: Matrix<f64> = Matrix::from([[0.5, 0.], [0., 0.5]]);
            assert_relative_eq!(u.inverse().unwrap(), w, epsilon = 1e-9);
        }

        // test 3
        {
            let u: Matrix<f64> = Matrix::from([[0.5, 0.], [0., 0.5]]);
            let w: Matrix<f64> = Matrix::from([[2., 0.], [0., 2.]]);
            assert_relative_eq!(u.inverse().unwrap(), w, epsilon = 1e-9);
        }

        // test 4
        {
            let u: Matrix<f64> = Matrix::from([[0., 1.], [1., 0.]]);
            let w: Matrix<f64> = Matrix::from([[0., 1.], [1., 0.]]);
            assert_relative_eq!(u.inverse().unwrap(), w, epsilon = 1e-9);
        }

        // test 5
        {
            let u: Matrix<f64> = Matrix::from([[1., 2.], [3., 4.]]);
            let w: Matrix<f64> = Matrix::from([[-2., 1.], [1.5, -0.5]]);
            assert_relative_eq!(u.inverse().unwrap(), w, epsilon = 1e-9);
        }

        // test 6
        {
            let u: Matrix<f64> = Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
            let w: Matrix<f64> = Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
            assert_relative_eq!(u.inverse().unwrap(), w, epsilon = 1e-9);
        }
    }

    #[test]
    fn exercice13() {
        // test 1
        {
            let u = Matrix::from([[0., 0.], [0., 0.]]);
            assert_eq!(u.rank(), 0);
        }
        // test 2
        {
            let u = Matrix::from([[1., 0.], [0., 1.]]);
            assert_eq!(u.rank(), 2);
        }
        // test 3
        {
            let u = Matrix::from([[2., 0.], [0., 2.]]);
            assert_eq!(u.rank(), 2);
        }
        // test 4
        {
            let u = Matrix::from([[1., 1.], [1., 1.]]);
            assert_eq!(u.rank(), 1);
        }
        // test 5
        {
            let u = Matrix::from([[0., 1.], [1., 0.]]);
            assert_eq!(u.rank(), 2);
        }
        // test 6
        {
            let u = Matrix::from([[1., 2.], [3., 4.]]);
            assert_eq!(u.rank(), 2);
        }
        // test 7
        {
            let u = Matrix::from([[-7., 5.], [4., 6.]]);
            assert_eq!(u.rank(), 2);
        }
        // test 8
        {
            let u = Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
            assert_eq!(u.rank(), 3);
        }
    }
}
