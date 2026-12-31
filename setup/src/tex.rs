//! The game's pictures (loose .ttpf stores), decoded; only read.
use anyhow::{ensure, Context, Result};
use std::path::Path;

/// A picture: 8 bits each of red, green, blue, alpha.
#[derive(Clone)]
pub struct Pic { pub w: usize, pub h: usize, pub px: Vec<[u8; 4]> }
pub struct Store { store: bcpack::ttpf::Store, list: Vec<bcpack::ttpf::Texture> }
impl Store {
    pub fn open(p: &Path) -> Result<Store> {
        let store = bcpack::ttpf::Store::open(p).with_context(|| format!("{} couldn't be opened", p.display()))?;
        let list = store.textures()?;
        Ok(Store { store, list })
    }
    pub fn keys(&self) -> impl Iterator<Item = (u64, u32, u32, u32)> + '_ { self.list.iter().map(|t| (t.hash, t.width, t.height, t.dxgi)) }
    pub fn read(&self, key: u64) -> Result<Pic> {
        let t = self.list.iter().find(|t| t.hash == key).with_context(|| format!("the game has no picture {key:016x}"))?;
        let (window, quads) = (bcpack::bc1::Window::default_table(), bcpack::bc1::QuadTable::default_table());
        let m = bcpack::TextureDecoder::new(&self.store, &window, &quads).mip(t, 0)?;
        let (w, h) = (t.width as usize, t.height as usize);
        let (mode, signed) = bcpack::pixels::mode_from_dxgi(t.dxgi).context("a kind of picture this program doesn't know")?;
        let b = bcpack::pixels::blocks_to_rgba(mode, signed, &m.blocks, w.div_ceil(4), h.div_ceil(4), w, h)?;
        ensure!(b.len() == 4 * w * h, "the picture {key:016x} has another size than it says");
        Ok(Pic { w, h, px: b.chunks_exact(4).map(|c| c.try_into().unwrap()).collect() })
    }
}
