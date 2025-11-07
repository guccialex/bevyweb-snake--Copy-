use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SplineKind {
    Natural,
    CatmullRom,
    Cardinal,
}
impl Default for SplineKind {
    fn default() -> Self {
        SplineKind::CatmullRom
    }
}

// Tunables for cache quality vs memory/CPU
const PRE_SAMPLE_COUNT: usize = 1000; // dense sampling along parametric t
const EVEN_SAMPLE_COUNT: usize = 100; // cached, arc-length-even samples

#[derive(Clone, Debug)]
pub struct Spline {
    // Control points of the spline in world space
    points: Vec<Vec3>,
    kind: SplineKind,
    tension: f32,
    // Cache: approximately even-in-distance points along the curve (including ends)
    even_points: Vec<Vec3>,
    // Cached total arc length (approximate, based on dense sampling)
    total_len: f32,
}

impl Spline {
    fn from_points_with_kind(points: Vec<Vec3>, kind: SplineKind) -> Self {
        // Build, then compute cache based on current kind/tension.
        let mut s = Self {
            points,
            kind,
            tension: 0.5, // default matches prior behavior for Cardinal
            even_points: Vec::new(),
            total_len: 0.0,
        };
        s.rebuild_even_cache();
        s
    }

    pub fn new_natural(points: Vec<Vec3>) -> Self {
        Self::from_points_with_kind(points, SplineKind::Natural)
    }
    pub fn new_catmull_rom(points: Vec<Vec3>) -> Self {
        Self::from_points_with_kind(points, SplineKind::CatmullRom)
    }
    pub fn new_cardinal(points: Vec<Vec3>) -> Self {
        Self::from_points_with_kind(points, SplineKind::Cardinal)
    }

    pub fn len(&self) -> usize {
        self.points.len()
    }
    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    pub fn set_tension(&mut self, tension: f32) -> &mut Self {
        self.tension = tension;
        // Tension changes the geometry, so refresh the even-distance cache.
        self.rebuild_even_cache();
        self
    }

    /// Parametric sample by t in [0,1] (not arc-length even).
    pub fn sample_at(&self, t: f32) -> Vec3 {
        let n = self.points.len();
        if n == 0 {
            return Vec3::ZERO;
        }
        if n == 1 {
            return self.points[0];
        }

        let points: Vec<Vec3> = self.points.clone();
        let t = t.clamp(0.0, 1.0);
        match self.kind {
            SplineKind::CatmullRom => sample_cardinal(&points, t, 0.0),
            SplineKind::Cardinal => sample_cardinal(&points, t, self.tension),
            SplineKind::Natural => sample_natural(&points, t),
        }
    }

    /// Arc-length-even sample. `u` in [0,1].
    /// Uses cached evenly spaced points + linear interpolation across them.
    pub fn sample_even_distance_at(&self, u: f32) -> Vec3 {
        if self.even_points.is_empty() {
            // Fallback; shouldn't happen after constructors, but safe.
            return self.sample_at(u);
        }
        let n = self.even_points.len();
        if n == 1 {
            return self.even_points[0];
        }

        let u = u.clamp(0.0, 1.0);
        let f = u * (n as f32 - 1.0);
        let i = f.floor() as usize;
        if i >= n - 1 {
            return self.even_points[n - 1];
        }
        let a = f - i as f32;
        lerp_vec3(self.even_points[i], self.even_points[i + 1], a)
    }

    /// Rebuilds even-distance cache using PRE_SAMPLE_COUNT and EVEN_SAMPLE_COUNT.
    fn rebuild_even_cache(&mut self) {
        self.even_points.clear();
        self.total_len = 0.0;

        // Degenerate inputs
        if self.points.is_empty() {
            // No points → zero length
            return;
        }
        if self.points.len() == 1 {
            // Single point → zero length
            self.even_points.push(self.points[0]);
            self.total_len = 0.0;
            return;
        }

        // 1) Dense parametric samples
        let m = PRE_SAMPLE_COUNT.max(2);
        let mut dense: Vec<Vec3> = Vec::with_capacity(m);
        for i in 0..m {
            let t = i as f32 / (m as f32 - 1.0);
            dense.push(self.sample_at(t));
        }

        // 2) Cumulative arc-length along dense polyline
        let mut cum = vec![0.0f32; m];
        for i in 1..m {
            cum[i] = cum[i - 1] + dense[i].distance(dense[i - 1]);
        }
        let total = cum[m - 1];
        self.total_len = total;

        // 3) Evenly spaced targets along length, with linear interp inside dense segments
        let kmax = EVEN_SAMPLE_COUNT.max(2);
        self.even_points.reserve(kmax);

        if total <= f32::EPSILON {
            // Entire curve collapsed; replicate the only point
            let p = dense[0];
            for _ in 0..kmax {
                self.even_points.push(p);
            }
            self.total_len = 0.0;
            return;
        }

        for k in 0..kmax {
            let target = (k as f32) * total / ((kmax - 1) as f32);

            // Find smallest j such that cum[j] >= target.
            // Use partition_point if available; otherwise manual binary search.
            let mut lo = 0usize;
            let mut hi = m - 1;
            while lo < hi {
                let mid = (lo + hi) / 2;
                if cum[mid] < target {
                    lo = mid + 1;
                } else {
                    hi = mid;
                }
            }
            let j = lo;

            if j == 0 {
                self.even_points.push(dense[0]);
            } else {
                let d0 = cum[j - 1];
                let d1 = cum[j];
                let seg = (d1 - d0).max(f32::EPSILON);
                let a = (target - d0) / seg;
                self.even_points.push(lerp_vec3(dense[j - 1], dense[j], a));
            }
        }
    }

    /// Returns the approximate total arc length of the spline path.
    ///
    /// This value is cached and updated whenever control points, kind,
    /// or tension change via `rebuild_even_cache`. The approximation uses
    /// `PRE_SAMPLE_COUNT` dense samples along parametric t.
    pub fn total_length(&self) -> f32 {
        self.total_len
    }
}

// -------- helpers --------

#[inline]
fn lerp_vec3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a + (b - a) * t
}

// -------------------- Internal helpers -------------------- //

// Cardinal / Catmull-Rom evaluation over the whole polyline at normalised t ∈ [0, 1].
// tension = 0 → Catmull-Rom; tension = 1 → straight line; < 0 → extra sag
fn sample_cardinal(points: &[Vec3], t: f32, tension: f32) -> Vec3 {
    let n = points.len();
    match n {
        0 => return Vec3::ZERO,
        1 => return points[0],
        2 => return points[0].lerp(points[1], t),
        _ => {}
    }

    if t <= 0.0 {
        return points[0];
    }
    if t >= 1.0 {
        return points[n - 1];
    }

    let segments = (n - 1) as f32;
    let s = (t * segments).clamp(0.0, segments - f32::EPSILON);
    let i = s.floor() as usize; // segment index in [0, n-2]
    let u = s - i as f32; // local t in [0,1)

    let p0 = points[i.saturating_sub(1)];
    let p1 = points[i];
    let p2 = points[i + 1];
    let p3 = points[(i + 2).min(n - 1)];

    catmull_rom_tension(p0, p1, p2, p3, u, tension)
}

// Same formula as in utils::voxels for consistency
#[inline]
fn catmull_rom_tension(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f32, tension: f32) -> Vec3 {
    let t2 = t * t;
    let t3 = t2 * t;

    let m1 = (1.0 - tension) * 0.5 * (p2 - p0);
    let m2 = (1.0 - tension) * 0.5 * (p3 - p1);

    let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let h10 = t3 - 2.0 * t2 + t;
    let h01 = -2.0 * t3 + 3.0 * t2;
    let h11 = t3 - t2;

    h00 * p1 + h10 * m1 + h01 * p2 + h11 * m2
}

// Natural cubic spline sampling at normalised t ∈ [0, 1].
// Uniform parameterisation, natural boundary (second derivatives = 0 at ends).
fn sample_natural(points: &[Vec3], t: f32) -> Vec3 {
    let n = points.len();
    match n {
        0 => return Vec3::ZERO,
        1 => return points[0],
        2 => return points[0].lerp(points[1], t),
        _ => {}
    }

    if t <= 0.0 {
        return points[0];
    }
    if t >= 1.0 {
        return points[n - 1];
    }

    // Precompute second derivatives at the knots (natural spline, uniform spacing)
    let m = natural_second_derivatives(points);

    let segments = (n - 1) as f32;
    let s = (t * segments).clamp(0.0, segments - f32::EPSILON);
    let i = s.floor() as usize; // [0, n-2]
    let u = s - i as f32; // [0,1)

    // Cubic blending with h = 1
    let y0 = points[i];
    let y1 = points[i + 1];
    let m0 = m[i];
    let m1 = m[i + 1];

    let a = 1.0 - u;
    let b = u;
    let s0 = (a * a * a - a) / 6.0;
    let s1 = (b * b * b - b) / 6.0;

    y0 * a + y1 * b + m0 * s0 + m1 * s1
}

// Solve tri-diagonal system for second derivatives (natural cubic, uniform spacing h = 1)
fn natural_second_derivatives(points: &[Vec3]) -> Vec<Vec3> {
    let n = points.len();
    let mut m = vec![Vec3::ZERO; n];
    if n <= 2 {
        return m;
    }

    let mut a = vec![0.0f32; n];
    let mut b = vec![0.0f32; n];
    let mut c = vec![0.0f32; n];
    let mut rhs = vec![Vec3::ZERO; n];

    // Natural boundary conditions: M0 = Mn-1 = 0
    b[0] = 1.0;
    rhs[0] = Vec3::ZERO;
    b[n - 1] = 1.0;
    rhs[n - 1] = Vec3::ZERO;

    for i in 1..n - 1 {
        a[i] = 1.0;
        b[i] = 4.0;
        c[i] = 1.0;
        rhs[i] = 6.0 * (points[i + 1] - 2.0 * points[i] + points[i - 1]);
    }

    // Forward elimination
    for i in 1..n {
        let w = a[i] / b[i - 1];
        b[i] -= w * c[i - 1];
        let prev_rhs = rhs[i - 1];
        rhs[i] -= prev_rhs * w;
    }

    // Back substitution
    m[n - 1] = rhs[n - 1] / b[n - 1];
    for i in (0..n - 1).rev() {
        m[i] = (rhs[i] - c[i] * m[i + 1]) / b[i];
    }

    m
}
