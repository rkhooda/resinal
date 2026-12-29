//! CPU-rasterized, bounded chunk cache for static micro-glyph art.
use macroquad::prelude::*;
use resinal::{
    art::{self, Density},
    world::World,
};
use std::collections::HashMap;

const CHUNK: i32 = 8;
const LIMIT: usize = 256;
const GW: u32 = 3;
const GH: u32 = 5;
struct Chunk {
    texture: Texture2D,
    used: u64,
}
pub struct ArtRenderer {
    chunks: HashMap<(i32, i32), Chunk>,
    pub density: Density,
    tick: u64,
}

// Original compact bitmap glyphs. Each row is three bits, with transparent unset pixels.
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
        _ => [0, 0, 0, 0, 0],
    }
}
impl ArtRenderer {
    pub fn new(density: Density) -> Self {
        Self {
            chunks: HashMap::new(),
            density,
            tick: 0,
        }
    }
    pub fn set_density(&mut self, density: Density) {
        if density != self.density {
            self.density = density;
            self.chunks.clear();
        }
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
                            .min_by_key(|(_, c)| c.used)
                            .map(|(k, _)| *k)
                        {
                            self.chunks.remove(&old);
                        }
                    }
                    let texture = make_chunk(world, key, self.density);
                    self.chunks.insert(
                        key,
                        Chunk {
                            texture,
                            used: self.tick,
                        },
                    );
                }
                if let Some(chunk) = self.chunks.get_mut(&key) {
                    chunk.used = self.tick;
                }
            }
        }
    }
    pub fn draw(&self, tile: [i32; 2], position: [f32; 2], size: [f32; 2], tint: Color) {
        let key = (tile[0].div_euclid(CHUNK), tile[1].div_euclid(CHUNK));
        if let Some(chunk) = self.chunks.get(&key) {
            let n = self.density.cells() as f32;
            draw_texture_ex(
                &chunk.texture,
                position[0],
                position[1],
                tint,
                DrawTextureParams {
                    dest_size: Some(vec2(size[0], size[1])),
                    source: Some(Rect::new(
                        tile[0].rem_euclid(CHUNK) as f32 * n * GW as f32,
                        tile[1].rem_euclid(CHUNK) as f32 * n * GH as f32,
                        n * GW as f32,
                        n * GH as f32,
                    )),
                    ..Default::default()
                },
            );
        }
    }
}
fn make_chunk(world: &World, key: (i32, i32), density: Density) -> Texture2D {
    let n = density.cells();
    let width = CHUNK as u32 * n as u32 * GW;
    let height = CHUNK as u32 * n as u32 * GH;
    let mut image = Image::gen_image_color(width as u16, height as u16, BLACK);
    for y in 0..CHUNK * n {
        for x in 0..CHUNK * n {
            let sample = art::sample(
                world,
                [key.0 * CHUNK * n + x, key.1 * CHUNK * n + y],
                density,
            );
            let glyph = sample.object.unwrap_or(sample.ground);
            let rows = bitmap(glyph.symbol);
            for py in 0..GH {
                for px in 0..GW {
                    let rgb = if rows[py as usize] & (1 << (2 - px)) != 0 {
                        glyph.color
                    } else {
                        sample.background
                    };
                    image.set_pixel(
                        x as u32 * GW + px,
                        y as u32 * GH + py,
                        Color::from_rgba(rgb[0], rgb[1], rgb[2], 255),
                    );
                }
            }
        }
    }
    let texture = Texture2D::from_image(&image);
    texture.set_filter(FilterMode::Nearest);
    texture
}
