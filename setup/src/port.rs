//! What people play the game with: which port a folder is, where it loads mods from, and whether ORGAN DONOR was tried with it.
//! Any folder with a program in it will do, also of a port nobody has heard of; what wasn't tried is said to be so.
//! (Where the ports keep their mods: from the installer of Kerosene, MIT, and Tequila's docs/mods.md.)
use std::path::{Path, PathBuf};

/// The one version it was played with.
pub const TESTED: &str = "larp-more-better 0.8.1";

#[derive(Clone, Debug, PartialEq)]
pub struct Port {
    /// As people know it; with its version where it says one.
    pub name: String,
    /// The folder it's in.
    pub root: PathBuf,
    /// Where it loads mods from.
    pub mods: PathBuf,
    pub tested: bool,
}
impl Port {
    /// larp-more-better's settings: they say which plugin host it starts.
    pub fn settings(&self) -> Option<PathBuf> { let p = self.root.join("lmb.toml"); p.is_file().then_some(p) }
}
fn local() -> PathBuf { std::env::var_os("LOCALAPPDATA").map(Into::into).unwrap_or_default() }
fn port(name: &str, root: &Path, mods: PathBuf) -> Option<Port> { Some(Port { name: name.into(), root: root.into(), mods, tested: false }) }

/// A port we know by its files.
fn known(f: &Path) -> Option<Port> {
    let has = |p: &str| f.join(p).is_file();
    if has("lmb.toml") || (has("larp-launcher.exe") && has("bin/BUILD.txt")) {
        let v = std::fs::read_to_string(f.join("bin").join("BUILD.txt")).ok().and_then(|t| t.lines().find_map(|l| l.trim().strip_prefix("version=").map(|v| v.trim().to_string())));
        let name = format!("larp-more-better{}", v.map(|v| format!(" {v}")).unwrap_or_default());
        return Some(Port { tested: name == TESTED, name, root: f.into(), mods: f.join("mods") });
    }
    if has("tequila.exe") { return port("Tequila", f, f.join("mods")) }
    if has("vodka.exe") { return port("Vodka", f, f.join("mods")) }
    if has("Shadder.exe") { return port("SHADDER", f, f.join("engine").join("mods")) }
    if has("runtime/bin/larp.exe") { return port("Nerr", f, f.join("runtime").join("mods")) }
    for (exe, name) in [("victory.exe", "VIctory"), ("foxhound.exe", "foxhound"), ("OceanDrive.exe", "Ocean Drive")] { if has(exe) { return port(name, f, local().join("victory").join("mods")) } }
    if has("darner.exe") { return port("darner", f, darner().join("mods")) }
    if has("MiniXS.exe") { return port("MiniXS", f, local().join("larp").join("mods")) }
    if has("Coroq.exe") { return port("Coroq", f, local().join("Coroq").join("mods")) }
    if has("target/release/bandaid.exe") { return port("bandaid", f, f.join("target").join("release").join("mods")) }
    if has("bandaid.exe") { return port("bandaid", f, f.join("mods")) }
    if has("bin/larp.exe") { return port("larp", f, f.join("mods")) }
    if has("larp.exe") {      // (its bin folder: whose, says the one round it)
        let up = f.file_name().is_some_and(|n| n.eq_ignore_ascii_case("bin")).then(|| f.parent()).flatten();
        return up.and_then(known).or_else(|| port("larp", f, f.join("mods")));
    }
    None
}
/// darner's own folder: where it was told to be, else beside the other programs' data.
fn darner() -> PathBuf {
    let own = local().join("darner");
    let told = std::env::var_os("DARNER_HOME").map(PathBuf::from).or_else(|| std::fs::read_to_string(own.join("folders.txt")).ok()?.lines().find_map(|l| l.trim().strip_prefix("DARNER_HOME=").map(|v| PathBuf::from(v.trim().trim_matches('"')))));
    told.filter(|p| p.is_dir()).unwrap_or(own)
}
/// The port in a folder people chose (or in the one round it: a click too deep), or why it can't be one.
pub fn find(f: &Path) -> Result<Port, String> {
    if !f.is_dir() { return Err("That folder isn't there".into()) }
    if let Some(p) = known(f) { return Ok(p) }
    if let Some(p) = f.parent().and_then(known) { return Ok(p) }
    let own = f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let is_mods = own.eq_ignore_ascii_case("mods");
    if own.is_empty() || std::env::var_os("WINDIR").is_some_and(|w| f.starts_with(w)) { return Err("Choose the folder of the port itself".into()) }
    if is_mods { let root = f.parent().unwrap_or(f); return port(&name_of(root), root, f.into()).ok_or_else(String::new) }
    let programs: Vec<String> = std::fs::read_dir(f).map(|d| d.flatten().filter_map(|e| { let n = e.file_name().to_string_lossy().into_owned(); n.to_ascii_lowercase().ends_with(".exe").then_some(n) }).collect()).unwrap_or_default();
    if f.join("mods").is_dir() || programs.iter().any(|p| !p.eq_ignore_ascii_case(crate::EXE)) { return port(&own, f, f.join("mods")).ok_or_else(String::new) }
    if !programs.is_empty() { return Err("That's the game itself. Choose the port you play it with".into()) }
    Err("There's no program in that folder. Choose the one you start the port from".into())
}
fn name_of(f: &Path) -> String { f.file_name().map_or_else(|| "this port".into(), |n| n.to_string_lossy().into_owned()) }

/// The game's folder, out of the port's own settings: whatever file they're in, a path in it that leads to the game.
pub fn game(p: &Port) -> Option<PathBuf> {
    let mut dirs = vec![p.root.clone()];
    if let Some(d) = p.mods.parent() { if d != p.root { dirs.push(d.into()) } }
    for d in dirs.clone() { for s in ["config", "settings", "data"] { dirs.push(d.join(s)) } }
    let is = |p: &Path| p.join(crate::EXE).is_file();
    for d in dirs {
        if is(&d) { return Some(d) }
        let Ok(l) = std::fs::read_dir(&d) else { continue };
        for e in l.flatten().take(400) {
            let f = e.path();
            let kind = f.extension().map(|x| x.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
            if !["toml", "json", "ini", "cfg", "txt", "conf"].contains(&kind.as_str()) || e.metadata().is_ok_and(|m| m.len() > 300_000) { continue }
            let Ok(t) = std::fs::read_to_string(&f) else { continue };
            for line in t.lines() {
                for w in line.split(['"', '\'']).chain(line.split_once('=').map(|x| x.1)) {
                    let w = w.trim().replace("\\\\", "\\");
                    if w.len() < 4 || w.len() > 400 || !w.contains([':', '\\', '/']) { continue }
                    let q = PathBuf::from(&w);
                    if !q.is_absolute() { continue }
                    if is(&q) { return Some(q) }
                    if w.to_ascii_lowercase().ends_with(crate::EXE) && q.is_file() { return q.parent().map(Into::into) }
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    fn make(name: &str, files: &[(&str, &str)]) -> PathBuf {
        let d = std::env::temp_dir().join(format!("odport-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        for (f, t) in files { let p = d.join(f); std::fs::create_dir_all(p.parent().unwrap()).unwrap(); std::fs::write(p, t).unwrap(); }
        d
    }
    #[test]
    fn ports() {
        let lmb = make("lmb", &[("lmb.toml", ""), ("bin/BUILD.txt", "LarpMoreBetter\r\nversion=0.8.1\r\n"), ("bin/larp.exe", "")]);
        let p = find(&lmb).unwrap();
        assert!(p.tested && p.name == TESTED && p.mods == lmb.join("mods") && p.settings().is_some());
        assert_eq!(find(&lmb.join("bin")).unwrap(), p);      // a click too deep
        std::fs::write(lmb.join("bin/BUILD.txt"), "version=0.9.1").unwrap();
        let p = find(&lmb).unwrap();
        assert!(!p.tested && p.name == "larp-more-better 0.9.1");
        for (exe, name, mods) in [("tequila.exe", "Tequila", "mods"), ("vodka.exe", "Vodka", "mods"), ("Shadder.exe", "SHADDER", "engine/mods"), ("runtime/bin/larp.exe", "Nerr", "runtime/mods"), ("bin/larp.exe", "larp", "mods")] {
            let d = make(name, &[(exe, "")]);
            let p = find(&d).unwrap();
            assert!(!p.tested && p.name == name && p.mods == d.join(mods) && p.settings().is_none(), "{p:?}");
            std::fs::remove_dir_all(d).unwrap();
        }
        let v = make("vic", &[("victory.exe", ""), (crate::EXE, "")]);      // (some keep it in the game's folder)
        assert!(find(&v).unwrap().mods.ends_with("victory/mods") || find(&v).unwrap().mods.ends_with("victory\\mods"));
        let u = make("My own port", &[("play.exe", "")]);
        let p = find(&u).unwrap();
        assert!(!p.tested && p.name.ends_with("My own port") && p.mods == u.join("mods"));
        std::fs::create_dir(u.join("mods")).unwrap();
        assert_eq!(find(&u.join("mods")).unwrap().mods, u.join("mods"));
        let g = make("game", &[(crate::EXE, "")]);
        assert!(find(&g).unwrap_err().contains("the game itself"));
        let e = make("empty", &[("readme.txt", "")]);
        assert!(find(&e).unwrap_err().contains("no program"));
        assert!(find(&e.join("nothing")).is_err());
        // the game's folder in whatever settings the port has
        std::fs::write(u.join("options.json"), format!("{{\"a\": 1, \"gamePath\": \"{}\"}}", g.display().to_string().replace('\\', "\\\\"))).unwrap();
        assert_eq!(game(&find(&u).unwrap()).unwrap(), g);
        std::fs::write(u.join("options.json"), "").unwrap();
        std::fs::write(u.join("port.ini"), format!("exe={}\r\n", g.join(crate::EXE).display())).unwrap();
        assert_eq!(game(&find(&u).unwrap()).unwrap(), g);
        assert_eq!(game(&find(&v).unwrap()).unwrap(), v);
        for d in [lmb, v, u, g, e] { std::fs::remove_dir_all(d).unwrap() }
    }
}
