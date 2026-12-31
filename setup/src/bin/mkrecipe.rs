//! mkrecipe <game folder> <sources.json of mksources.py> <folder with the finished models> <out.recipe> [family,family,...]
//! Packs the finished models against what the player's game gives for them (see lib.rs). Says how much of the game's own
//! shapes would still stand in the recipe: corners found in the game's files whose places don't come out exactly ("loose").
use anyhow::{anyhow, ensure, Context, Result};
use odsetup::*;
use rayon::prelude::*;
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};

#[derive(Deserialize)]
struct Src { path: Vec<String>, ext: String, add: [f64; 3] }
#[derive(Deserialize)]
struct Fam { files: Vec<String>, src: Vec<Src>, sq: Vec<[f64; 2]> }

fn rows(r: &Rsc, g: &Geo, kinds: &[(usize, usize, u8)]) -> Option<Vec<Vec<u8>>> {
    let at: Option<Vec<(usize, usize)>> = kinds.iter().map(|k| g.slots.iter().find(|s| s.0 == k.0 && s.2 == k.1 && s.3 == k.2).map(|s| (g.data + s.1, s.2))).collect();
    let at = at?;
    Some((0..g.n).map(|i| at.iter().flat_map(|&(o, z)| r.p[o + i * z..o + i * z + z].iter().copied()).collect()).collect())
}
fn pack(all: &[u8], dict: &[u8], level: i32) -> Result<Vec<u8>> {
    use zstd::zstd_safe::{CCtx, CParameter as C, compress_bound, get_error_name};
    let e = |x| anyhow!("zstd: {}", get_error_name(x));
    let mut c = CCtx::create();
    c.set_parameter(C::CompressionLevel(level)).map_err(e)?;
    c.set_parameter(C::WindowLog(WINDOW)).map_err(e)?;
    c.set_parameter(C::EnableLongDistanceMatching(true)).map_err(e)?;
    c.ref_prefix(dict).map_err(e)?;
    let mut out = Vec::with_capacity(compress_bound(all.len()));
    c.compress2(&mut out, all).map_err(e)?;
    Ok(out)
}
#[derive(Default, Clone, Copy)]
struct Count { corners: usize, found: usize, exact: usize }

fn family(game: &Game, name: &str, f: &Fam, pack_dir: &std::path::Path) -> Result<(Family, Vec<u8>, Count, usize)> {
    let mut files = vec![];
    let mut sources = vec![];
    for s in &f.src {
        let r = game.read(&s.path, &s.ext)?;
        sources.push(Source { path: s.path.clone(), ext: s.ext.clone(), sha: rsc_sha(&r) });
        files.push((r, s.ext.clone()));
    }
    let geos: Vec<Vec<Geo>> = files.iter().map(|(r, e)| if e == "ztyp" { Ok(vec![]) } else { r.shapes(e == "zft") }).collect::<Result<_>>()?;
    let mut outs = vec![];
    let mut all = vec![];
    let mut views: Vec<View> = vec![];
    let mut shapes: Vec<(usize, usize)> = vec![];
    let mut n = Count::default();
    let mut index: HashMap<(usize, usize, Vec<(usize, usize, u8)>), Option<HashMap<Vec<u8>, Vec<u32>>>> = HashMap::new();
    let mut places: HashMap<(usize, usize), Vec<[f64; 3]>> = HashMap::new();
    // the plain engine first: the others are packed against it too
    let mut order: Vec<&String> = f.files.iter().collect();
    order.sort_by_key(|x| (x.trim_end_matches(".zdr").ends_with("_s"), x.len(), x.to_string()));
    for file in order {
        let b = std::fs::read(pack_dir.join(file))?;
        outs.push(Out { name: file.clone(), len: b.len(), sha: sha(&b) });
        if !files.is_empty() && file.ends_with(".zdr") {
            let o = Rsc::loose(&b)?;
            for g in o.shapes(false)? {
                let kinds: Vec<(usize, usize, u8)> = g.slots.iter().filter(|s| s.0 != 0 && s.0 != 33).map(|s| (s.0, s.2, s.3)).collect();
                let Some(enc) = o.enc(&g) else { continue };
                let mine = rows(&o, &g, &kinds).unwrap();
                let s0 = g.slots.iter().find(|s| s.0 == 0).unwrap().1 + g.data;
                let is = |i: usize| &o.p[s0 + 8 * i..s0 + 8 * i + 8];
                let mut found = vec![false; g.n];
                let mut exact = vec![false; g.n];
                let mut cand: Vec<(Vec<usize>, View)> = vec![];
                for (si, gs) in geos.iter().enumerate() {
                    for (gi, h) in gs.iter().enumerate() {
                        let ix = index.entry((si, gi, kinds.clone())).or_insert_with(|| {
                            let r = rows(&files[si].0, h, &kinds)?;
                            let mut m: HashMap<Vec<u8>, Vec<u32>> = HashMap::new();
                            for (i, k) in r.into_iter().enumerate() { m.entry(k).or_default().push(i as u32) }
                            Some(m)
                        });
                        let Some(ix) = ix else { continue };
                        let hit: Vec<(usize, &Vec<u32>)> = mine.iter().enumerate().filter_map(|(i, k)| ix.get(k).map(|v| (i, v))).collect();
                        if hit.is_empty() { continue }
                        for &(i, _) in &hit { found[i] = true }
                        if !places.contains_key(&(si, gi)) { places.insert((si, gi), files[si].0.places(h)?); }
                        let mut best: Option<(Vec<usize>, View)> = None;
                        let low: Vec<Step> = f.sq.iter().map(|q| Step::Low(q[0], q[1])).collect();
                        let mut ways: Vec<Vec<Step>> = vec![vec![]];
                        ways.extend(low.iter().map(|l| vec![l.clone()]));
                        for w in views.iter().filter(|w| w.src == si && w.geo == gi) {      // the finished models it may have come from
                            let mut a = w.steps.clone();
                            a.push(Step::Kept(w.enc));
                            if a.len() > 5 { continue }
                            let mut more = vec![a.clone(), [&a[..], &[Step::Single]].concat()];
                            if !a.iter().any(|s| matches!(s, Step::Low(..))) {
                                for (l, b) in low.iter().flat_map(|l| more.clone().into_iter().map(move |b| (l, b))).collect::<Vec<_>>() { more.push([&b[..], &[l.clone()]].concat()); more.push([&b[..], &[l.clone(), Step::Single]].concat()) }
                            }
                            for b in more { if !ways.contains(&b) { ways.push(b) } }
                        }
                        for steps in ways {
                            if best.as_ref().is_some_and(|b| b.0.len() == hit.len()) { break }
                            let v = View { src: si, geo: gi, add: f.src[si].add, steps, enc };
                            let e = view(&places[&(si, gi)], &v);
                            let ok: Vec<usize> = hit.iter().filter(|(i, c)| c.iter().any(|&c| &e[8 * c as usize..8 * c as usize + 8] == is(*i))).map(|x| x.0).collect();
                            if best.as_ref().map_or(!ok.is_empty(), |b| ok.len() > b.0.len()) { best = Some((ok, v)) }
                        }
                        cand.extend(best);
                    }
                }
                cand.sort_by_key(|c| std::cmp::Reverse(c.0.len()));
                for (ok, v) in cand {
                    if ok.iter().all(|&i| exact[i]) { continue }
                    for i in ok { exact[i] = true }
                    if !shapes.contains(&(v.src, v.geo)) { shapes.push((v.src, v.geo)) }
                    if !views.contains(&v) { views.push(v) }
                }
                if found.iter().zip(&exact).any(|x| *x.0 && !*x.1) || found.iter().all(|x| !x) {
                    let mut near: Vec<(Vec<usize>, View)> = vec![];
                    for (si, gs) in geos.iter().enumerate() {
                        for (gi, h) in gs.iter().enumerate() {
                            if !places.contains_key(&(si, gi)) { let Ok(p) = files[si].0.places(h) else { continue }; places.insert((si, gi), p); }
                            for steps in [vec![], vec![Step::Single]].into_iter().chain(f.sq.iter().map(|q| vec![Step::Low(q[0], q[1])])) {
                                let v = View { src: si, geo: gi, add: f.src[si].add, steps, enc };
                                let e: std::collections::HashSet<Vec<u8>> = view(&places[&(si, gi)], &v).chunks_exact(8).map(|c| c.to_vec()).collect();
                                let ok: Vec<usize> = (0..g.n).filter(|&i| !exact[i] && e.contains(is(i))).collect();
                                if ok.len() > 2 { near.push((ok, v)) }
                            }
                        }
                    }
                    near.sort_by_key(|c| std::cmp::Reverse(c.0.len()));
                    for (ok, v) in near {
                        if ok.iter().all(|&i| exact[i]) { continue }
                        for i in ok { exact[i] = true; found[i] = true }
                        if !shapes.contains(&(v.src, v.geo)) { shapes.push((v.src, v.geo)) }
                        if !views.contains(&v) { views.push(v) }
                    }
                }
                if std::env::var("SAY").is_ok() { let (f, e) = (found.iter().filter(|x| **x).count(), found.iter().zip(&exact).filter(|x| *x.0 && *x.1).count()); println!("  {file}: {} corners, {f} the game's, {e} exact; {:?}", g.n, views.last().map(|v| (v.src, v.geo, v.steps.len()))) }
                n.corners += g.n;
                n.found += found.iter().filter(|x| **x).count();
                n.exact += found.iter().zip(&exact).filter(|x| *x.0 && *x.1).count();
            }
        }
        all.extend(b);
    }
    drop(places);
    let d = dictionary(&files, &shapes, &views)?;
    ensure!(d.len() + all.len() < 1 << WINDOW, "{name}: {} MB, more than the window", (d.len() + all.len()) >> 20);
    let blob = pack(&all, &d, 19)?;
    ensure!(unpack(&blob, &d, all.len())? == all, "{name}: doesn't come out again");
    Ok((Family { name: name.into(), sources, shapes, views, outs, at: 0, len: blob.len() as u64 }, blob, n, all.len()))
}
fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().collect();
    ensure!(a.len() >= 5, "mkrecipe <game> <sources.json> <models> <out> [families]");
    let dir = std::path::PathBuf::from(&a[1]);
    let game = Game::open(&dir)?;
    let mut f: BTreeMap<String, Fam> = serde_json::from_slice(&std::fs::read(&a[2])?)?;
    if let Some(only) = a.get(5) { let o: Vec<&str> = only.split(',').collect(); f.retain(|k, _| o.contains(&k.as_str())) }
    let t = std::time::Instant::now();
    let pack_dir = std::path::PathBuf::from(&a[3]);
    let done: Vec<(Family, Vec<u8>, Count, usize)> = f.par_iter().map(|(k, v)| {
        let r = family(&game, k, v, &pack_dir).with_context(|| k.clone())?;
        if r.2.found != r.2.exact || a.len() > 5 { println!("{k}: {} files {:.1} MB -> {:.0} KB; corners {} , the game's {} , of them loose {}", r.0.outs.len(), r.3 as f64 / 1048576., r.1.len() as f64 / 1024., r.2.corners, r.2.found, r.2.found - r.2.exact) }
        Ok(r)
    }).collect::<Result<_>>()?;
    let (mut families, mut blobs, mut n, mut raw) = (vec![], vec![], Count::default(), 0);
    for (mut x, b, c, r) in done {
        x.at = blobs.len() as u64;
        blobs.extend(b);
        families.push(x);
        n = Count { corners: n.corners + c.corners, found: n.found + c.found, exact: n.exact + c.exact };
        raw += r;
    }
    let r = Recipe { version: env!("CARGO_PKG_VERSION").into(), game: "1.0.2.1".into(), game_stamp: stamp(&dir.join(EXE))?, families };
    let j = zstd::encode_all(&serde_json::to_vec(&r)?[..], 19)?;
    let mut o = MAGIC.to_vec();
    o.extend((j.len() as u64).to_le_bytes());
    o.extend(&j);
    o.extend(&blobs);
    std::fs::write(&a[4], &o)?;
    println!("{} files, {:.0} MB -> {:.1} MB ({:.1} MB of it the list); {} corners, {} the game's, {} of them loose; {:.0} s", r.families.iter().map(|x| x.outs.len()).sum::<usize>(), raw as f64 / 1048576., o.len() as f64 / 1048576., j.len() as f64 / 1048576., n.corners, n.found, n.found - n.exact, t.elapsed().as_secs_f32());
    Ok(())
}
