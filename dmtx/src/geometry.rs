use std::ops::{Add, AddAssign, Sub, SubAssign};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector2 {
    pub x: f64,
    pub y: f64,
}

impl Vector2 {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn magnitude(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    pub fn normalize(&self) -> Self {
        let m = self.magnitude();
        if m < 1e-9 {
            Self { x: 0.0, y: 0.0 }
        } else {
            Self {
                x: self.x / m,
                y: self.y / m,
            }
        }
    }

    pub fn dot(&self, other: &Self) -> f64 {
        self.x * other.x + self.y * other.y
    }

    pub fn cross(&self, other: &Self) -> f64 {
        self.x * other.y - self.y * other.x
    }

    pub fn scale(&self, s: f64) -> Self {
        Self {
            x: self.x * s,
            y: self.y * s,
        }
    }
}

impl Add for Vector2 {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Sub for Vector2 {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl AddAssign for Vector2 {
    fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;
    }
}

impl SubAssign for Vector2 {
    fn sub_assign(&mut self, other: Self) {
        self.x -= other.x;
        self.y -= other.y;
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matrix3 {
    pub data: [[f64; 3]; 3],
}

impl Default for Matrix3 {
    fn default() -> Self {
        Self::identity()
    }
}

impl Matrix3 {
    pub fn identity() -> Self {
        Self {
            data: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        }
    }

    pub fn translate(&mut self, tx: f64, ty: f64) {
        let mut m = Self::identity();
        m.data[0][2] = tx;
        m.data[1][2] = ty;
        self.multiply_by(&m);
    }

    pub fn rotate(&mut self, angle: f64) {
        let (sin_a, cos_a) = angle.sin_cos();
        let mut m = Self::identity();
        m.data[0][0] = cos_a;
        m.data[0][1] = -sin_a;
        m.data[1][0] = sin_a;
        m.data[1][1] = cos_a;
        self.multiply_by(&m);
    }

    pub fn scale(&mut self, sx: f64, sy: f64) {
        let mut m = Self::identity();
        m.data[0][0] = sx;
        m.data[1][1] = sy;
        self.multiply_by(&m);
    }

    pub fn shear(&mut self, shx: f64, shy: f64) {
        let mut m = Self::identity();
        m.data[0][1] = shx;
        m.data[1][0] = shy;
        self.multiply_by(&m);
    }

    pub fn multiply_by(&mut self, other: &Self) {
        let mut result = [[0.0; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                for k in 0..3 {
                    result[i][j] += self.data[i][k] * other.data[k][j];
                }
            }
        }
        self.data = result;
    }

    pub fn multiply_vector(&self, v: &Vector2) -> Vector2 {
        let x = self.data[0][0] * v.x + self.data[0][1] * v.y + self.data[0][2];
        let y = self.data[1][0] * v.x + self.data[1][1] * v.y + self.data[1][2];
        let w = self.data[2][0] * v.x + self.data[2][1] * v.y + self.data[2][2];

        if w.abs() > 1e-9 {
            Vector2 { x: x / w, y: y / w }
        } else {
            Vector2 { x, y }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    #[test]
    fn test_vector_operations() {
        let v1 = Vector2::new(3.0, 4.0);
        let v2 = Vector2::new(1.0, 2.0);

        assert_eq!(v1.magnitude(), 5.0);
        assert_eq!(v1 + v2, Vector2::new(4.0, 6.0));
        assert_eq!(v1 - v2, Vector2::new(2.0, 2.0));
        assert_eq!(v1.dot(&v2), 11.0);
    }

    #[test]
    fn test_matrix_identity() {
        let m = Matrix3::identity();
        let v = Vector2::new(10.0, 20.0);
        assert_eq!(m.multiply_vector(&v), v);
    }

    #[test]
    fn test_matrix_translate() {
        let mut m = Matrix3::identity();
        m.translate(5.0, -2.0);
        let v = Vector2::new(10.0, 10.0);
        assert_eq!(m.multiply_vector(&v), Vector2::new(15.0, 8.0));
    }

    #[test]
    fn test_matrix_scale() {
        let mut m = Matrix3::identity();
        m.scale(2.0, 0.5);
        let v = Vector2::new(10.0, 10.0);
        assert_eq!(m.multiply_vector(&v), Vector2::new(20.0, 5.0));
    }

    #[test]
    fn test_matrix_rotate() {
        let mut m = Matrix3::identity();
        m.rotate(PI / 2.0); // 90 degrees
        let v = Vector2::new(1.0, 0.0);
        let res = m.multiply_vector(&v);
        assert!((res.x - 0.0).abs() < 1e-9);
        assert!((res.y - 1.0).abs() < 1e-9);
    }
}
