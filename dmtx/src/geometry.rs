use std::ops::{Add, AddAssign, Sub, SubAssign};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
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

    pub fn fit(
        p00: Vector2,
        p10: Vector2,
        p11: Vector2,
        p01: Vector2,
        x00: Vector2,
        x10: Vector2,
        x11: Vector2,
        x01: Vector2,
    ) -> Self {
        // This is a simplified 4-point mapping (homography/perspective).
        // Since we often map to unit square (0,0)-(1,0)-(1,1)-(0,1),
        // we can use a simpler approach or a general solver.
        // Libdmtx uses a specific solver for best fit.
        // For MVP, let's implement a basic 4-point perspective transform solver.

        // We want M such that M * x_ij ~ w * p_ij
        // General solver logic can be complex.
        // Let's implement the specific case where source points (x) are unit square,
        // which is the common case for `raw2fit` (image to unit) or `fit2raw` (unit to image).
        // But the signature is general.

        // Let's try a direct solver for M mapping X to P.
        // We need 8 equations for 9 unknowns (h33=1 usually).
        // X = [x, y, 1]
        // u = (h11x + h12y + h13) / (h31x + h32y + h33)
        // v = (h21x + h22y + h23) / (h31x + h32y + h33)

        // For unit square source (0,0), (1,0), (1,1), (0,1):
        // If x00=(0,0), x10=(1,0), x11=(1,1), x01=(0,1) mapping to p00, p10, p11, p01.
        // This is the most common use case (Symbol space to Image space).

        let is_unit_square = x00.x == 0.0
            && x00.y == 0.0
            && x10.x == 1.0
            && x10.y == 0.0
            && x11.x == 1.0
            && x11.y == 1.0
            && x01.x == 0.0
            && x01.y == 1.0;

        if is_unit_square {
            return Self::square_to_quad(p00, p10, p11, p01);
        }

        // General case (Quad to Quad) is QuadToSquare(dst) * SquareToQuad(src).inverse().
        // For now, let's just return identity if not unit square source.
        // This covers the main case needed for region finding.
        Self::identity()
    }

    pub fn square_to_quad(p00: Vector2, p10: Vector2, p11: Vector2, p01: Vector2) -> Self {
        // Map unit square to quad p00, p10, p11, p01
        // Algorithm from "Projective Mappings for Image Warping" by Paul Heckbert
        let dx1 = p10.x - p11.x;
        let dy1 = p10.y - p11.y;
        let dx2 = p01.x - p11.x;
        let dy2 = p01.y - p11.y;
        let sum_x = p00.x - p10.x + p11.x - p01.x;
        let sum_y = p00.y - p10.y + p11.y - p01.y;

        let mut m = Matrix3::identity();

        if sum_x == 0.0 && sum_y == 0.0 {
            // Affine
            m.data[0][0] = p10.x - p00.x;
            m.data[0][1] = p01.x - p00.x;
            m.data[0][2] = p00.x;
            m.data[1][0] = p10.y - p00.y;
            m.data[1][1] = p01.y - p00.y;
            m.data[1][2] = p00.y;
            m.data[2][0] = 0.0;
            m.data[2][1] = 0.0;
            m.data[2][2] = 1.0;
        } else {
            // Perspective
            let det = dx1 * dy2 - dx2 * dy1;
            let g = (sum_x * dy2 - sum_y * dx2) / det;
            let h = (dx1 * sum_y - dy1 * sum_x) / det;
            let a = p10.x - p00.x + g * p10.x;
            let b = p01.x - p00.x + h * p01.x;
            let c = p00.x;
            let d = p10.y - p00.y + g * p10.y;
            let e = p01.y - p00.y + h * p01.y;
            let f = p00.y;

            m.data[0][0] = a;
            m.data[0][1] = b;
            m.data[0][2] = c;
            m.data[1][0] = d;
            m.data[1][1] = e;
            m.data[1][2] = f;
            m.data[2][0] = g;
            m.data[2][1] = h;
            m.data[2][2] = 1.0;
        }
        m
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

    #[test]
    fn test_matrix_fit() {
        // Test unit square to scaled square
        let p00 = Vector2::new(0.0, 0.0);
        let p10 = Vector2::new(10.0, 0.0);
        let p11 = Vector2::new(10.0, 10.0);
        let p01 = Vector2::new(0.0, 10.0);

        let src_p00 = Vector2::new(0.0, 0.0);
        let src_p10 = Vector2::new(1.0, 0.0);
        let src_p11 = Vector2::new(1.0, 1.0);
        let src_p01 = Vector2::new(0.0, 1.0);

        let m = Matrix3::fit(p00, p10, p11, p01, src_p00, src_p10, src_p11, src_p01);

        // Check mapping
        let t_p11 = m.multiply_vector(&src_p11);
        assert!((t_p11.x - 10.0).abs() < 1e-9);
        assert!((t_p11.y - 10.0).abs() < 1e-9);
    }
}
