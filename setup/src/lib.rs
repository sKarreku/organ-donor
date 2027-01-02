//! ORGAN DONOR's models, made from the player's own game.
//!
//! The recipe (`organdonor.recipe`) holds none of the game's shapes. For every engine it says which corners of which
//! of the game's own car models to take, by how much to move them (`View`), and what of ours comes on top (turbos,
//! superchargers, pipes, the walls that close an engine's open sides). `dictionary` makes the game's part out of the
//! player's files; what the recipe adds is packed against exactly that (zstd with that dictionary in front), so it can
//! be unpacked only where the game is. Every finished file is checked against its SHA-256.
pub mod badge;
pub mod install;
pub mod port;
pub mod tex;
pub mod update;

use anyhow::{anyhow, bail, ensure, Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;
use vicerpf_core::{exe::Exe, hash::name64, rpf::{Archive, Entry}};

pub const MAGIC: &[u8; 8] = b"ORGDON01";
pub const EXE: &str = "game_scarlett_master.exe";
pub const WINDOW: u32 = 27;

/// One of the game's files: an archive on disk, the archives inside it, the entry; its type and what it must be.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Source { pub path: Vec<String>, pub ext: String, pub sha: String }
/// What was done to the corners' places between the game's model and ours, in this order.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum Step {
    /// pressed together below z0, everything above it lower by G: the low version of an engine
    Low(f64, f64),
    /// written into a model (as `View::enc`) and read from it again: the engines with a turbo were made from the finished plain ones
    Kept([u32; 7]),
    /// kept with 32 bits only
    Single,
}
/// All corners of one of the game's shapes (`src`, `geo`: its number in the model), moved by `add`, then `steps`, and written the
/// way one of our models has them (`enc`: its axes' order, three starts and three steps, as they stand in it).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct View { pub src: usize, pub geo: usize, pub add: [f64; 3], pub steps: Vec<Step>, pub enc: [u32; 7] }
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Out { pub name: String, pub len: usize, pub sha: String }
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Family { pub name: String, pub sources: Vec<Source>, pub shapes: Vec<(usize, usize)>, pub views: Vec<View>, pub outs: Vec<Out>, pub at: u64, pub len: u64 }
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Recipe { pub version: String, pub game: String, pub game_stamp: u32, pub families: Vec<Family> }

pub fn sha(b: &[u8]) -> String { Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect() }

// ---- the game's models ----
const V: u64 = 0x5000_0000;
const P: u64 = 0x6000_0000;
/// A decoded resource: the block with its tables, the block with corners and triangles.
pub struct Rsc { pub v: Vec<u8>, pub p: Vec<u8> }
/// A shape: where its corners' data is, how many there are; per kind of data (52 of them) where in there, how big, what format.
#[derive(Clone, Debug)]
pub struct Geo { pub data: usize, pub bytes: usize, pub n: usize, pub slots: Vec<(usize, usize, usize, u8)> }
impl Rsc {
    pub fn new(mut d: Vec<u8>, virt: usize) -> Result<Rsc> {
        ensure!(virt <= d.len(), "a resource shorter than it says");
        let p = d.split_off(virt);
        Ok(Rsc { v: d, p })
    }
    /// A file of ours: a header of 16 bytes in front.
    pub fn loose(d: &[u8]) -> Result<Rsc> {
        ensure!(d.len() >= 16 && &d[..4] == b"RSC8", "not a resource");
        let vs = u32::from_le_bytes(d[8..12].try_into()?) as usize & 0x7FFF_FFF0;
        Rsc::new(d[16..].to_vec(), vs)
    }
    fn u16(&self, o: usize) -> Result<usize> { Ok(u16::from_le_bytes(self.v.get(o..o + 2).context("outside")?.try_into()?) as usize) }
    fn u32(&self, o: usize) -> Result<usize> { Ok(u32::from_le_bytes(self.v.get(o..o + 4).context("outside")?.try_into()?) as usize) }
    fn u64(&self, o: usize) -> Result<u64> { Ok(u64::from_le_bytes(self.v.get(o..o + 8).context("outside")?.try_into()?)) }
    fn ptr(&self, o: usize) -> Result<usize> { self.opt(o)?.ok_or_else(|| anyhow!("no pointer at {o:x}")) }
    fn opt(&self, o: usize) -> Result<Option<usize>> { let q = self.u64(o)?; Ok((V..V + self.v.len() as u64).contains(&q).then(|| (q - V) as usize)) }
    /// The shapes of its finest models. `car`: a .zft, whose drawable hangs at +0x18; otherwise the file is the drawable.
    pub fn shapes(&self, car: bool) -> Result<Vec<Geo>> {
        let d = if car { self.ptr(0x18)? } else { 0 };
        let mut out = vec![];
        let Some(list) = self.opt(d + 0x50)? else { return Ok(out) };
        let (arr, n) = (self.ptr(list)?, self.u16(list + 8)?);
        for i in 0..n {
            let Some(m) = self.opt(arr + 8 * i)? else { continue };
            let (ga, gn) = (self.ptr(m + 8)?, self.u16(m + 0x10)?);
            for k in 0..gn {
                let g = self.ptr(ga + 8 * k)?;
                let vb = self.ptr(g + 8)?;
                let bytes = self.u32(vb + 8)? * (self.u16(vb + 0xC)? & 0xFFF);
                let data = self.u64(vb + 0x18)?.checked_sub(P).context("no corners")? as usize;
                let q = self.ptr(vb + 0x40)?;
                let n = self.u32(q + 0x138)? >> 10;
                let mut slots = vec![];
                for s in 0..52 {
                    let f = *self.v.get(q + 0x104 + s).context("outside")?;
                    if f != 0 { slots.push((s, self.u32(q + 4 * s)?, self.v[q + 0xD0 + s] as usize, f)) }
                }
                ensure!(data + bytes <= self.p.len(), "corners outside the file");
                ensure!(slots.iter().all(|s| s.1 + s.2 * n <= bytes), "a kind of data outside its shape");
                out.push(Geo { data, bytes, n, slots });
            }
        }
        Ok(out)
    }
    /// How a shape's places are written (see `View::enc`); None: not in the packed form.
    pub fn enc(&self, g: &Geo) -> Option<[u32; 7]> {
        let s = g.slots.iter().find(|s| s.0 == 0)?;
        if s.2 != 8 || s.3 != 0x10 { return None }
        let w = |k: usize| u32::from_le_bytes(self.p[g.data + 0x60 + 4 * k..g.data + 0x64 + 4 * k].try_into().unwrap());
        (w(3) < 3).then(|| [w(3), w(0), w(1), w(2), w(4), w(5), w(6)])
    }
    /// The places of a shape's corners, in metres.
    pub fn places(&self, g: &Geo) -> Result<Vec<[f64; 3]>> {
        let s = g.slots.iter().find(|s| s.0 == 0).context("a shape without places")?;
        let at = g.data + s.1;
        if s.3 == 6 {
            return Ok((0..g.n).map(|i| std::array::from_fn(|k| f32::from_le_bytes(self.p[at + 12 * i + 4 * k..at + 12 * i + 4 * k + 4].try_into().unwrap()) as f64)).collect());
        }
        let e = Enc::new(&self.enc(g).context("places in a form this program doesn't know")?);
        Ok((0..g.n).map(|i| e.place(u64::from_le_bytes(self.p[at + 8 * i..at + 8 * i + 8].try_into().unwrap()))).collect())
    }
}
/// The packed form of places: 24 + 24 + 16 bits, the shortest axis last.
struct Enc { code: usize, start: [f64; 3], step: [f64; 3] }
impl Enc {
    fn new(e: &[u32; 7]) -> Enc { Enc { code: e[0] as usize, start: std::array::from_fn(|k| f32::from_bits(e[1 + k]) as f64), step: std::array::from_fn(|k| f32::from_bits(e[4 + k]) as f64) } }
    fn place(&self, q: u64) -> [f64; 3] {
        const BACK: [[usize; 3]; 3] = [[2, 1, 0], [1, 2, 0], [0, 1, 2]];
        let f = [(q >> 8 & 0xFF_FFFF) as f64, ((q >> 32 & 0xFFFF) << 8 | q & 0xFF) as f64, (q >> 48) as f64];
        let v: [f64; 3] = std::array::from_fn(|k| f[k] * self.step[k] + self.start[k]);
        std::array::from_fn(|k| v[BACK[self.code][k]])
    }
    fn word(&self, p: &[f64; 3]) -> u64 {
        const PER: [[usize; 3]; 3] = [[2, 1, 0], [2, 0, 1], [0, 1, 2]];
        const TOP: [f64; 3] = [0xFF_FFFF as f64, 0xFF_FFFF as f64, 0xFFFF as f64];
        let f: [u64; 3] = std::array::from_fn(|k| ((p[PER[self.code][k]] - self.start[k]) / self.step[k]).round_ties_even().clamp(0.0, TOP[k]) as u64);
        f[0] << 8 | f[1] & 0xFF | (f[1] >> 8) << 32 | f[2] << 48
    }
}
/// The corners' places once moved, in the packed form of `v.enc`, 8 bytes each.
pub fn view(places: &[[f64; 3]], v: &View) -> Vec<u8> {
    let kept: Vec<Option<Enc>> = v.steps.iter().map(|s| if let Step::Kept(e) = s { Some(Enc::new(e)) } else { None }).collect();
    let enc = Enc::new(&v.enc);
    let mut out = Vec::with_capacity(places.len() * 8);
    for p in places {
        let mut q: [f64; 3] = std::array::from_fn(|k| p[k] + v.add[k]);
        for (s, e) in v.steps.iter().zip(&kept) {
            match (s, e) {
                (Step::Low(z0, g), _) => { let z = q[2]; q[2] = if z < *z0 { if z > 0.0 { z * (z0 - g) / z0 } else { z } } else { z - g } }
                (_, Some(e)) => q = e.place(e.word(&q)),
                _ => q = q.map(|x| x as f32 as f64),
            }
        }
        out.extend(enc.word(&q).to_le_bytes());
    }
    out
}
/// What the game's files give for a family, in the order the recipe was packed against.
pub fn dictionary(files: &[(Rsc, String)], shapes: &[(usize, usize)], views: &[View]) -> Result<Vec<u8>> {
    let geos: Vec<Vec<Geo>> = files.iter().map(|(r, ext)| if ext == "ztyp" { Ok(vec![]) } else { r.shapes(ext == "zft") }).collect::<Result<_>>()?;
    let mut d = vec![];
    for (r, ext) in files { d.extend(&r.v); if ext == "ztyp" { d.extend(&r.p) } }
    for &(s, g) in shapes { let g = geos.get(s).and_then(|x| x.get(g)).context("a shape that isn't there")?; d.extend(&files[s].0.p[g.data..g.data + g.bytes]) }
    let mut at: HashMap<(usize, usize), Vec<[f64; 3]>> = HashMap::new();
    for v in views {
        let g = geos.get(v.src).and_then(|x| x.get(v.geo)).context("a shape that isn't there")?;
        if !at.contains_key(&(v.src, v.geo)) { at.insert((v.src, v.geo), files[v.src].0.places(g)?); }
        d.extend(view(&at[&(v.src, v.geo)], v));
    }
    Ok(d)
}

// ---- the game's archives (only ever read) ----
pub struct Game { exe: Exe, dir: std::path::PathBuf, open: Mutex<HashMap<String, std::sync::Arc<Archive>>> }
/// When the game's program was built (its PE header): says which version it is.
pub fn stamp(exe: &Path) -> Result<u32> {
    use std::io::Read;
    let mut b = vec![0u8; 4096];
    let n = std::fs::File::open(exe)?.read(&mut b)?;
    let at = u32::from_le_bytes(b.get(0x3C..0x40).context("not a program")?.try_into()?) as usize;
    ensure!(n > at + 12 && &b[at..at + 4] == b"PE\0\0", "not a program");
    Ok(u32::from_le_bytes(b[at + 8..at + 12].try_into()?))
}
impl Game {
    pub fn open(dir: &Path) -> Result<Game> { Ok(Game { exe: Exe::load(&dir.join(EXE)).context("the game's program couldn't be read")?, dir: dir.into(), open: Default::default() }) }
    fn ext(&self, e: &Entry) -> &str { e.ty.and_then(|t| self.exe.ext(t)).unwrap_or("") }
    fn archive(&self, path: &[String]) -> Result<std::sync::Arc<Archive>> {
        let key = path.join("/");
        if let Some(a) = self.open.lock().unwrap().get(&key) { return Ok(a.clone()) }
        let a = if path.len() == 1 { Archive::open(&self.exe, &self.dir.join(&path[0])).with_context(|| format!("{} couldn't be opened", path[0]))? } else {
            let (last, before) = path.split_last().unwrap();
            let a = self.archive(before)?;
            let h = name64(last.strip_suffix(".rpf").unwrap_or(last));
            let e = a.entries.iter().find(|e| e.name == h && a.is_archive(e)).with_context(|| format!("{last} isn't in {}", before.join("/")))?;
            a.nested(&self.exe, e, last)?
        };
        Ok(self.open.lock().unwrap().entry(key).or_insert_with(|| std::sync::Arc::new(a)).clone())
    }
    /// The file at a path (its archives, its name without the type), decoded.
    pub fn read(&self, path: &[String], ext: &str) -> Result<Rsc> {
        let (last, before) = path.split_last().context("no path")?;
        let a = self.archive(before)?;
        let h = name64(last);
        let mut e = a.entries.iter().filter(|e| e.name == h && self.ext(e).trim_start_matches('.') == ext);
        let e = e.next().with_context(|| format!("{last}.{ext} isn't in {}", before.join("/")))?;
        let d = a.read(&self.exe, e).with_context(|| format!("{last}.{ext} couldn't be read"))?;
        Rsc::new(d, e.virt as usize)
    }
}
pub fn rsc_sha(r: &Rsc) -> String { let mut h = Sha256::new(); h.update(&r.v); h.update(&r.p); h.finalize().iter().map(|x| format!("{x:02x}")).collect() }

// ---- the recipe ----
pub fn load(b: &[u8]) -> Result<(Recipe, usize)> {
    ensure!(b.len() > 16 && &b[..8] == MAGIC, "this isn't ORGAN DONOR's recipe, or it's from another version");
    let n = u64::from_le_bytes(b[8..16].try_into()?) as usize;
    let j = zstd::decode_all(b.get(16..16 + n).context("the recipe is cut off")?)?;
    Ok((serde_json::from_slice(&j)?, 16 + n))
}
/// The files of a family, made and checked.
pub fn make(game: &Game, f: &Family, blob: &[u8]) -> Result<Vec<(String, Vec<u8>)>> {
    let mut files = vec![];
    for s in &f.sources {
        let r = game.read(&s.path, &s.ext)?;
        if rsc_sha(&r) != s.sha { bail!("the game's {}.{} isn't the one this version of the mod was made for", s.path.last().unwrap(), s.ext) }
        files.push((r, s.ext.clone()));
    }
    let d = dictionary(&files, &f.shapes, &f.views)?;
    drop(files);
    let total: usize = f.outs.iter().map(|o| o.len).sum();
    let all = unpack(blob, &d, total)?;
    let (mut at, mut out) = (0, vec![]);
    for o in &f.outs {
        let b = all.get(at..at + o.len).context("the recipe is damaged")?.to_vec();
        ensure!(sha(&b) == o.sha, "{} didn't come out right", o.name);
        at += o.len;
        out.push((o.name.clone(), b));
    }
    Ok(out)
}
pub fn unpack(blob: &[u8], dict: &[u8], total: usize) -> Result<Vec<u8>> {
    let mut c = zstd::zstd_safe::DCtx::create();
    let e = |x| anyhow!("the recipe couldn't be unpacked: {}", zstd::zstd_safe::get_error_name(x));
    c.set_parameter(zstd::zstd_safe::DParameter::WindowLogMax(WINDOW + 1)).map_err(e)?;
    c.ref_prefix(dict).map_err(e)?;
    let mut out = Vec::with_capacity(total);
    c.decompress(&mut out, blob).map_err(e)?;
    ensure!(out.len() == total, "the recipe is damaged");
    Ok(out)
}
