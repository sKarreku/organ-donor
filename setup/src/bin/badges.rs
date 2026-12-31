//! badges <game folder> <out folder> [name...]: the badge pictures alone (for us, to look at and compare)
use anyhow::Result;
use rayon::prelude::*;
fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let (l, (v, u), t) = (odsetup::badge::list(), odsetup::badge::stores(a[1].as_ref()), std::time::Instant::now());
    let (v, u) = (odsetup::tex::Store::open(&v)?, odsetup::tex::Store::open(&u)?);
    let is = |n: &str| a.len() < 4 || a[3..].iter().any(|x| x == n);
    l.cars.par_iter().filter(|c| is(&c.name)).try_for_each(|c| -> Result<()> { std::fs::write(format!("{}/{}.png", a[2], c.name), odsetup::badge::car(&v, c)?)?; Ok(()) })?;
    l.makers.par_iter().filter(|c| is(&c.name)).try_for_each(|c| -> Result<()> { std::fs::write(format!("{}/{}.png", a[2], c.name), odsetup::badge::maker(&u, c)?)?; Ok(()) })?;
    println!("{:.1} s", t.elapsed().as_secs_f32());
    Ok(())
}
