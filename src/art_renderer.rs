//! Bounded static texture cache; animated accents never regenerate static artwork.
use macroquad::prelude::*;
use resinal::{
    art::{self, Density},
    environment::{Environment, Layer},
    world::World,
};
use std::collections::HashMap;
const CHUNK: i32 = 8;
// Four 192×320 RGBA textures per full-density chunk; bounded GPU payload ~30 MiB.
const LIMIT: usize = 32;
const GW: u32 = 3;
const GH: u32 = 5;
#[derive(Clone, Copy, Debug)]
pub enum RenderLayer {
    Ground = 0,
    Body = 1,
    Canopy = 2,
    Roof = 3,
}
struct Chunk {
    textures: [Texture2D; 4],
    used: u64,
}
pub struct ArtRenderer {
    chunks: HashMap<(i32, i32), Chunk>,
    pub density: Density,
    tick: u64,
    pub environment: Environment,
    pub misses: u64,
}
fn bitmap(ch: u8) -> [u8; 5] {
    match ch {
        b'.' => [0, 0, 0, 0, 2],
        b',' => [0, 0, 0, 2, 4],
        b'\'' => [2, 2, 0, 0, 0],
        b'`' => [4, 2, 0, 0, 0],
        b':' => [0, 2, 0, 2, 0],
        b';' => [0, 2, 0, 2, 4],
        b'|' => [2, 2, 2, 2, 2],
        b'/' => [1, 1, 2, 4, 4],
        b'\\' => [4, 4, 2, 1, 1],
        b'-' => [0, 0, 7, 0, 0],
        b'_' => [0, 0, 0, 0, 7],
        b'~' => [0, 0, 3, 6, 0],
        b'+' => [0, 2, 7, 2, 0],
        b'*' => [0, 5, 2, 5, 0],
        b'%' => [5, 1, 2, 4, 5],
        b'&' => [2, 5, 2, 5, 3],
        b'#' => [5, 7, 5, 7, 5],
        b'=' => [0, 7, 0, 7, 0],
        b'[' => [6, 4, 4, 4, 6],
        b']' => [3, 1, 1, 1, 3],
        b'(' => [1, 2, 2, 2, 1],
        b')' => [4, 2, 2, 2, 4],
        b'o' => [0, 2, 5, 2, 0],
        b'>' => [4, 2, 1, 2, 4],
        _ => [0, 0, 0, 0, 0],
    }
}

impl ArtRenderer {
    pub fn new(world: &World, density: Density) -> Self {
        Self {
            chunks: HashMap::with_capacity(LIMIT),
            density,
            tick: 0,
            environment: Environment::new(world),
            misses: 0,
        }
    }
    pub fn set_density(&mut self, density: Density) {
        if self.density != density {
            self.density = density;
            self.chunks.clear();
        }
    }
    pub fn cached_chunks(&self) -> usize {
        self.chunks.len()
    }
    pub fn prepare(&mut self, world: &World, bounds: [i32; 4]) {
        self.tick += 1;
        let [minx, miny, maxx, maxy] = bounds;
        if minx >= maxx || miny >= maxy {
            return;
        }
        for cy in miny.div_euclid(CHUNK)..=(maxy - 1).div_euclid(CHUNK) {
            for cx in minx.div_euclid(CHUNK)..=(maxx - 1).div_euclid(CHUNK) {
                let key = (cx, cy);
                if !self.chunks.contains_key(&key) {
                    if self.chunks.len() >= LIMIT {
                        if let Some(old) = self
                            .chunks
                            .iter()
                            .min_by_key(|(k, c)| (c.used, **k))
                            .map(|(k, _)| *k)
                        {
                            self.chunks.remove(&old);
                        }
                    }
                    let textures = make_chunk(world, &self.environment, key, self.density);
                    self.chunks.insert(
                        key,
                        Chunk {
                            textures,
                            used: self.tick,
                        },
                    );
                    self.misses += 1;
                }
                if let Some(chunk) = self.chunks.get_mut(&key) {
                    chunk.used = self.tick;
                }
            }
        }
    }
    pub fn draw(
        &self,
        tile: [i32; 2],
        position: [f32; 2],
        size: [f32; 2],
        tint: Color,
        layer: RenderLayer,
        offset: f32,
    ) {
        let (key, source) = tile_source(tile, self.density);
        if let Some(chunk) = self.chunks.get(&key) {
            draw_texture_ex(
                &chunk.textures[layer as usize],
                position[0] + offset,
                position[1],
                tint,
                DrawTextureParams {
                    dest_size: Some(vec2(size[0], size[1])),
                    source: Some(source),
                    ..Default::default()
                },
            );
        }
    }
}
fn tile_source(tile: [i32; 2], density: Density) -> ((i32, i32), Rect) {
    let n = density.cells() as f32;
    (
        (tile[0].div_euclid(CHUNK), tile[1].div_euclid(CHUNK)),
        Rect::new(
            tile[0].rem_euclid(CHUNK) as f32 * n * GW as f32,
            tile[1].rem_euclid(CHUNK) as f32 * n * GH as f32,
            n * GW as f32,
            n * GH as f32,
        ),
    )
}
fn make_chunk(
    world: &World,
    environment: &Environment,
    key: (i32, i32),
    density: Density,
) -> [Texture2D; 4] {
    let n = density.cells();
    let width = CHUNK as u32 * n as u32 * GW;
    let height = CHUNK as u32 * n as u32 * GH;
    let mut images: [Image; 4] = std::array::from_fn(|_| {
        Image::gen_image_color(width as u16, height as u16, Color::new(0.0, 0.0, 0.0, 0.0))
    });
    for y in 0..CHUNK * n {
        for x in 0..CHUNK * n {
            let p = [key.0 * CHUNK * n + x, key.1 * CHUNK * n + y];
            let sample = art::sample(world, p, density);
            let detail = environment
                .sample(p, density, Layer::Detail)
                .or(sample.object);
            let shadow = environment.sample(p, density, Layer::Shadow);
            let roof = environment.cabins.iter().find_map(|c| c.roof(p, density));
            let glyphs = [
                detail.or(Some(sample.ground)),
                environment.sample(p, density, Layer::Body),
                environment.sample(p, density, Layer::Canopy),
                roof,
            ];
            for (layer, glyph) in glyphs.into_iter().enumerate() {
                let Some(glyph) = glyph else {
                    continue;
                };
                let rows = bitmap(glyph.symbol);
                for py in 0..GH {
                    for px in 0..GW {
                        let ink = rows[py as usize] & (1 << (2 - px)) != 0;

                        let mut rgb = if ink {
                            glyph.color
                        } else if layer == 0 {
                            sample.background
                        } else {
                            glyph
                                .color
                                .map(|v| (v as f32 * if layer == 3 { 0.72 } else { 0.40 }) as u8)
                        };
                        if layer == 0 && shadow.is_some() {
                            for v in &mut rgb {
                                *v = (*v as f32 * 0.55) as u8;
                            }
                        }
                        let i = (((y as u32 * GH + py) * width + x as u32 * GW + px) * 4) as usize;
                        images[layer].bytes[i..i + 4]
                            .copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
                    }
                }
            }
        }
    }
    images.map(|image| {
        let texture = Texture2D::from_image(&image);
        texture.set_filter(FilterMode::Nearest);
        texture
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chunk_sources_align_across_boundaries_and_densities() {
        for density in [Density::Four, Density::Eight] {
            let n = density.cells() as f32;
            for tile in [[-1, -1], [0, 0], [7, 7], [8, 8], [65, 38]] {
                let (key, r) = tile_source(tile, density);
                assert_eq!(key.0 * CHUNK + (r.x / (n * GW as f32)) as i32, tile[0]);
                assert_eq!(key.1 * CHUNK + (r.y / (n * GH as f32)) as i32, tile[1]);
                assert!(r.x + r.w <= CHUNK as f32 * n * GW as f32);
            }
        }
    }
}
