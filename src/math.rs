//! A rigid transform with one even scale: enough to solve for the game's hand pose
//! (translate, then rotate x, y, z, then scale).
use crate::rig::{Op, Ops, V};

#[derive(Clone, Copy, Debug)]
pub struct Affine {
    /// Rows of the linear part.
    pub m: [[f32; 3]; 3],
    pub t: V,
}

impl Default for Affine {
    fn default() -> Self {
        Affine::IDENTITY
    }
}

impl Affine {
    pub const IDENTITY: Affine = Affine { m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], t: [0.0; 3] };

    pub fn from_op(op: Op) -> Affine {
        let mut a = Affine::IDENTITY;
        let rot = |a: &mut Affine, i: usize, j: usize, d: f32| {
            let (s, c) = d.to_radians().sin_cos();
            a.m[i][i] = c;
            a.m[j][j] = c;
            a.m[i][j] = -s;
            a.m[j][i] = s;
        };
        match op {
            Op::T(t) => a.t = t,
            Op::Rx(d) => rot(&mut a, 1, 2, d),
            Op::Ry(d) => rot(&mut a, 2, 0, d),
            Op::Rz(d) => rot(&mut a, 0, 1, d),
            Op::S(v) => {
                for i in 0..3 {
                    a.m[i][i] = v[i];
                }
            }
        }
        a
    }

    pub fn from_ops(ops: &Ops) -> Affine {
        ops.iter().fold(Affine::IDENTITY, |a, op| a.then(Affine::from_op(op)))
    }

    pub fn point(&self, p: V) -> V {
        std::array::from_fn(|i| self.m[i][0] * p[0] + self.m[i][1] * p[1] + self.m[i][2] * p[2] + self.t[i])
    }

    /// `self * inner`: `inner` applies to a point first.
    pub fn then(self, inner: Affine) -> Affine {
        let m = std::array::from_fn(|i| {
            std::array::from_fn(|j| (0..3).map(|k| self.m[i][k] * inner.m[k][j]).sum())
        });
        Affine { m, t: self.point(inner.t) }
    }

    fn scale_of(&self) -> f32 {
        (self.m[0][0].powi(2) + self.m[1][0].powi(2) + self.m[2][0].powi(2)).sqrt()
    }

    /// Inverse of a rigid transform with an even scale.
    pub fn inverse(&self) -> Affine {
        let k = 1.0 / self.scale_of().powi(2).max(1e-9);
        let m: [[f32; 3]; 3] = std::array::from_fn(|i| std::array::from_fn(|j| self.m[j][i] * k));
        let back = Affine { m, t: [0.0; 3] };
        let t = back.point(self.t);
        Affine { m, t: [-t[0], -t[1], -t[2]] }
    }

    /// Translation, degrees about x, y, z in the game's order, and even scale.
    pub fn parts(&self) -> (V, V, f32) {
        let s = self.scale_of().max(1e-6);
        let r = |i: usize, j: usize| self.m[i][j] / s;
        let sy = r(0, 2).clamp(-1.0, 1.0);
        let (x, z) = if sy.abs() < 0.9999 {
            ((-r(1, 2)).atan2(r(2, 2)), (-r(0, 1)).atan2(r(0, 0)))
        } else {
            (r(2, 1).atan2(r(1, 1)), 0.0)
        };
        (self.t, [x.to_degrees(), sy.asin().to_degrees(), z.to_degrees()], s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: V, b: V) -> bool {
        (0..3).all(|i| (a[i] - b[i]).abs() < 1e-3)
    }

    fn sample() -> Affine {
        let mut o = Ops::default();
        o.push(Op::T([0.2, -0.3, 0.5]))
            .push(Op::Rz(71.0))
            .push(Op::Rx(-33.0))
            .push(Op::Ry(128.0))
            .push(Op::S([1.4; 3]));
        Affine::from_ops(&o)
    }

    #[test]
    fn parts_rebuild_the_same_transform() {
        let a = sample();
        let (t, r, s) = a.parts();
        let mut o = Ops::default();
        o.push(Op::T(t)).push(Op::Rx(r[0])).push(Op::Ry(r[1])).push(Op::Rz(r[2])).push(Op::S([s; 3]));
        let b = Affine::from_ops(&o);
        for p in [[0.0; 3], [1.0, 2.0, 3.0]] {
            assert!(close(a.point(p), b.point(p)));
        }
    }

    #[test]
    fn inverse_undoes() {
        let a = sample();
        let p = [0.4, -1.0, 2.0];
        assert!(close(a.inverse().point(a.point(p)), p));
    }
}
