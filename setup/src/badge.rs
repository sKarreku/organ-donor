//! The makers' badges for the garage's menu, out of the player's own game: a car's badge as it wears it (relief and enamel), or,
//! where the cars have only bare metal, the maker's white logo from the menus turned into metal. One picture each: red and green
//! are the slope to the right and up, blue is where the badge is; a coloured one has its enamel beside it (alpha: how much).
//! `badges.json` says which picture and where on it. The same sums as our scripts gen_badges.py, badge.py and calm_badges.py.
use crate::tex::{Pic, Store};
use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
pub struct Car { pub name: String, colours: String, relief: String, at: [usize; 2], thr: i32, disc: Option<[f64; 3]>, oval: Option<[f64; 5]>, palette: Vec<[f32; 3]>, metal: Vec<usize>, hair: Option<[f32; 3]> }
#[derive(Deserialize)]
pub struct Maker { pub name: String, logo: String }
#[derive(Deserialize)]
pub struct List { pub cars: Vec<Car>, pub makers: Vec<Maker> }
pub fn list() -> List { serde_json::from_str(include_str!("badges.json")).unwrap() }

const N: usize = 1024;

/// One number a dot.
#[derive(Clone)]
struct Map { w: usize, h: usize, v: Vec<f32> }
impl Map {
    fn new(w: usize, h: usize) -> Map { Map { w, h, v: vec![0.0; w * h] } }
    fn of(w: usize, h: usize, f: impl Fn(usize, usize) -> f32) -> Map { Map { w, h, v: (0..w * h).map(|i| f(i % w, i / w)).collect() } }
    fn on(&self, f: impl Fn(f32) -> f32) -> Map { Map { w: self.w, h: self.h, v: self.v.iter().map(|&x| f(x)).collect() } }
    fn with(&self, o: &Map, f: impl Fn(f32, f32) -> f32) -> Map { Map { w: self.w, h: self.h, v: self.v.iter().zip(&o.v).map(|(&a, &b)| f(a, b)).collect() } }
    fn turned(&self) -> Map {
        let mut o = Map::new(self.h, self.w);
        for b in (0..self.h).step_by(32) { for a in (0..self.w).step_by(32) { for y in b..(b + 32).min(self.h) { for x in a..(a + 32).min(self.w) { o.v[x * self.h + y] = self.v[y * self.w + x] } } } }
        o
    }
    fn rows(&self, k: &[f32]) -> Map {
        let (r, w) = (k.len() / 2, self.w as isize);
        let mut o = Map::new(self.w, self.h);
        let mirror = |x: isize| (if x < 0 { -x } else if x >= w { 2 * w - 2 - x } else { x }).clamp(0, w - 1) as usize;
        let mut line = vec![0f32; self.w + 2 * r];
        for y in 0..self.h {
            let s = &self.v[y * self.w..(y + 1) * self.w];
            for (i, l) in line.iter_mut().enumerate() { *l = s[mirror(i as isize - r as isize)] }
            let t = &mut o.v[y * self.w..(y + 1) * self.w];
            for (i, &k) in k.iter().enumerate() { for (t, l) in t.iter_mut().zip(&line[i..]) { *t += l * k } }
        }
        o
    }
    fn soft(&self, s: f32) -> Map {
        let r = ((s * 8.0 + 1.0).round() as usize | 1) / 2;
        let mut k: Vec<f32> = (0..2 * r + 1).map(|i| { let d = i as f32 - r as f32; (-d * d / (2.0 * s * s)).exp() }).collect();
        let t: f32 = k.iter().sum();
        k.iter_mut().for_each(|x| *x /= t);
        self.rows(&k).turned().rows(&k).turned()
    }
    /// Slopes to the right and down.
    fn slopes(&self) -> (Map, Map) {
        let at = |x: usize, y: usize| self.v[y * self.w + x];
        let g = |a: usize, n: usize, f: &dyn Fn(usize) -> f32| if a == 0 { f(1) - f(0) } else if a == n - 1 { f(a) - f(a - 1) } else { (f(a + 1) - f(a - 1)) / 2.0 };
        (Map::of(self.w, self.h, |x, y| g(x, self.w, &|i| at(i, y))), Map::of(self.w, self.h, |x, y| g(y, self.h, &|i| at(x, i))))
    }
    /// q times smaller, the mean of each square.
    fn down(&self, q: usize) -> Map { let k = 1.0 / (q * q) as f32; Map::of(self.w / q, self.h / q, |x, y| (0..q * q).map(|i| self.v[(y * q + i / q) * self.w + x * q + i % q]).sum::<f32>() * k) }
    /// In the middle of a square of n.
    fn middle(&self, n: usize, edge: bool, fill: f32) -> Map {
        let (l, t) = ((n - self.w) / 2, (n - self.h) / 2);
        Map::of(n, n, |x, y| if edge { self.v[y.saturating_sub(t).min(self.h - 1) * self.w + x.saturating_sub(l).min(self.w - 1)] } else if (l..l + self.w).contains(&x) && (t..t + self.h).contains(&y) { self.v[(y - t) * self.w + x - l] } else { fill })
    }
}
/// How far every dot is from the nearest one that is on, and which one that is (Felzenszwalb and Huttenlocher).
fn near(on: &[bool], w: usize, h: usize) -> (Vec<f32>, Vec<u32>) {
    const FAR: f32 = 1e12;
    fn line(f: &[f32], d: &mut [f32], who: &mut [usize], v: &mut [usize], z: &mut [f32]) {
        let mut k = 0;
        v[0] = 0; z[0] = f32::NEG_INFINITY; z[1] = f32::INFINITY;
        for q in 1..f.len() {
            let s = loop {
                let p = v[k];
                let s = ((f[q] as f64 + (q * q) as f64 - f[p] as f64 - (p * p) as f64) / (2 * (q - p)) as f64) as f32;
                if s <= z[k] && k > 0 { k -= 1 } else { break s }
            };
            if s > z[k] { k += 1 }
            v[k] = q; z[k] = s; z[k + 1] = f32::INFINITY;
        }
        k = 0;
        for q in 0..f.len() {
            while z[k + 1] < q as f32 { k += 1 }
            let p = v[k];
            d[q] = (q as f32 - p as f32).powi(2) + f[p];
            who[q] = p;
        }
    }
    let n = w.max(h);
    let (mut v, mut z, mut d, mut who) = (vec![0; n], vec![0.0; n + 1], vec![0.0; n], vec![0; n]);
    // up and down first: the nearest one in the same column (from above, then from below)
    let (mut g, mut row) = (vec![FAR; w * h], vec![0u32; w * h]);
    for down in [true, false] {
        let mut last = vec![u32::MAX; w];
        for i in 0..h {
            let y = if down { i } else { h - 1 - i };
            for x in 0..w {
                let j = y * w + x;
                if on[j] { last[x] = y as u32 }
                if last[x] != u32::MAX { let e = (y as f32 - last[x] as f32).powi(2); if e < g[j] { g[j] = e; row[j] = last[x] } }
            }
        }
    }
    let (mut o, mut at) = (vec![0f32; w * h], vec![0u32; w * h]);
    for y in 0..h {
        line(&g[y * w..(y + 1) * w], &mut d[..w], &mut who[..w], &mut v, &mut z);
        for x in 0..w { o[y * w + x] = d[x].sqrt(); at[y * w + x] = row[y * w + who[x]] * w as u32 + who[x] as u32 }
    }
    (o, at)
}
fn inwards(on: &[bool], w: usize, h: usize) -> Vec<f32> { near(&on.iter().map(|x| !x).collect::<Vec<_>>(), w, h).0 }
/// Grown (or, `shrink`, made smaller) by a shape given as half widths of its rows.
fn grow(on: &[bool], w: usize, h: usize, rows: &[usize], shrink: bool) -> Vec<bool> {
    let r = rows.len() / 2;
    let mut sum = vec![0u32; (w + 1) * h];
    for y in 0..h { for x in 0..w { sum[y * (w + 1) + x + 1] = sum[y * (w + 1) + x] + (on[y * w + x] != shrink) as u32 } }
    let mut o = vec![shrink; w * h];
    for y in 0..h {
        for x in 0..w {
            let hit = rows.iter().enumerate().any(|(i, &d)| (y + i).checked_sub(r).is_some_and(|j| j < h && { let s = &sum[j * (w + 1)..(j + 1) * (w + 1)]; s[(x + d + 1).min(w)] > s[x.saturating_sub(d)] }));
            if hit { o[y * w + x] = !shrink }
        }
    }
    o
}
fn round(n: usize) -> Vec<usize> { let r = (n / 2) as f64; (0..n).map(|i| { let d = i as f64 - r; (r * ((r * r - d * d) / (r * r)).max(0.0).sqrt()).round() as usize }).collect() }
fn open(on: &[bool], w: usize, h: usize, n: usize) -> Vec<bool> { grow(&grow(on, w, h, &round(n), true), w, h, &round(n), false) }
/// What hangs together with `from`; `all`: over the corners too.
fn piece(on: &dyn Fn(usize) -> bool, w: usize, h: usize, from: usize, all: bool) -> Vec<bool> {
    let mut o = vec![false; w * h];
    if !on(from) { return o }
    let mut s = vec![from];
    o[from] = true;
    while let Some(i) = s.pop() {
        let (x, y) = ((i % w) as isize, (i / w) as isize);
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)].into_iter().take(if all { 8 } else { 4 }) {
            let (a, b) = (x + dx, y + dy);
            if a < 0 || b < 0 || a >= w as isize || b >= h as isize { continue }
            let j = b as usize * w + a as usize;
            if !o[j] && on(j) { o[j] = true; s.push(j) }
        }
    }
    o
}

// ---- smoothed along its edges (calm_badges.py) ----
fn along(m: &[Map], reach: usize, wide: f32) -> Vec<Map> {
    let (w, h) = (m[0].w, m[0].h);
    let (mut xx, mut yy, mut xy) = (Map::new(w, h), Map::new(w, h), Map::new(w, h));
    for c in m {
        let g = c.soft(1.6);
        let at = |x: isize, y: isize| { let r = |a: isize, n: usize| (if a < 0 { -a } else if a >= n as isize { 2 * n as isize - 2 - a } else { a }) as usize; g.v[r(y, h) * w + r(x, w)] };
        for y in 0..h as isize {
            for x in 0..w as isize {
                let gx = at(x + 1, y - 1) - at(x - 1, y - 1) + 2.0 * (at(x + 1, y) - at(x - 1, y)) + at(x + 1, y + 1) - at(x - 1, y + 1);
                let gy = at(x - 1, y + 1) - at(x - 1, y - 1) + 2.0 * (at(x, y + 1) - at(x, y - 1)) + at(x + 1, y + 1) - at(x + 1, y - 1);
                let i = y as usize * w + x as usize;
                xx.v[i] += gx * gx; yy.v[i] += gy * gy; xy.v[i] += gx * gy;
            }
        }
    }
    let (xx, yy, xy) = (xx.soft(wide), yy.soft(wide), xy.soft(wide));
    let mut dir = vec![(0f32, 0f32); w * h];
    let mut sure = Map::new(w, h);
    for i in 0..w * h {
        let (a, b, c) = (xx.v[i], yy.v[i], xy.v[i]);
        let t = 0.5 * (2.0 * c).atan2(a - b) + std::f32::consts::FRAC_PI_2;
        dir[i] = (t.cos(), t.sin());
        sure.v[i] = ((a - b) * (a - b) + 4.0 * c * c).sqrt() / (a + b + 1e-9);
    }
    let fade: Vec<f32> = (0..=reach).map(|k| (-2.0 * (k * k) as f32 / (reach * reach) as f32).exp()).collect();
    // everything about a dot side by side: how sure its edge is, then the maps
    let n = m.len() + 1;
    let mut all = vec![0f32; n * w * h];
    for (i, a) in all.chunks_exact_mut(n).enumerate() { a[0] = sure.v[i]; for (a, m) in a[1..].iter_mut().zip(m) { *a = m.v[i] } }
    let (mx, my) = (w as f32 - 1.0, h as f32 - 1.0);
    let mut out = m.to_vec();
    let mut sum = vec![0f32; n - 1];
    for i in 0..w * h {
        if sure.v[i] <= 0.55 { continue }
        let mut total = 1f32;
        for (s, m) in sum.iter_mut().zip(m) { *s = m.v[i] }
        for side in [1f32, -1.0] {
            let (mut x, mut y, mut t, mut ok) = ((i % w) as f32, (i / w) as f32, (dir[i].0 * side, dir[i].1 * side), ((sure.v[i] - 0.55) / 0.35).clamp(0.0, 1.0));
            for fade in &fade[1..] {
                x += t.0; y += t.1;
                let (u, v) = (x.clamp(0.0, mx), y.clamp(0.0, my));
                let d = dir[(v + 0.5) as usize * w + (u + 0.5) as usize];
                let dot = d.0 * t.0 + d.1 * t.1;
                ok *= ((dot.abs() - 0.85) / 0.1).clamp(0.0, 1.0);
                if ok <= 0.0 { break }
                let (c, r) = (u as usize, v as usize);
                let (a, b) = (u - c as f32, v - r as f32);
                let (p, q, right) = (n * (r * w + c), n * ((r + 1).min(h - 1) * w + c), if c + 1 < w { n } else { 0 });
                let (k0, k1, k2, k3) = ((1.0 - a) * (1.0 - b), a * (1.0 - b), (1.0 - a) * b, a * b);
                let (g0, g1, g2, g3) = (&all[p..p + n], &all[p + right..p + right + n], &all[q..q + n], &all[q + right..q + right + n]);
                ok *= ((g0[0] * k0 + g1[0] * k1 + g2[0] * k2 + g3[0] * k3 - 0.4) / 0.3).clamp(0.0, 1.0);
                if ok <= 0.0 { break }
                t = if dot < 0.0 { (-d.0, -d.1) } else { d };
                let f = ok * fade;
                for (j, s) in sum.iter_mut().enumerate() { *s += (g0[j + 1] * k0 + g1[j + 1] * k1 + g2[j + 1] * k2 + g3[j + 1] * k3) * f }
                total += f;
            }
        }
        for (o, s) in out.iter_mut().zip(&sum) { o.v[i] = s / total }
    }
    out
}
fn byte(v: f32) -> u8 { v.clamp(0.0, 255.0) as u8 }
/// The slopes and the shape, as bytes; calmed.
fn relief(m: [Map; 3]) -> Vec<Map> {
    let b: Vec<Map> = m.iter().map(|m| m.on(|v| byte(v) as f32 / 255.0)).collect();
    along(&along(&b, 13, 5.0), 26, 9.0).iter().map(|m| m.on(|v| byte(v * 255.0 + 0.5) as f32)).collect()
}

// ---- a white logo turned into metal (badge.py) ----
/// Larger, as Pillow's bicubic does it (rounded to bytes after each direction).
fn larger(a: &Map, w: usize, h: usize) -> Map {
    let one = |a: &Map, n: usize| {
        let s = a.w as f64 / n as f64;
        let mut o = Map::new(n, a.h);
        let f = |x: f64| { let x = x.abs(); if x < 1.0 { (1.5 * x - 2.5) * x * x + 1.0 } else if x < 2.0 { ((-0.5 * x + 2.5) * x - 4.0) * x + 2.0 } else { 0.0 } };
        for x in 0..n {
            let c = (x as f64 + 0.5) * s;
            let (lo, hi) = (((c - 2.0 + 0.5) as isize).max(0) as usize, ((c + 2.0 + 0.5) as usize).min(a.w));
            let k: Vec<f64> = (lo..hi).map(|i| f(i as f64 + 0.5 - c)).collect();
            let t: f64 = k.iter().sum();
            for y in 0..a.h { o.v[y * n + x] = (k.iter().enumerate().map(|(i, k)| a.v[y * a.w + lo + i] as f64 * k).sum::<f64>() / t + 0.5).floor().clamp(0.0, 255.0) as f32 }
        }
        o
    };
    one(&one(a, w).turned(), h).turned()
}
fn metal(logo: &Pic) -> Vec<Map> {
    const Q: usize = 4;
    const M: usize = N * Q;
    let on: Vec<(usize, usize)> = (0..logo.px.len()).filter(|&i| logo.px[i][3] > 8).map(|i| (i % logo.w, i / logo.w)).collect();
    let (x0, x1) = (on.iter().map(|p| p.0).min().unwrap_or(0), on.iter().map(|p| p.0).max().unwrap_or(logo.w - 1) + 1);
    let (y0, y1) = (on.iter().map(|p| p.1).min().unwrap_or(0), on.iter().map(|p| p.1).max().unwrap_or(logo.h - 1) + 1);
    let a = Map::of(x1 - x0, y1 - y0, |x, y| logo.px[(y + y0) * logo.w + x + x0][3] as f32);
    let k = M as f64 * 0.94 / a.w.max(a.h) as f64;
    let c = larger(&a, (a.w as f64 * k).round_ties_even() as usize, (a.h as f64 * k).round_ties_even() as usize).middle(M, false, 0.0);
    let f = c.on(|v| v / 255.0).soft(11.0);
    let m: Vec<bool> = f.v.iter().map(|&v| v > 0.5).collect();
    let wt = Map { w: M, h: M, v: m.iter().map(|&x| x as u8 as f32).collect() }.down(Q);
    let d = Map { w: M, h: M, v: inwards(&m, M, M) }.soft(3.0).on(|v| v / Q as f32);
    drop(m);
    let bevel = d.on(|d| { let t = (d / 15.0).clamp(0.0, 1.0); (1.0 - (1.0 - t) * (1.0 - t)).clamp(0.0, 1.0).sqrt() * 15.0 }).down(Q);
    let deep = d.v.iter().cloned().fold(0.0, f32::max).min(90.0);
    let dome = d.on(|d| 17.0 * ((d / deep).clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2).sin()).down(Q);
    let dome = dome.with(&wt, |a, b| a * b).soft(8.0).with(&wt.soft(8.0), |a, b| a / b.max(0.02)).with(&wt, |a, b| a * b);
    let (gx, gy) = bevel.soft(1.7).with(&dome.soft(2.2), |a, b| a + b).slopes();
    let e = |g: f32| (127.5 + 127.5 * (-g * 0.85).tanh()).clamp(0.0, 255.0).round_ties_even();
    let cover = f.on(|v| ((v - 0.5) * 9.0 + 0.5).clamp(0.0, 1.0)).down(Q);
    relief([gx.on(e), gy.on(|g| e(-g)), cover.on(|v| (v * 255.0).round_ties_even())])
}

// ---- a badge as the car wears it (gen_badges.py) ----
fn shares(a: &[[f32; 3]], w: usize, h: usize, pal: &[[f32; 3]]) -> Vec<Map> {
    let dist = |a: &[f32; 3], b: &[f32; 3]| (0..3).map(|c| (a[c] - b[c]).powi(2)).sum::<f32>().sqrt();
    // flat: hardly any change round it
    let flat: Vec<bool> = (0..w * h).map(|i| {
        let (x, y) = (i % w, i / w);
        (0..3).all(|c| {
            let (mut lo, mut hi) = (f32::MAX, f32::MIN);
            for v in y.saturating_sub(1)..(y + 2).min(h) { for u in x.saturating_sub(1)..(x + 2).min(w) { lo = lo.min(a[v * w + u][c]); hi = hi.max(a[v * w + u][c]) } }
            hi - lo < 14.0
        })
    }).collect();
    let lab: Vec<usize> = a.iter().map(|p| (0..pal.len()).min_by(|&i, &j| dist(p, &pal[i]).total_cmp(&dist(p, &pal[j]))).unwrap()).collect();
    let near: Vec<Vec<bool>> = (0..pal.len()).map(|k| grow(&(0..w * h).map(|i| lab[i] == k && flat[i]).collect::<Vec<_>>(), w, h, &[2; 5], false)).collect();
    let mut o = vec![Map::new(w, h); pal.len()];
    for i in 0..w * h {
        let (mut best, mut is) = (1e9f32, (0, 0, 0f32));
        for k in 0..pal.len() { let c = dist(&a[i], &pal[k]) + if near[k][i] { 0.0 } else { 60.0 }; if c < best { best = c; is = (k, k, 0.0) } }
        for k in 0..pal.len() {
            for j in k + 1..pal.len() {
                let v: [f32; 3] = std::array::from_fn(|c| pal[j][c] - pal[k][c]);
                let t = ((0..3).map(|c| (a[i][c] - pal[k][c]) * v[c]).sum::<f32>() / v.iter().map(|x| x * x).sum::<f32>()).clamp(0.0, 1.0);
                let c = dist(&a[i], &std::array::from_fn(|c| pal[k][c] + t * v[c])) + if near[k][i] && near[j][i] { 1.5 } else { 60.0 };
                if c < best { best = c; is = (k, j, t) }
            }
        }
        o[is.0].v[i] = 1.0 - is.2;
        if is.0 != is.1 { o[is.1].v[i] = is.2 }
    }
    o
}
fn worn(b: &Car, colours: &Pic, r: &Pic) -> (Vec<Map>, [Map; 3], Map) {
    const Q: usize = 2;
    const M: usize = N * Q;
    let (w, h) = (r.w, r.h);
    // where it is on the sheet: what stands out round that dot, its holes filled
    let me: Vec<bool> = if let Some([x, y, z]) = b.disc {
        let (x, y, z) = (x.round(), y.round(), z.round());
        (0..w * h).map(|i| { let (a, c) = ((i % w) as f64 - x, (i / w) as f64 - y); a * a + c * c <= z * z + z * 0.8 }).collect()
    } else {
        let (pw, ph) = (w + 2, h + 2);
        let flat = |i: usize| { let (x, y) = (i % pw, i / pw); if x == 0 || y == 0 || x > w || y > h { return true } let p = r.px[(y - 1) * w + x - 1]; (p[0] as i32 - 128).abs().max((p[1] as i32 - 128).abs()) <= b.thr };
        let ground = piece(&flat, pw, ph, 0, false);
        let up = piece(&|i| !ground[(i / w + 1) * pw + i % w + 1], w, h, b.at[1] * w + b.at[0], true);
        let round = piece(&|i| { let (x, y) = (i % pw, i / pw); x == 0 || y == 0 || x > w || y > h || !up[(y - 1) * w + x - 1] }, pw, ph, 0, false);
        (0..w * h).map(|i| !round[(i / w + 1) * pw + i % w + 1]).collect()
    };
    let on: Vec<(usize, usize)> = (0..w * h).filter(|&i| me[i]).map(|i| (i % w, i / w)).collect();
    let (x0, x1, y0, y1) = (on.iter().map(|p| p.0).min().unwrap(), on.iter().map(|p| p.0).max().unwrap(), on.iter().map(|p| p.1).min().unwrap(), on.iter().map(|p| p.1).max().unwrap());
    let (bw, bh) = (x1 - x0 + 1, y1 - y0 + 1);
    let m = ((0.03 * bw.max(bh) as f64) as usize).clamp(2, 6);
    let k = M as f64 * 0.94 / bw.max(bh) as f64;
    let (sw, sh) = (((bw + 2 * m) as f64 * k).round_ties_even() as usize, ((bh + 2 * m) as f64 * k).round_ties_even() as usize);
    // the badge's part of a sheet, large (s: that sheet's size against the relief's); outside of the sheet: `fill`
    let cut = |v: &Map, s: f64| {
        let cubic = |t: f32| { let a = -0.75f32; let c = |x: f32| if x < 1.0 { ((a + 2.0) * x - (a + 3.0)) * x * x + 1.0 } else { ((a * x - 5.0 * a) * x + 8.0 * a) * x - 4.0 * a }; [c(1.0 + t), c(t), c(1.0 - t), c(2.0 - t)] };
        let line = |from: f64, n: usize| -> Vec<(isize, [f32; 4])> { (0..n).map(|i| { let x = (i as f64 + 0.5) * s / k + from * s - 0.5; let f = x.floor(); (f as isize - 1, cubic((x - f) as f32)) }).collect() };
        let (cx, cy) = (line(x0 as f64 - m as f64, sw), line(y0 as f64 - m as f64, sh));
        let at = |x: isize, y: isize| if x < 0 || y < 0 || x >= v.w as isize || y >= v.h as isize { 0.0 } else { v.v[y as usize * v.w + x as usize] };
        let half: Vec<Vec<f32>> = { let lo = cy[0].0; let hi = cy[sh - 1].0 + 4; (lo..hi).map(|y| cx.iter().map(|(x, c)| (0..4).map(|i| at(x + i as isize, y) * c[i]).sum()).collect()).collect() };
        Map::of(sw, sh, |x, y| (0..4).map(|i| half[(cy[y].0 - cy[0].0) as usize + i][x] * cy[y].1[i]).sum())
    };
    let bit = |v: &[bool]| Map { w, h, v: v.iter().map(|&x| x as u8 as f32).collect() };
    let cover: Vec<bool> = if let Some([ox, oy, ow, oh, deg]) = b.oval {
        let (c, s) = (deg.to_radians().cos(), deg.to_radians().sin());
        (0..sw * sh).map(|i| {
            let (x, y) = (((i % sw) as f64 + 0.5) / k + x0 as f64 - m as f64 - ox - 0.5, ((i / sw) as f64 + 0.5) / k + y0 as f64 - m as f64 - oy - 0.5);
            ((x * c + y * s) / (ow / 2.0)).powi(2) + ((y * c - x * s) / (oh / 2.0)).powi(2) < 1.0
        }).collect()
    } else { cut(&bit(&me).soft(1.25), 1.0).v.iter().map(|&v| v > 0.5).collect() };
    let keep = grow(&me, w, h, &[1; 3], false);
    let slope = |c: usize| cut(&Map { w, h, v: (0..w * h).map(|i| if !keep[i] { 0.0 } else if c == 0 { r.px[i][0] as f32 / 127.5 - 1.0039 } else { 1.0039 - r.px[i][1] as f32 / 127.5 }).collect() }.soft(0.55), 1.0);
    let (mut sx, mut sy) = (slope(0), slope(1));
    // the colours: shares of the few flat ones, made large, the largest share wins
    let (cw, ch) = (colours.w, colours.h);
    let s = cw as f64 / w as f64;
    let inside: Vec<bool> = (0..cw * ch).map(|i| me[((i / cw) * h / ch) * w + (i % cw) * w / cw]).collect();
    let on: Vec<(usize, usize)> = (0..cw * ch).filter(|&i| inside[i]).map(|i| (i % cw, i / cw)).collect();
    let (ax, bx) = (on.iter().map(|p| p.0).min().unwrap().saturating_sub(4), (on.iter().map(|p| p.0).max().unwrap() + 5).min(cw));
    let (ay, by) = (on.iter().map(|p| p.1).min().unwrap().saturating_sub(4), (on.iter().map(|p| p.1).max().unwrap() + 5).min(ch));
    let (pw, ph) = (bx - ax, by - ay);
    let part: Vec<[f32; 3]> = (0..pw * ph).map(|i| { let p = colours.px[(ay + i / pw) * cw + ax + i % pw]; [p[0] as f32, p[1] as f32, p[2] as f32] }).collect();
    let sh_ = shares(&part, pw, ph, &b.palette);
    let big: Vec<Map> = sh_.iter().enumerate().map(|(c, q)| {
        let whole = Map::of(cw, ch, |x, y| if (ax..bx).contains(&x) && (ay..by).contains(&y) { q.v[(y - ay) * pw + x - ax] } else { (c == b.metal[0]) as u8 as f32 });
        cut(&whole.soft(0.45), s)
    }).collect();
    let win: Vec<usize> = (0..sw * sh).map(|i| (0..big.len()).fold(0, |a, c| if big[c].v[i] > big[a].v[i] { c } else { a })).collect();
    let mut enamel: Vec<bool> = win.iter().map(|c| !b.metal.contains(c)).collect();
    let deep = inwards(&cover, sw, sh);
    let kept = open(&(0..sw * sh).map(|i| enamel[i] && cover[i]).collect::<Vec<_>>(), sw, sh, 19);
    for i in 0..sw * sh { enamel[i] &= kept[i] || deep[i] >= 26.0 }      // (a hair of colour along the outline is the cut's, not the badge's)
    let mut col = [Map::new(sw, sh), Map::new(sw, sh), Map::new(sw, sh)];
    if enamel.iter().any(|&x| x) {      // under the metal the colour next to it, so that nothing dark shows at an edge
        let (_, at) = near(&enamel, sw, sh);
        for (c, m) in col.iter_mut().enumerate() { for i in 0..sw * sh { m.v[i] = b.palette[win[at[i] as usize]][c] } }
    }
    // its own edge, rounded, on top of the game's relief
    let hgt = Map { w: sw, h: sh, v: deep }.soft(1.5).on(|d| { let t = (d / Q as f32 / 13.0).clamp(0.0, 1.0); (1.0 - (1.0 - t) * (1.0 - t)).clamp(0.0, 1.0).sqrt() * 13.0 }).soft(2.4);
    let (gx, gy) = hgt.slopes();
    for i in 0..sw * sh {
        let (x, y) = (sx.v[i] - gx.v[i] * Q as f32 * 0.8 * 0.85, sy.v[i] + gy.v[i] * Q as f32 * 0.8 * 0.85);
        let l = ((x * x + y * y).sqrt() / 0.97).max(1.0);
        sx.v[i] = x / l; sy.v[i] = y / l;
    }
    let small = |m: Map, edge: bool| m.middle(M, edge, 0.0).down(Q);
    let flag = |v: Vec<bool>| Map { w: sw, h: sh, v: v.into_iter().map(|x| x as u8 as f32).collect() };
    let c = small(flag(cover.clone()), false);
    let e = small(flag((0..sw * sh).map(|i| enamel[i] && cover[i]).collect()), false).with(&c, |e, c| if c > 0.02 { e / c } else { 0.0 });
    let (sx, sy) = (small(sx, false), small(sy, false));
    let col = col.map(|m| small(m, true).on(|v| byte(v + 0.5) as f32));
    let share = e.on(|v| byte(255.0 * v.clamp(0.0, 1.0) + 0.5) as f32 / 255.0);
    let raw = [sx.on(|v| 128.0 + 127.5 * v), sy.on(|v| 128.0 + 127.5 * v), c.on(|v| 255.0 * v + 0.5)];
    let (col, share) = enamels(b, raw[2].on(|v| byte(v) as f32 / 255.0), col, share);
    (relief(raw), col, share)
}
/// The enamel, its edges calmed too (calm_badges.py, calm_colours).
fn enamels(b: &Car, shape: Map, col: [Map; 3], mut share: Map) -> ([Map; 3], Map) {
    let on: Vec<bool> = share.v.iter().zip(&shape.v).map(|(a, b)| *a > 0.5 && *b > 0.5).collect();
    let total = on.iter().filter(|x| **x).count();
    if total == 0 { return (col, share) }
    let mut count = std::collections::HashMap::<[u8; 3], usize>::new();
    for i in (0..on.len()).filter(|&i| on[i]) { *count.entry(std::array::from_fn(|c| col[c].v[i] as u8)).or_default() += 1 }
    let mut q: Vec<([u8; 3], usize)> = count.into_iter().collect();
    q.sort_by_key(|x| (std::cmp::Reverse(x.1), x.0));
    let mut pal: Vec<[f32; 3]> = vec![];
    for (c, n) in q {
        if (n as f32) < f32::max(60.0, 0.002 * total as f32) { break }
        let c = c.map(|x| x as f32);
        if pal.iter().all(|p| (0..3).map(|i| (p[i] - c[i]).abs()).sum::<f32>() > 24.0) { pal.push(c) }
    }
    let lab: Vec<usize> = (0..on.len()).map(|i| { let d = |p: &[f32; 3]| (0..3).map(|c| (p[c] - col[c].v[i]).powi(2)).sum::<f32>(); (0..pal.len()).min_by(|&a, &b| d(&pal[a]).total_cmp(&d(&pal[b]))).unwrap_or(0) }).collect();
    let deep = inwards(&shape.v.iter().map(|&v| v > 0.5).collect::<Vec<_>>(), N, N);
    let wide = grow(&open(&on, N, N, 9), N, N, &[1; 3], false);
    for i in 0..on.len() { if !wide[i] && deep[i] < 13.0 { share.v[i] = 0.0 } }
    if let Some(hair) = b.hair {
        let d = |p: &[f32; 3]| (0..3).map(|c| (p[c] - hair[c]).abs()).sum::<f32>();
        let k = (0..pal.len()).min_by(|&a, &b| d(&pal[a]).total_cmp(&d(&pal[b]))).unwrap();
        let wide = grow(&open(&(0..on.len()).map(|i| lab[i] == k && on[i]).collect::<Vec<_>>(), N, N, 15), N, N, &[2; 5], false);
        for i in 0..on.len() { if lab[i] == k && !wide[i] { share.v[i] = 0.0 } }
    }
    // outside of the badge its colours go on, so that its own outline doesn't pull at them
    let (_, go) = near(&shape.v.iter().map(|&v| v > 0.5).collect::<Vec<_>>(), N, N);
    let s: Vec<f32> = go.iter().map(|&i| share.v[i as usize]).collect();
    let l: Vec<usize> = go.iter().map(|&i| lab[i as usize]).collect();
    let mut m: Vec<Map> = (0..pal.len()).map(|k| Map { w: N, h: N, v: (0..s.len()).map(|i| if l[i] == k { s[i] } else { 0.0 }).collect() }).collect();
    m.push(Map { w: N, h: N, v: s.iter().map(|s| 1.0 - s).collect() });
    let m = along(&along(&m, 13, 5.0), 26, 9.0);
    let (mut o, mut a) = (col.clone(), Map::new(N, N));
    for i in 0..on.len() {
        let en = 1.0 - m[pal.len()].v[i];
        let most = (0..pal.len()).map(|k| m[k].v[i]).fold(0.0, f32::max);
        let p: Vec<f32> = (0..pal.len()).map(|k| (m[k].v[i] - 0.5 * most).max(0.0)).collect();
        let t: f32 = p.iter().sum();
        if en > 0.004 && t > 1e-4 { for c in 0..3 { o[c].v[i] = byte(p.iter().zip(&pal).map(|(p, q)| p * q[c]).sum::<f32>() / t + 0.5) as f32 } }
        a.v[i] = byte((if shape.v[i] > 0.0 { ((en - 0.5) * 1.25 + 0.5).clamp(0.0, 1.0) } else { share.v[i] }) * 255.0 + 0.5) as f32;
    }
    (o, a)
}
fn png(w: usize, dots: &[u8], alpha: bool) -> Result<Vec<u8>> {
    let mut o = vec![];
    let mut e = png::Encoder::new(&mut o, w as u32, N as u32);
    e.set_color(if alpha { png::ColorType::Rgba } else { png::ColorType::Rgb });
    e.set_compression(png::Compression::Balanced);
    e.write_header()?.write_image_data(dots)?;
    Ok(o)
}
fn key(s: &str) -> Result<u64> { u64::from_str_radix(s, 16).context("a key that isn't one") }
/// A maker's logo in metal, 1024 x 1024.
pub fn maker(ui: &Store, m: &Maker) -> Result<Vec<u8>> {
    let r = metal(&ui.read(key(&m.logo)?)?);
    png(N, &(0..N * N).flat_map(|i| [r[0].v[i] as u8, r[1].v[i] as u8, r[2].v[i] as u8]).collect::<Vec<_>>(), false)
}
/// A badge as the cars wear it, 2048 x 1024.
pub fn car(cars: &Store, b: &Car) -> Result<Vec<u8>> {
    let (r, col, share) = worn(b, &cars.read(key(&b.colours)?)?, &cars.read(key(&b.relief)?)?);
    let mut o = Vec::with_capacity(N * N * 8);
    for y in 0..N {
        for x in 0..N { let i = y * N + x; o.extend([r[0].v[i] as u8, r[1].v[i] as u8, r[2].v[i] as u8, 255]) }
        for x in 0..N { let i = y * N + x; o.extend([col[0].v[i] as u8, col[1].v[i] as u8, col[2].v[i] as u8, share.v[i] as u8]) }
    }
    png(2 * N, &o, true)
}
/// Where the two stores are in the game's folder.
pub fn stores(game: &Path) -> (std::path::PathBuf, std::path::PathBuf) { let t = game.join("data").join("ttdb"); (t.join("vehicles").join("ttdb_vehicles.ttpf"), t.join("ui").join("ttdb_ui.ttpf")) }
