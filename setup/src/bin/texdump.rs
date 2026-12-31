//! texdump <store.ttpf> <out folder> <key, or the start of one>...: pictures of the game as PNG (for us, to compare)
use anyhow::Result;
fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let s = odsetup::tex::Store::open(a[1].as_ref())?;
    for k in &a[3..] {
        for (h, w, y, f) in s.keys().filter(|x| format!("{:016x}", x.0).starts_with(k.as_str())).collect::<Vec<_>>() {
            let r = s.read(h);
            println!("{h:016x} {w}x{y} format {f}: {}", r.as_ref().map_or_else(|e| format!("{e:#}"), |p| format!("read, {} dots", p.px.len())));
            if let Ok(p) = r { let mut e = png::Encoder::new(std::fs::File::create(format!("{}/{h:016x}.png", a[2]))?, p.w as u32, p.h as u32); e.set_color(png::ColorType::Rgba); e.write_header()?.write_image_data(p.px.as_flattened())?; }
        }
    }
    Ok(())
}
