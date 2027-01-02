//! Which version is installed, whether GitHub has a newer one, and how this program replaces itself with it.
//! It asks GitHub's public list of releases and sends nothing about the player or the PC.
use crate::{install, port::Port};
use anyhow::{bail, ensure, Context, Result};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

pub const MINE: &str = env!("CARGO_PKG_VERSION");
const LATEST: &str = "https://api.github.com/repos/sKarreku/organ-donor/releases/latest";
const FILES: &str = "https://github.com/sKarreku/organ-donor/releases/download/";
const SETUP: &str = "OrganDonor-Setup.exe";
const OLD: &str = "OrganDonor-Setup.exe.old";
const MOST: u64 = 1 << 30;

#[derive(Clone, PartialEq, Debug)]
pub struct New { pub version: String, pub url: String, pub size: u64, pub sha: String, pub page: String }

fn parts(v: &str) -> Option<[u32; 3]> {
    let mut p = v.trim_start_matches('v').split('.').map(|x| x.parse().ok());
    let r = [p.next()??, p.next()??, p.next()??];
    p.next().is_none().then_some(r)
}
/// `a` is a later version than `b`.
pub fn newer(a: &str, b: &str) -> bool { matches!((parts(a), parts(b)), (Some(a), Some(b)) if a > b) }

/// The version of the mod in that mods folder: it stands in the plugin, as it writes it in its log.
pub fn installed(mods: &Path) -> Option<String> { version_in(&std::fs::read(mods.join("OrganDonor.asi")).ok()?) }
fn version_in(b: &[u8]) -> Option<String> {
    const SAYS: &[u8] = b"ORGAN DONOR ";
    b.windows(SAYS.len()).enumerate().filter(|(_, w)| *w == SAYS).find_map(|(i, _)| {
        let v: String = b[i + SAYS.len()..].iter().take(12).take_while(|c| c.is_ascii_digit() || **c == b'.').map(|c| *c as char).collect();
        parts(&v).map(|_| v)
    })
}

/// For our own tests: a server on this PC instead of GitHub. Nothing else is taken.
fn test() -> Option<String> { std::env::var("OD_TEST_RELEASES").ok().filter(|u| u.starts_with("http://127.0.0.1:")) }
/// The newest version on GitHub, if it's newer than this setup.
pub fn look() -> Result<Option<New>> {
    let b = get(test().as_deref().unwrap_or(LATEST), 4 << 20, &|_, _| {})?;
    Ok(read(&b, test().is_some())?.filter(|n| newer(&n.version, MINE)))
}
fn read(b: &[u8], test: bool) -> Result<Option<New>> {
    let j: serde_json::Value = serde_json::from_slice(b).context("GitHub's answer can't be read")?;
    let text = |v: &serde_json::Value, k: &str| v[k].as_str().unwrap_or_default().to_string();
    let version = text(&j, "tag_name").trim_start_matches('v').to_string();
    if parts(&version).is_none() || j["draft"] == true || j["prerelease"] == true { return Ok(None) }
    let name = format!("OrganDonor-{version}.zip");
    let Some(a) = j["assets"].as_array().and_then(|a| a.iter().find(|a| a["name"] == name.as_str())) else { return Ok(None) };
    let (url, sha) = (text(a, "browser_download_url"), text(a, "digest"));
    ensure!(test || url.starts_with(FILES), "the download isn't on the mod's own page");
    let sha = sha.strip_prefix("sha256:").filter(|s| s.len() == 64).context("GitHub gives no checksum for it")?.to_ascii_lowercase();
    let size = a["size"].as_u64().filter(|s| *s < MOST).context("GitHub gives no size for it")?;
    Ok(Some(New { page: format!("https://github.com/sKarreku/organ-donor/releases/tag/v{version}"), version, url, size, sha }))
}

/// Downloads it, checks it against GitHub's checksum, and puts it in this program's own folder. Comes back with the new setup, ready to start.
pub fn fetch(new: &New, port: Option<&Port>, tell: &dyn Fn(u64, u64)) -> Result<PathBuf> {
    let here = install::here();
    let b = get(&new.url, new.size, tell)?;
    ensure!(b.len() as u64 == new.size, "the download stopped early ({} of {} MB). Try again", b.len() >> 20, new.size >> 20);
    let sha: String = Sha256::digest(&b).iter().map(|x| format!("{x:02x}")).collect();
    ensure!(sha == new.sha, "the download is damaged (its checksum is wrong). Try again");
    put(&here, &unzip(&b)?, port.is_some_and(|p| p.mods == here.join("mods")))
}
/// The files in place of this program's. A running program can't be written over, but it can be renamed: it goes at the next start (`tidy`).
fn put(here: &Path, files: &[(String, Vec<u8>)], live: bool) -> Result<PathBuf> {
    for n in [SETUP, "organdonor.recipe", "mods/OrganDonor.asi"] { ensure!(files.iter().any(|f| f.0 == n), "{n} isn't in the download") }
    let fresh = here.join("update.part");
    let _ = std::fs::remove_dir_all(&fresh);
    let full = || format!("the new version couldn't be written to {}. Is the disk full?", here.display());
    let r = (|| -> Result<()> {
        // all of it on the disk first, then only renames
        for (n, b) in files {
            let t = fresh.join(n);
            std::fs::create_dir_all(t.parent().unwrap()).with_context(full)?;
            std::fs::write(&t, b).with_context(full)?;
        }
        let (setup, old) = (here.join(SETUP), here.join(OLD));
        let _ = std::fs::remove_file(&old);
        let mine = setup.is_file();
        if mine { std::fs::rename(&setup, &old).with_context(full)? }
        let r = (|| -> Result<()> {
            for (n, _) in files.iter().filter(|f| f.0 != SETUP).chain(files.iter().filter(|f| f.0 == SETUP)) {
                let t = here.join(n);
                if live && n.ends_with("/organdonor.txt") && t.exists() { continue }      // (extracted right into the port: that's the player's own)
                std::fs::create_dir_all(t.parent().unwrap())?;
                std::fs::rename(fresh.join(n), &t).with_context(|| format!("{} couldn't be replaced. Is the game still running? Close it and try again", t.display()))?;
            }
            Ok(())
        })();
        if r.is_err() && mine { let _ = std::fs::rename(&old, &setup); }
        r
    })();
    let _ = std::fs::remove_dir_all(&fresh);
    r.map(|_| here.join(SETUP))
}
/// The old program, once it has ended.
pub fn tidy() {
    let old = install::here().join(OLD);
    if old.exists() { std::thread::spawn(move || for _ in 0..40 { if std::fs::remove_file(&old).is_ok() { break } std::thread::sleep(std::time::Duration::from_millis(250)) }); }
}

/// The files of a zip. (Ours: plain or deflate, no zip64. The whole of it was checked before.)
fn unzip(b: &[u8]) -> Result<Vec<(String, Vec<u8>)>> {
    let bad = "the download can't be unpacked";
    let u16_ = |o: usize| b.get(o..o + 2).map(|x| u16::from_le_bytes(x.try_into().unwrap()) as usize).context(bad);
    let u32_ = |o: usize| b.get(o..o + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap()) as usize).context(bad);
    let end = (b.len().saturating_sub(66_000)..b.len().saturating_sub(21)).rev().find(|&o| b[o..].starts_with(b"PK\x05\x06")).context(bad)?;
    let (n, mut o) = (u16_(end + 10)?, u32_(end + 16)?);
    let mut out = vec![];
    for _ in 0..n {
        ensure!(b.get(o..o + 4) == Some(b"PK\x01\x02"), bad);
        let (how, packed, size, name, extra, note, at) = (u16_(o + 10)?, u32_(o + 20)?, u32_(o + 24)?, u16_(o + 28)?, u16_(o + 30)?, u16_(o + 32)?, u32_(o + 42)?);
        let n = std::str::from_utf8(b.get(o + 46..o + 46 + name).context(bad)?).context(bad)?.to_string();
        o += 46 + name + extra + note;
        if n.ends_with('/') { continue }
        ensure!(!n.contains(['\\', ':']) && n.split('/').all(|p| !p.is_empty() && p != "." && p != ".."), "a file name that isn't one: {n}");
        ensure!(size as u64 <= MOST, bad);
        let from = at + 30 + u16_(at + 26)? + u16_(at + 28)?;
        let d = b.get(from..from + packed).context(bad)?;
        let d = match how { 0 => d.to_vec(), 8 => miniz_oxide::inflate::decompress_to_vec_with_limit(d, size).map_err(|_| anyhow::anyhow!(bad))?, _ => bail!(bad) };
        ensure!(d.len() == size, bad);
        out.push((n, d));
    }
    Ok(out)
}

/// What is at that address (Windows' own HTTP, with its certificates and proxy). At most `most` bytes.
#[cfg(windows)]
fn get(url: &str, most: u64, tell: &dyn Fn(u64, u64)) -> Result<Vec<u8>> {
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};
    type H = *mut c_void;
    #[link(name = "winhttp")]
    extern "system" {
        fn WinHttpOpen(agent: *const u16, access: u32, proxy: *const u16, bypass: *const u16, flags: u32) -> H;
        fn WinHttpSetTimeouts(h: H, resolve: i32, connect: i32, send: i32, receive: i32) -> i32;
        fn WinHttpConnect(h: H, host: *const u16, port: u16, zero: u32) -> H;
        fn WinHttpOpenRequest(h: H, verb: *const u16, path: *const u16, version: *const u16, from: *const u16, accept: *const *const u16, flags: u32) -> H;
        fn WinHttpSendRequest(h: H, headers: *const u16, len: u32, body: *const c_void, body_len: u32, total: u32, context: usize) -> i32;
        fn WinHttpReceiveResponse(h: H, zero: *mut c_void) -> i32;
        fn WinHttpQueryHeaders(h: H, what: u32, name: *const u16, to: *mut c_void, len: *mut u32, index: *mut u32) -> i32;
        fn WinHttpReadData(h: H, to: *mut c_void, len: u32, read: *mut u32) -> i32;
        fn WinHttpCloseHandle(h: H) -> i32;
    }
    struct Open(H);
    impl Drop for Open { fn drop(&mut self) { unsafe { WinHttpCloseHandle(self.0); } } }
    let open = |h: H| -> Result<Open> { ensure!(!h.is_null(), "no connection ({})", std::io::Error::last_os_error()); Ok(Open(h)) };
    let yes = |r: i32| -> Result<()> { ensure!(r != 0, "no connection to GitHub ({})", std::io::Error::last_os_error().raw_os_error().unwrap_or(0)); Ok(()) };
    let w = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (secure, rest) = if let Some(r) = url.strip_prefix("https://") { (true, r) } else { (false, url.strip_prefix("http://").context("not an address")?) };
    let (host, path) = rest.split_at(rest.find('/').context("not an address")?);
    let (host, port) = match host.split_once(':') { Some((h, p)) => (h, p.parse()?), None => (host, if secure { 443 } else { 80 }) };
    unsafe {
        let s = open(WinHttpOpen(w("OrganDonor-Setup").as_ptr(), 4, null(), null(), 0))?;                 // the proxy Windows uses
        yes(WinHttpSetTimeouts(s.0, 8000, 8000, 15000, 30000))?;
        let c = open(WinHttpConnect(s.0, w(host).as_ptr(), port, 0))?;
        let r = open(WinHttpOpenRequest(c.0, w("GET").as_ptr(), w(path).as_ptr(), null(), null(), null(), if secure { 0x0080_0000 } else { 0 }))?;
        yes(WinHttpSendRequest(r.0, null(), 0, null(), 0, 0, 0))?;
        yes(WinHttpReceiveResponse(r.0, null_mut()))?;
        let (mut code, mut n) = (0u32, 4u32);
        yes(WinHttpQueryHeaders(r.0, 19 | 0x2000_0000, null(), &mut code as *mut u32 as _, &mut n, null_mut()))?;
        ensure!(code == 200, "GitHub answered {code}");
        let (mut out, mut b) = (vec![], vec![0u8; 1 << 18]);
        loop {
            let mut n = 0;
            yes(WinHttpReadData(r.0, b.as_mut_ptr() as _, b.len() as u32, &mut n))?;
            if n == 0 { return Ok(out) }
            out.extend_from_slice(&b[..n as usize]);
            ensure!(out.len() as u64 <= most, "the download is bigger than it should be");
            tell(out.len() as u64, most);
        }
    }
}
#[cfg(not(windows))]
fn get(_: &str, _: u64, _: &dyn Fn(u64, u64)) -> Result<Vec<u8>> { bail!("only on Windows") }

// ---- the folders of the last time, so nobody has to choose them again
fn kept() -> Option<PathBuf> { Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("OrganDonor").join("folders.txt")) }
pub fn keep(port: &Path, game: &Path) {
    let (Some(f), Some(p), Some(g)) = (kept(), port.to_str(), game.to_str()) else { return };
    let _ = std::fs::create_dir_all(f.parent().unwrap()).and_then(|_| std::fs::write(&f, format!("{p}\n{g}\n")));
}
/// The port's folder and the game's.
pub fn last() -> Option<(PathBuf, PathBuf)> {
    let t = std::fs::read_to_string(kept()?).ok()?;
    let mut l = t.lines().map(PathBuf::from);
    Some((l.next()?, l.next()?))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions() {
        assert!(newer("1.0.1", "1.0.0") && newer("v1.1.0", "1.0.9") && newer("1.0.10", "1.0.9") && newer("2.0.0", "1.9.9"));
        assert!(!newer("1.0.0", "1.0.0") && !newer("1.0.0", "1.0.1") && !newer("x", "1.0.0") && !newer("1.0", "0.9.0") && !newer("1.0.0.1", "0.9.0"));
        assert_eq!(version_in(b"..ORGAN DONOR: the game\0ORGAN DONOR 1.0.1 (build %d)\0").as_deref(), Some("1.0.1"));
        assert_eq!(version_in(b"ORGAN DONOR \0 nothing").as_deref(), None);
    }
    fn answer(tag: &str, url: &str, digest: &str) -> String { format!(r#"{{"tag_name":"{tag}","draft":false,"prerelease":false,"assets":[{{"name":"x.txt"}},{{"name":"OrganDonor-{}.zip","size":9,"digest":"{digest}","browser_download_url":"{url}"}}]}}"#, tag.trim_start_matches('v')) }
    #[test]
    fn answers() {
        let sha = format!("sha256:{}", "ab".repeat(32));
        let good = format!("{FILES}v1.2.3/OrganDonor-1.2.3.zip");
        let n = read(answer("v1.2.3", &good, &sha).as_bytes(), false).unwrap().unwrap();
        assert_eq!((n.version.as_str(), n.size, n.sha.len()), ("1.2.3", 9, 64));
        assert!(read(answer("v1.2.3", "https://elsewhere.example/OrganDonor-1.2.3.zip", &sha).as_bytes(), false).is_err());
        assert!(read(answer("v1.2.3", &good, "").as_bytes(), false).is_err());
        assert!(read(answer("nightly", &good, &sha).as_bytes(), false).unwrap().is_none());
        assert!(read(br#"{"tag_name":"v1.2.3","assets":[]}"#, false).unwrap().is_none() && read(b"<html>", false).is_err());
    }
    #[test]
    fn replaces() {
        let d = std::env::temp_dir().join(format!("od-update-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("mods/organdonor")).unwrap();
        for (n, t) in [(SETUP, "old"), ("organdonor.recipe", "old"), ("mods/organdonor/organdonor.txt", "mine"), ("mods/organdonor/garage_state.txt", "mine")] { std::fs::write(d.join(n), t).unwrap() }
        let f = |l: &[&str]| l.iter().map(|n| (n.to_string(), b"new".to_vec())).collect::<Vec<_>>();
        let all = f(&[SETUP, "organdonor.recipe", "mods/OrganDonor.asi", "mods/organdonor/organdonor.txt"]);
        let is = |n: &str| std::fs::read_to_string(d.join(n)).unwrap();
        assert!(put(&d, &all[1..], true).is_err() && is(SETUP) == "old");                       // not whole: nothing touched
        std::fs::create_dir_all(d.join("mods/OrganDonor.asi/x")).unwrap();                      // something in the way
        assert!(put(&d, &all, true).is_err() && is(SETUP) == "old" && !d.join("update.part").exists());
        std::fs::remove_dir_all(d.join("mods/OrganDonor.asi")).unwrap();
        assert_eq!(put(&d, &all, true).unwrap(), d.join(SETUP));
        assert!(is(SETUP) == "new" && is(OLD) == "old" && is("organdonor.recipe") == "new" && is("mods/organdonor/organdonor.txt") == "mine" && is("mods/organdonor/garage_state.txt") == "mine" && !d.join("update.part").exists());
        put(&d, &all, false).unwrap();
        assert_eq!(is("mods/organdonor/organdonor.txt"), "new");
        std::fs::remove_dir_all(&d).unwrap();
    }
    #[test]
    fn zips() {
        // one plain, one packed, made by hand as Python's zipfile writes them
        let mk = |names: &[(&str, &[u8], bool)]| {
            let (mut b, mut c) = (vec![], vec![]);
            for (n, d, pack) in names {
                let p = if *pack { miniz_oxide::deflate::compress_to_vec(d, 6) } else { d.to_vec() };
                let mut h = vec![20, 0, 0, 0, if *pack { 8 } else { 0 }, 0, 0, 0, 0, 0, 0, 0, 0, 0];
                h.extend((p.len() as u32).to_le_bytes()); h.extend((d.len() as u32).to_le_bytes()); h.extend((n.len() as u16).to_le_bytes()); h.extend([0, 0]);
                let at = b.len() as u32;
                b.extend(b"PK\x03\x04"); b.extend(&h); b.extend(n.as_bytes()); b.extend(&p);
                c.extend(b"PK\x01\x02\x14\0"); c.extend(&h); c.extend([0; 10]); c.extend(at.to_le_bytes()); c.extend(n.as_bytes());
            }
            let at = b.len() as u32;
            b.extend(&c); b.extend(b"PK\x05\x06\0\0\0\0"); b.extend([names.len() as u8, 0, names.len() as u8, 0]); b.extend((c.len() as u32).to_le_bytes()); b.extend(at.to_le_bytes()); b.extend([0, 0]);
            b
        };
        let big = vec![7u8; 100_000];
        let z = mk(&[("a.txt", b"hello", false), ("mods/b.bin", &big, true)]);
        assert_eq!(unzip(&z).unwrap(), vec![("a.txt".to_string(), b"hello".to_vec()), ("mods/b.bin".into(), big)]);
        for n in ["../x", "a/../../x", "/x", "C:/x", "a\\x"] { assert!(unzip(&mk(&[(n, b"x", false)])).is_err(), "{n}") }
        assert!(unzip(&z[..z.len() - 30]).is_err() && unzip(b"").is_err());
    }
}
