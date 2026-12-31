//! What the setup does, whoever shows it: finds the folders, copies the mod, builds the engine models and the makers' badges out of
//! the player's own game. The game's folder is only ever read. Run again, it repairs what is missing or damaged.
use crate::{badge, load, make, port::{self, Port}, sha, stamp, tex, Family, Game, Recipe, EXE};
use anyhow::{bail, ensure, Context, Result};
use rayon::prelude::*;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;

pub const VICEHOOK: &str = "https://github.com/0x000NULL/vicehook/releases";
pub const HOST: &str = "LARP_PLUGIN_HOST = \"ViceHook.dll\"";
const ROOM: u64 = 1700 << 20;

/// What it's doing, for the window.
pub enum Event { Copied(usize), Looking, Models(usize, usize), Badges(usize, usize), Note(String) }
/// What is left for the player.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Left { ViceHook, Host }

pub fn is_game(p: &Path) -> bool { p.join(EXE).is_file() }
pub fn here() -> PathBuf { std::env::current_exe().ok().and_then(|p| p.parent().map(Into::into)).unwrap_or_default() }
/// The port this program lies in, if it was extracted into one.
pub fn around() -> Option<Port> { here().ancestors().skip(1).filter_map(|p| port::find(p).ok()).find(|p| p.tested || p.settings().is_some()) }
#[cfg(windows)]
fn free(p: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    extern "system" { fn GetDiskFreeSpaceExW(dir: *const u16, mine: *mut u64, all: *mut u64, free: *mut u64) -> i32; }
    let w: Vec<u16> = p.as_os_str().encode_wide().chain([0]).collect();
    let (mut a, mut b, mut c) = (0, 0, 0);
    (unsafe { GetDiskFreeSpaceExW(w.as_ptr(), &mut a, &mut b, &mut c) } != 0).then_some(a)
}
#[cfg(not(windows))]
fn free(_: &Path) -> Option<u64> { None }
fn threads(most: usize) -> usize { std::thread::available_parallelism().map_or(2, |x| x.get()).clamp(1, most) }

/// The mod's own files. Settings that are there already stay as they are.
fn copy(from: &Path, to: &Path) -> Result<usize> {
    let mut n = 0;
    std::fs::create_dir_all(to).with_context(|| format!("{} couldn't be made", to.display()))?;
    for e in std::fs::read_dir(from)? {
        let e = e?;
        let t = to.join(e.file_name());
        if e.file_type()?.is_dir() { n += copy(&e.path(), &t)?; continue }
        if e.file_name() == "organdonor.txt" && t.exists() { continue }
        let b = std::fs::read(e.path())?;
        if std::fs::read(&t).is_ok_and(|x| x == b) { continue }
        std::fs::write(&t, b).with_context(|| format!("{} couldn't be written. Is the game still running? Close it and try again", t.display()))?;
        n += 1;
    }
    Ok(n)
}
fn put(dir: &Path, name: &str, b: &[u8]) -> Result<()> {
    ensure!(!name.contains(['/', '\\', ':']) && name != "..", "a file name that isn't one: {name}");
    let t = dir.join(format!("{name}.part"));
    std::fs::write(&t, b).and_then(|_| std::fs::rename(&t, dir.join(name))).with_context(|| format!("{name} couldn't be written. Is the game still running, or the disk full?"))
}
/// What an earlier run left half written.
fn sweep(dir: &Path) { if let Ok(d) = std::fs::read_dir(dir) { for e in d.flatten() { if e.path().extension().is_some_and(|x| x == "part") { let _ = std::fs::remove_file(e.path()); } } } }

fn models(game: &Path, dir: &Path, recipe: &Recipe, raw: &[u8], blobs: usize, tell: &(dyn Fn(Event) + Sync)) -> Result<()> {
    std::fs::create_dir_all(dir).with_context(|| format!("{} couldn't be made", dir.display()))?;
    sweep(dir);
    tell(Event::Looking);
    let of: usize = recipe.families.iter().map(|f| f.outs.len()).sum();
    let todo: Vec<&Family> = recipe.families.par_iter().filter(|f| !f.outs.iter().all(|o| {
        let p = dir.join(&o.name);
        std::fs::metadata(&p).is_ok_and(|m| m.len() == o.len as u64) && std::fs::read(&p).is_ok_and(|b| sha(&b) == o.sha)
    })).collect();
    let files: usize = todo.iter().map(|f| f.outs.len()).sum();
    let n = AtomicUsize::new(of - files);
    tell(Event::Models(of - files, of));
    if files == 0 { return Ok(()) }
    if let Some(f) = free(dir) { ensure!(f >= ROOM || files < 1000, "there isn't enough room: the models need 1.6 GB, {:.1} GB are free on that disk", f as f64 / (1u64 << 30) as f64) }
    let g = Game::open(game)?;
    let wrong = Mutex::new(vec![]);
    rayon::ThreadPoolBuilder::new().num_threads(threads(8)).build()?.install(|| todo.par_iter().for_each(|f| {
        let r = (|| -> Result<()> {
            let b = raw.get(blobs + f.at as usize..blobs + (f.at + f.len) as usize).context("organdonor.recipe is cut off: download it again")?;
            for (name, b) in make(&g, f, b)? { put(dir, &name, &b)? }
            Ok(())
        })();
        match r {
            Ok(()) => tell(Event::Models(n.fetch_add(f.outs.len(), Relaxed) + f.outs.len(), of)),
            Err(e) => wrong.lock().unwrap().push(format!("{}: {e:#}", f.name.trim_start_matches('+'))),
        }
    }));
    let mut wrong = wrong.into_inner().unwrap();
    wrong.sort();
    if wrong.is_empty() { return Ok(()) }
    for w in &wrong { tell(Event::Note(format!("NOT made: {w}"))) }
    bail!("{} of {} engines couldn't be made ({}). Check your game's files, then try again: it only makes what is missing", wrong.len(), recipe.families.len(), wrong[0])
}
fn badges(game: &Path, dir: &Path, tell: &(dyn Fn(Event) + Sync)) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    sweep(dir);
    let l = badge::list();
    let of = l.cars.len() + l.makers.len();
    let there = |n: &str| std::fs::metadata(dir.join(format!("{n}.png"))).is_ok_and(|m| m.len() > 5000);
    let (cars, makers): (Vec<_>, Vec<_>) = (l.cars.iter().filter(|c| !there(&c.name)).collect(), l.makers.iter().filter(|c| !there(&c.name)).collect());
    let todo = cars.len() + makers.len();
    let (n, wrong) = (AtomicUsize::new(of - todo), AtomicUsize::new(0));
    tell(Event::Badges(of - todo, of));
    if todo == 0 { return Ok(()) }
    let (v, u) = badge::stores(game);
    let (v, u) = (tex::Store::open(&v)?, tex::Store::open(&u)?);
    let one = |name: &str, b: Result<Vec<u8>>| match b.and_then(|b| put(dir, &format!("{name}.png"), &b)) {
        Ok(()) => tell(Event::Badges(n.fetch_add(1, Relaxed) + 1, of)),
        Err(e) => { wrong.fetch_add(1, Relaxed); tell(Event::Note(format!("badge {name}: {e:#}"))) }
    };
    // (a logo needs 400 MB for a moment: not more than six at once)
    rayon::ThreadPoolBuilder::new().num_threads(threads(6)).build()?.install(|| {
        makers.par_iter().for_each(|m| one(&m.name, badge::maker(&u, m)));
        cars.par_iter().for_each(|c| one(&c.name, badge::car(&v, c)));
    });
    let w = wrong.into_inner();
    ensure!(w == 0, "{w} of {of} couldn't be made");
    Ok(())
}
/// Everything. What is left to do for the player comes back.
pub fn run(port: &Port, game: &Path, tell: &(dyn Fn(Event) + Sync)) -> Result<Vec<Left>> {
    let here = here();
    let raw = std::fs::read(here.join("organdonor.recipe")).map_err(|_| anyhow::anyhow!("organdonor.recipe isn't beside this program. Extract the whole zip first, then start it from there"))?;
    let (recipe, blobs) = load(&raw)?;
    ensure!(is_game(game), "the game isn't in {}", game.display());
    let s = stamp(&game.join(EXE))?;
    ensure!(s == recipe.game_stamp, "this is another version of the game (its program is number {s}). ORGAN DONOR {} is made for {} only", recipe.version, recipe.game);
    let mods = &port.mods;
    let ours = here.join("mods");
    if ours.join("OrganDonor.asi").is_file() && ours != *mods { tell(Event::Copied(copy(&ours, mods)?)) }
    models(game, &mods.join("loose").join("dl-engines").join("stream"), &recipe, &raw, blobs, tell)?;
    // (without the badges the menu only skips the badge as you drive in, so nothing here stops the setup)
    if let Err(e) = badges(game, &mods.join("organdonor").join("badges"), tell) { tell(Event::Note(format!("The makers' badges: {e:#}. The mod works without them, you just won't see the badge as you enter the garage."))) }
    Ok(left(port))
}
pub fn left(port: &Port) -> Vec<Left> {
    let mut l = vec![];
    if !port.mods.join("ViceHook.dll").is_file() { l.push(Left::ViceHook) }
    if port.settings().is_some_and(|p| !std::fs::read_to_string(p).is_ok_and(|t| hosted(&t))) { l.push(Left::Host) }
    l
}
fn hosted(t: &str) -> bool { t.lines().any(|l| { let l = l.trim(); l.starts_with("LARP_PLUGIN_HOST") && l.contains("ViceHook.dll") }) }
/// lmb.toml with the line that has larp-more-better load ViceHook's plugins; everything else in it stays as it is.
pub fn with_host(t: &str) -> String {
    if hosted(t) { return t.into() }
    let nl = if t.contains("\r\n") { "\r\n" } else { "\n" };
    let mut l: Vec<String> = t.lines().map(Into::into).collect();
    if let Some(x) = l.iter_mut().find(|l| l.trim_start().starts_with("LARP_PLUGIN_HOST")) { *x = HOST.into() }
    else if let Some(i) = l.iter().position(|l| l.trim() == "[overrides]") { l.insert(i + 1, HOST.into()) }
    else { if l.last().is_some_and(|x| !x.trim().is_empty()) { l.push(String::new()) } l.push("[overrides]".into()); l.push(HOST.into()) }
    l.join(nl) + nl
}
/// Puts that line in; the file as it was stays beside it (lmb.toml.before-organ-donor).
pub fn set_host(port: &Port) -> Result<()> {
    let p = port.root.join("lmb.toml");
    let t = std::fs::read_to_string(&p).context("lmb.toml couldn't be read. Start larp-more-better once, it makes that file")?;
    let was = port.root.join("lmb.toml.before-organ-donor");
    if !was.exists() { std::fs::copy(&p, &was)?; }
    std::fs::write(&p, with_host(&t)).context("lmb.toml couldn't be written. Close larp-more-better and try again")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn host() {
        let full = "a = 1\r\n[overrides]\r\nLARP_GAMEBAR = \"0\"\r\n[mods]\r\nx = 2\r\n";
        assert_eq!(with_host(full), "a = 1\r\n[overrides]\r\nLARP_PLUGIN_HOST = \"ViceHook.dll\"\r\nLARP_GAMEBAR = \"0\"\r\n[mods]\r\nx = 2\r\n");
        assert_eq!(with_host("a = 1"), format!("a = 1\n\n[overrides]\n{HOST}\n"));
        assert_eq!(with_host("[overrides]\nLARP_PLUGIN_HOST = \"other.dll\"\nb = 1\n"), format!("[overrides]\n{HOST}\nb = 1\n"));
        let done = with_host(full);
        assert_eq!(with_host(&done), done);
        assert_eq!(with_host(""), format!("[overrides]\n{HOST}\n"));
    }
}
