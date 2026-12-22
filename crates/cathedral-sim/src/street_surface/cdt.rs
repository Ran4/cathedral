//! Constrained Delaunay net of one horizontal plan.
//!
//! Every orientation is exact: a delivered f32 coordinate is an integer number
//! of 2^-40 m (below 8 µm it is rounded to that grid). The circle test only
//! chooses between two valid diagonals, so f64 with a margin suffices there.
//! The result depends on the order of insertion alone. Callers sort first.
use super::Xz;
use super::geometry::{cross, dot, sub};
use std::collections::VecDeque;

const NONE: u32 = u32::MAX;
const UNIT: f64 = (1_u64 << 40) as f64;
/// The first four corners are the frame around the plan.
pub(super) const FRAME: u32 = 4;

#[derive(Clone, Copy, Debug)]
pub(super) enum Fault {
    /// Two fixed edges cross away from a common corner.
    Crossing(Xz),
    /// Outside the frame, or a walk that did not arrive.
    Lost(Xz),
}

type Outcome<T> = std::result::Result<T, Fault>;

/// Face t has corners counterclockwise in [x, z]. Edge k runs from corner k
/// to corner k + 1, borders mates[t][k] and may be fixed.
pub(super) struct Net {
    pub plan: Vec<Xz>,
    pub faces: Vec<[u32; 3]>,
    pub mates: Vec<[u32; 3]>,
    pub fixed: Vec<[bool; 3]>,
    grid: Vec<[i64; 2]>,
    /// One face at each corner.
    at: Vec<u32>,
    last: u32,
}

fn on_grid(p: Xz) -> [i64; 2] {
    p.map(|v| (v * UNIT).round() as i64)
}

/// Positive when a, b, p turn counterclockwise.
fn turn(a: [i64; 2], b: [i64; 2], p: [i64; 2]) -> i128 {
    let d = |q: [i64; 2], k: usize| i128::from(q[k] - a[k]);
    d(b, 0) * d(p, 1) - d(b, 1) * d(p, 0)
}

impl Net {
    pub fn new(lo: Xz, hi: Xz) -> Self {
        let reach = (hi[0] - lo[0]).max(hi[1] - lo[1]) + 64.0;
        let [x0, z0] = lo.map(|v| (v - reach).floor());
        let [x1, z1] = hi.map(|v| (v + reach).ceil());
        let mut net = Self {
            plan: Vec::new(),
            faces: vec![[0, 1, 2], [0, 2, 3]],
            mates: vec![[NONE, NONE, 1], [0, NONE, NONE]],
            fixed: vec![[false; 3]; 2],
            grid: Vec::new(),
            at: Vec::new(),
            last: 0,
        };
        for p in [[x0, z0], [x1, z0], [x1, z1], [x0, z1]] {
            net.push(p, 0);
        }
        net.at[3] = 1;
        net
    }

    /// A face outside every closed fixed ring.
    pub fn outside(&self) -> u32 {
        self.at[0]
    }

    fn push(&mut self, p: Xz, face: u32) -> u32 {
        let id = self.plan.len() as u32;
        self.plan.push(p);
        self.grid.push(on_grid(p));
        self.at.push(face);
        id
    }

    fn side(&self, a: u32, b: u32, p: u32) -> i128 {
        let [a, b, p] = [a, b, p].map(|i| self.grid[i as usize]);
        turn(a, b, p)
    }

    fn slot(&self, t: u32, a: u32, b: u32) -> usize {
        let v = self.faces[t as usize];
        (0..3)
            .find(|&k| v[k] == a && v[(k + 1) % 3] == b)
            .expect("the faces of an edge name each other")
    }

    fn rejoin(&mut self, t: u32, a: u32, b: u32, mate: u32) {
        if t != NONE {
            let k = self.slot(t, a, b);
            self.mates[t as usize][k] = mate;
        }
    }

    fn put(&mut self, t: u32, corners: [u32; 3], mates: [u32; 3], fixed: [bool; 3]) {
        let i = t as usize;
        if i == self.faces.len() {
            self.faces.push(corners);
            self.mates.push(mates);
            self.fixed.push(fixed);
        } else {
            self.faces[i] = corners;
            self.mates[i] = mates;
            self.fixed[i] = fixed;
        }
        for c in corners {
            self.at[c as usize] = t;
        }
    }

    fn locate(&self, p: [i64; 2]) -> Option<u32> {
        let mut t = self.last;
        for step in 0..4 * self.faces.len() + 16 {
            let v = self.faces[t as usize].map(|i| self.grid[i as usize]);
            // Start at a different edge each time: no cycle in a cocircular net.
            let exit = (0..3)
                .map(|k| (k + step) % 3)
                .find(|&k| turn(v[k], v[(k + 1) % 3], p) < 0);
            match exit {
                None => return Some(t),
                Some(k) => t = self.mates[t as usize][k],
            }
            if t == NONE {
                return None;
            }
        }
        None
    }

    /// Add a point, or return the corner that is already there.
    pub fn insert(&mut self, p: Xz) -> Outcome<u32> {
        let q = on_grid(p);
        let t = self.locate(q).ok_or(Fault::Lost(p))?;
        self.last = t;
        let v = self.faces[t as usize];
        if let Some(&same) = v.iter().find(|&&i| self.grid[i as usize] == q) {
            return Ok(same);
        }
        let on = (0..3).find(|&k| {
            let [a, b] = [v[k], v[(k + 1) % 3]].map(|i| self.grid[i as usize]);
            turn(a, b, q) == 0
        });
        let n = self.mates[t as usize];
        let f = self.fixed[t as usize];
        let new = self.faces.len() as u32;
        let mut stack = Vec::new();
        let i;
        if let Some(k) = on {
            let (l, r) = ((k + 1) % 3, (k + 2) % 3);
            let m = n[k];
            if m == NONE {
                return Err(Fault::Lost(p));
            }
            let (a, b, c) = (v[k], v[l], v[r]);
            let j = self.slot(m, b, a);
            let (x, y) = ((j + 1) % 3, (j + 2) % 3);
            let d = self.faces[m as usize][y];
            let (far, bar) = (self.mates[m as usize], self.fixed[m as usize]);
            i = self.push(p, t);
            let (t1, m1) = (new, new + 1);
            self.put(t, [a, i, c], [m1, t1, n[r]], [f[k], false, f[r]]);
            self.put(t1, [i, b, c], [m, n[l], t], [f[k], f[l], false]);
            self.put(m, [b, i, d], [t1, m1, far[y]], [f[k], false, bar[y]]);
            self.put(m1, [i, a, d], [t, far[x], m], [f[k], bar[x], false]);
            self.rejoin(n[l], c, b, t1);
            self.rejoin(far[x], d, a, m1);
            stack.extend([(t, 2), (t1, 1), (m, 2), (m1, 1)]);
        } else {
            let [a, b, c] = v;
            i = self.push(p, t);
            let (t1, t2) = (new, new + 1);
            self.put(t, [a, b, i], [n[0], t1, t2], [f[0], false, false]);
            self.put(t1, [b, c, i], [n[1], t2, t], [f[1], false, false]);
            self.put(t2, [c, a, i], [n[2], t, t1], [f[2], false, false]);
            self.rejoin(n[1], c, b, t1);
            self.rejoin(n[2], a, c, t2);
            stack.extend([(t, 0), (t1, 0), (t2, 0)]);
        }
        while let Some((t, k)) = stack.pop() {
            let Some(m) = self.improve(t, k) else {
                continue;
            };
            for t in [t, m] {
                let v = self.faces[t as usize];
                stack.extend(
                    (0..3)
                        .filter(|&k| v[k] != i && v[(k + 1) % 3] != i)
                        .map(|k| (t, k)),
                );
            }
        }
        Ok(i)
    }

    /// Is d strictly inside the circle through a, b and c?
    fn encloses(&self, a: u32, b: u32, c: u32, d: u32) -> bool {
        let o = self.plan[d as usize];
        let [a, b, c] = [a, b, c].map(|i| sub(self.plan[i as usize], o));
        let terms = [
            dot(a, a) * cross(b, c),
            dot(b, b) * cross(c, a),
            dot(c, c) * cross(a, b),
        ];
        let size: f64 = terms.iter().map(|v| v.abs()).sum();
        terms.iter().sum::<f64>() > 1e-10 * size
    }

    /// The opposite corners of edge k: in this face, and in the other one.
    fn opposite(&self, t: u32, k: usize) -> Option<(u32, u32, u32)> {
        let m = self.mates[t as usize][k];
        if m == NONE {
            return None;
        }
        let v = self.faces[t as usize];
        let j = self.slot(m, v[(k + 1) % 3], v[k]);
        Some((v[(k + 2) % 3], self.faces[m as usize][(j + 2) % 3], m))
    }

    fn improve(&mut self, t: u32, k: usize) -> Option<u32> {
        if self.fixed[t as usize][k] {
            return None;
        }
        let (c, d, m) = self.opposite(t, k)?;
        let v = self.faces[t as usize];
        let (a, b) = (v[k], v[(k + 1) % 3]);
        if !self.encloses(a, b, c, d) || self.side(a, d, c) <= 0 || self.side(d, b, c) <= 0 {
            return None;
        }
        self.flip(t, k);
        Some(m)
    }

    /// Replace edge a-b of the convex quadrilateral a, d, b, c by d-c.
    /// Face t becomes a, d, c and its mate d, b, c.
    fn flip(&mut self, t: u32, k: usize) {
        let (l, r) = ((k + 1) % 3, (k + 2) % 3);
        let v = self.faces[t as usize];
        let (a, b, c) = (v[k], v[l], v[r]);
        let (n, f) = (self.mates[t as usize], self.fixed[t as usize]);
        let m = n[k];
        let j = self.slot(m, b, a);
        let (x, y) = ((j + 1) % 3, (j + 2) % 3);
        let d = self.faces[m as usize][y];
        let (far, bar) = (self.mates[m as usize], self.fixed[m as usize]);
        self.put(m, [d, b, c], [far[y], n[l], t], [bar[y], f[l], false]);
        self.put(t, [a, d, c], [far[x], m, n[r]], [bar[x], false, f[r]]);
        self.rejoin(far[x], d, a, t);
        self.rejoin(n[l], c, b, m);
    }

    /// Faces around an inner corner, and its place in each of them.
    fn around(&self, a: u32) -> impl Iterator<Item = (u32, usize)> + '_ {
        let first = self.at[a as usize];
        let mut next = Some(first);
        std::iter::from_fn(move || {
            let t = next?;
            let k = self.faces[t as usize].iter().position(|&v| v == a)?;
            let m = self.mates[t as usize][(k + 2) % 3];
            next = (m != first && m != NONE).then_some(m);
            Some((t, k))
        })
    }

    fn edge(&self, a: u32, b: u32) -> Outcome<(u32, usize)> {
        self.around(a)
            .find(|&(t, k)| self.faces[t as usize][(k + 1) % 3] == b)
            .ok_or(Fault::Lost(self.plan[a as usize]))
    }

    /// Fix the straight edge from a to b. A corner exactly on the line
    /// divides it. Return the corners along the way, both ends included.
    pub fn constrain(&mut self, mut a: u32, b: u32) -> Outcome<Vec<u32>> {
        let mut path = vec![a];
        while a != b {
            let mut hit = None;
            let mut gate = None;
            for (t, k) in self.around(a) {
                let v = self.faces[t as usize];
                let (u, w) = (v[(k + 1) % 3], v[(k + 2) % 3]);
                if u == b {
                    hit = Some(u);
                    break;
                }
                let s = self.side(a, b, u);
                if s == 0 && self.ahead(a, b, u) {
                    hit = Some(u);
                    break;
                }
                if s < 0 && self.side(a, b, w) > 0 {
                    gate = Some((t, (k + 1) % 3));
                    break;
                }
            }
            let next = match (hit, gate) {
                (Some(u), _) => u,
                (None, Some((t, k))) => {
                    let (u, crossed) = self.trace(a, b, t, k)?;
                    self.carve(a, u, crossed)?;
                    u
                }
                (None, None) => return Err(Fault::Lost(self.plan[a as usize])),
            };
            for (u, w) in [(a, next), (next, a)] {
                let (t, k) = self.edge(u, w)?;
                self.fixed[t as usize][k] = true;
            }
            path.push(next);
            a = next;
        }
        Ok(path)
    }

    fn ahead(&self, a: u32, b: u32, u: u32) -> bool {
        let p = self.plan[a as usize];
        dot(sub(self.plan[b as usize], p), sub(self.plan[u as usize], p)) > 0.0
    }

    /// List the edges between a and b, or the first corner on the line.
    fn trace(
        &self,
        a: u32,
        b: u32,
        mut t: u32,
        mut k: usize,
    ) -> Outcome<(u32, VecDeque<[u32; 2]>)> {
        let mut crossed = VecDeque::new();
        loop {
            let v = self.faces[t as usize];
            let (u, w) = (v[k], v[(k + 1) % 3]);
            if self.fixed[t as usize][k] {
                return Err(Fault::Crossing(self.plan[u as usize]));
            }
            crossed.push_back([u, w]);
            let (_, d, m) = self
                .opposite(t, k)
                .ok_or(Fault::Lost(self.plan[u as usize]))?;
            let s = self.side(a, b, d);
            if d == b || s == 0 {
                return Ok((d, crossed));
            }
            // Leave between u and d, or between d and w.
            let j = self.slot(m, w, u);
            k = (j + if s < 0 { 2 } else { 1 }) % 3;
            t = m;
        }
    }

    /// Turn the crossed edges until a-b appears, then restore the circle
    /// property of those replaced.
    fn carve(&mut self, a: u32, b: u32, mut crossed: VecDeque<[u32; 2]>) -> Outcome<()> {
        let mut made = Vec::new();
        let mut patience = 1_000 + 64 * crossed.len() * crossed.len();
        while let Some([u, w]) = crossed.pop_front() {
            if patience == 0 {
                return Err(Fault::Lost(self.plan[a as usize]));
            }
            patience -= 1;
            let (t, k) = self.edge(u, w)?;
            let (c, d, _) = self
                .opposite(t, k)
                .ok_or(Fault::Lost(self.plan[u as usize]))?;
            if self.side(u, d, c) <= 0 || self.side(d, w, c) <= 0 {
                crossed.push_back([u, w]);
                continue;
            }
            self.flip(t, k);
            let ends = [a, b];
            if ends.contains(&c)
                || ends.contains(&d)
                || (self.side(a, b, c) > 0) == (self.side(a, b, d) > 0)
            {
                made.push([c, d]);
            } else {
                crossed.push_back([c, d]);
            }
        }
        for _ in 0..64 {
            let mut done = true;
            for edge in &mut made {
                let [u, w] = *edge;
                if [u, w] == [a, b] || [w, u] == [a, b] {
                    continue;
                }
                let (t, k) = self.edge(u, w)?;
                if self.improve(t, k).is_some() {
                    let v = self.faces[t as usize];
                    *edge = [v[1], v[2]];
                    done = false;
                }
            }
            if done {
                break;
            }
        }
        Ok(())
    }
}
