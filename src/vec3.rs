use std::clone::Clone;
use std::fmt;
use std::marker::Copy;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

#[derive(Clone, Copy)]
pub struct Vec3 {
    pub i: f64,
    pub j: f64,
    pub k: f64,
}

impl Vec3 {
    const F64_TO_I32: f64 = 255.99;

    pub fn new(x: f64, y: f64, z: f64) -> Vec3 {
        Vec3 { i: x, j: y, k: z }
    }
}

#[allow(unused)]
pub trait Vector {
    fn dot(&self, other: Vec3) -> f64;
    fn cross(&self, other: Vec3) -> Vec3;
    fn length(&self) -> f64;
    fn normalized(&self) -> Vec3;
}

impl Vector for Vec3 {
    fn dot(&self, other: Vec3) -> f64 {
        self.i * other.i + self.j * other.j + self.k * other.k
    }

    fn cross(&self, other: Vec3) -> Vec3 {
        Vec3::new(
            self.j * other.k - self.k * other.j,
            self.k * other.i - self.i * other.k,
            self.i * other.j - self.j * other.i,
        )
    }

    fn length(&self) -> f64 {
        self.dot(*self).sqrt()
    }

    fn normalized(&self) -> Vec3 {
        *self / self.length()
    }
}

impl Add for Vec3 {
    type Output = Vec3;

    fn add(self, other: Vec3) -> Vec3 {
        Vec3::new(self.i + other.i, self.j + other.j, self.k + other.k)
    }
}

impl AddAssign for Vec3 {
    fn add_assign(&mut self, other: Self) {
        self.i += other.i;
        self.j += other.j;
        self.k += other.k;
    }
}

impl Sub for Vec3 {
    type Output = Vec3;

    fn sub(self, other: Vec3) -> Vec3 {
        Vec3::new(self.i - other.i, self.j - other.j, self.k - other.k)
    }
}

impl SubAssign for Vec3 {
    fn sub_assign(&mut self, other: Self) {
        self.i -= other.i;
        self.j -= other.j;
        self.k -= other.k;
    }
}

impl<T> Div<T> for Vec3
where
    f64: Div<T, Output = f64>,
    T: Copy,
{
    type Output = Vec3;

    fn div(self, other: T) -> Vec3 {
        Vec3::new(self.i / other, self.j / other, self.k / other)
    }
}

impl<T> Mul<T> for Vec3
where
    f64: Mul<T, Output = f64>,
    T: Copy,
{
    type Output = Vec3;

    fn mul(self, other: T) -> Vec3 {
        Vec3::new(self.i * other, self.j * other, self.k * other)
    }
}

impl<T> MulAssign<T> for Vec3
where
    f64: Mul<T, Output = f64>,
    T: Copy,
{
    fn mul_assign(&mut self, other: T) {
        self.i = self.i * other;
        self.j = self.j * other;
        self.k = self.k * other;
    }
}

impl<T> DivAssign<T> for Vec3
where
    f64: Div<T, Output = f64>,
    T: Copy,
{
    fn div_assign(&mut self, other: T) {
        self.i = self.i / other;
        self.j = self.j / other;
        self.k = self.k / other;
    }
}

impl Neg for Vec3 {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Vec3::new(-self.i, -self.j, -self.k)
    }
}

impl fmt::Display for Vec3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {} {}",
            (self.i * Vec3::F64_TO_I32) as i32,
            (self.j * Vec3::F64_TO_I32) as i32,
            (self.k * Vec3::F64_TO_I32) as i32
        )
    }
}

// Color and Point are both examples of Vec3. We keep the conceptually seperate for readability, but
// we typically don't want to mix them up. For this project, we'll focus on keeping them simple.
#[allow(unused)]
pub type Color = Vec3;
#[allow(unused)]
pub type Point = Vec3;

#[cfg(test)]
mod tests {
    use crate::vec3::Vector;
    use approx::assert_relative_eq;

    use super::Vec3;

    #[test]
    fn test_vec3_addition() {
        let v1 = Vec3::new(1.0, 2.0, 3.0);
        let v2 = Vec3::new(4.0, 5.0, 6.0);
        let result = v1 + v2;

        assert_eq!(result.i, 5.0);
        assert_eq!(result.j, 7.0);
        assert_eq!(result.k, 9.0);
    }

    #[test]
    fn test_vec3_addition_assign() {
        let mut v1 = Vec3::new(1.0, 2.0, 3.0);
        let v2 = Vec3::new(4.0, 5.0, 6.0);
        v1 += v2;

        assert_eq!(v1.i, 5.0);
        assert_eq!(v1.j, 7.0);
        assert_eq!(v1.k, 9.0);
    }

    #[test]
    fn test_vec3_substitution() {
        let v1 = Vec3::new(1.0, 2.0, 3.0);
        let v2 = Vec3::new(4.0, 5.0, 6.0);
        let result = v1 - v2;

        assert_eq!(result.i, -3.0);
        assert_eq!(result.j, -3.0);
        assert_eq!(result.k, -3.0);
    }

    #[test]
    fn test_vec3_substitution_assign() {
        let mut v1 = Vec3::new(1.0, 2.0, 3.0);
        let v2 = Vec3::new(4.0, 5.0, 6.0);
        v1 -= v2;

        assert_eq!(v1.i, -3.0);
        assert_eq!(v1.j, -3.0);
        assert_eq!(v1.k, -3.0);
    }

    #[test]
    fn test_vec3_division() {
        let v1 = Vec3::new(1.0, 2.0, 3.0);
        let result = v1 / 2.0;

        assert_eq!(result.i, 0.5);
        assert_eq!(result.j, 1.0);
        assert_eq!(result.k, 1.5);
    }

    #[test]
    fn test_vec3_division_assign() {
        let mut v1 = Vec3::new(1.0, 2.0, 3.0);
        v1 /= 2.0;

        assert_eq!(v1.i, 0.5);
        assert_eq!(v1.j, 1.0);
        assert_eq!(v1.k, 1.5);
    }

    #[test]
    fn test_vec3_multiplication() {
        let v1 = Vec3::new(1.0, 2.0, 3.0);
        let result = v1 * 2.0;

        assert_eq!(result.i, 2.0);
        assert_eq!(result.j, 4.0);
        assert_eq!(result.k, 6.0);
    }

    #[test]
    fn test_vec3_multiplication_assign() {
        let mut v1 = Vec3::new(1.0, 2.0, 3.0);
        v1 *= 2.0;

        assert_eq!(v1.i, 2.0);
        assert_eq!(v1.j, 4.0);
        assert_eq!(v1.k, 6.0);
    }

    #[test]
    fn test_vec3_dot() {
        let v1 = Vec3::new(1.0, 2.0, 3.0);
        let result = v1.dot(v1);

        assert_eq!(result, 14.0);
    }

    #[test]
    fn test_vec3_cross() {
        let v1 = Vec3::new(1.0, 2.0, 3.0);
        let v2 = Vec3::new(5.0, 9.0, 2.0);
        let result = v1.cross(v2);

        assert_eq!(result.i, -23.0);
        assert_eq!(result.j, 13.0);
        assert_eq!(result.k, -1.0);
    }

    #[test]
    fn test_vec3_length() {
        let v1 = Vec3::new(3.0, 4.0, 0.0);
        let result = v1.length();

        assert_eq!(result, 5.0);
    }

    #[test]
    fn test_vec3_normalized() {
        let v = Vec3::new(3.0, 4.0, 0.0);
        let n = v.normalized();

        assert_relative_eq!(n.length(), 1.0, epsilon = 1e-10);
        assert_relative_eq!(n.i, 0.6, epsilon = 1e-10);
        assert_relative_eq!(n.j, 0.8, epsilon = 1e-10);
        assert_relative_eq!(n.k, 0.0, epsilon = 1e-10);
    }

    #[test]
    fn test_vec3_neg() {
        let v1 = Vec3::new(1.0, 2.0, 3.0);
        let result = -v1;

        assert_eq!(result.i, -1.0);
        assert_eq!(result.j, -2.0);
        assert_eq!(result.k, -3.0);
    }
}
