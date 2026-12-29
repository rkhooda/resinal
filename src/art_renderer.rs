//! Bounded static texture cache; animated accents never regenerate static artwork.
use macroquad::prelude::*;
use resinal::art_cache::ArtCache;
use resinal::{
    art::{self, Density},
    environment::{AssetId, Environment, Layer, Placement},
    visibility::{Discovery, Perception},
    world::World,
};
use std::collections::HashMap;
const CHUNK: i32 = 8;
// Ground/roof chunks plus shared object sprites. History expands only to fit the viewport.
const LIMIT: usize = 80;
const GW: u32 = 3;
const GH: u32 = 5;
#[derive(Clone, Copy, Debug)]
pub enum RenderLayer {
    Ground = 0,
    Roof = 1,
}
pub struct ArtRenderer {
    atlas: Texture2D,
    chunks: ArtCache<[Option<Texture2D>; 2]>,
    sprites: HashMap<(AssetId, u8, Layer), Texture2D>,
    pub density: Density,
    pub environment: Environment,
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

pub struct ObjectView {
    pub bounds: [i32; 4],
    pub origin: [f32; 2],
    pub cell: [f32; 2],
    pub player: [f32; 2],
    pub time: f64,
    pub full: bool,
    pub animation: bool,
}
impl ArtRenderer {
    pub fn new(world: &World, density: Density) -> Self {
        let environment = Environment::new(world);
        let sprites = make_sprites(&environment, density);
        Self {
            atlas: make_atlas(),
            chunks: ArtCache::new(LIMIT),
            sprites,
            density,
            environment,
        }
    }
    pub fn draw_objects(
        &self,
        layer: Layer,
        v: &ObjectView,
        perception: &Perception,
        light: impl Fn(i32, i32) -> f32,
    ) {
        for p in &self.environment.placements {
            let d = p.id.definition();
            if p.at[0] + d.size[0] <= v.bounds[0]
                || p.at[0] >= v.bounds[2]
                || p.at[1] + d.size[1] <= v.bounds[1]
                || p.at[1] >= v.bounds[3]
            {
                continue;
            }
            let state = if v.full {
                Discovery::Visible
            } else {
                p.discovery(perception)
            };
            if state == Discovery::Unexplored {
                continue;
            }
            let Some(texture) = self.sprites.get(&(p.id, p.variant, layer)) else {
                continue;
            };
            let anchor = [p.at[0] as f32 + d.anchor[0], p.at[1] as f32 + d.anchor[1]];
            let mut tint = crate::shade(
                WHITE,
                light(anchor[0].floor() as i32, anchor[1].floor() as i32),
                state == Discovery::Explored,
            );
            if layer == Layer::Canopy {
                let center = [
                    p.at[0] as f32 + d.size[0] as f32 * 0.5,
                    p.at[1] as f32 + d.size[1] as f32 * 0.5,
                ];
                let distance = (center[0] - v.player[0]).hypot((center[1] - v.player[1]) * 0.7);
                if distance < 2.4 {
                    tint.a = (0.28 + distance * 0.27).min(1.0);
                }
            }
            let rotation = if v.animation && state == Discovery::Visible {
                resinal::ambient::wind(anchor, v.time) * d.sway * 0.12
            } else {
                0.0
            };
            draw_texture_ex(
                texture,
                v.origin[0] + p.at[0] as f32 * v.cell[0],
                v.origin[1] + p.at[1] as f32 * v.cell[1],
                tint,
                DrawTextureParams {
                    dest_size: Some(vec2(
                        d.size[0] as f32 * v.cell[0],
                        d.size[1] as f32 * v.cell[1],
                    )),
                    rotation,
                    pivot: Some(vec2(
                        v.origin[0] + anchor[0] * v.cell[0],
                        v.origin[1] + anchor[1] * v.cell[1],
                    )),
                    ..Default::default()
                },
            );
        }
    }
    pub fn glyph(&self, symbol: u8, position: [f32; 2], size: [f32; 2], tint: Color) {
        draw_texture_ex(
            &self.atlas,
            position[0],
            position[1],
            tint,
            DrawTextureParams {
                source: Some(Rect::new(
                    (symbol % 16) as f32 * GW as f32,
                    (symbol / 16) as f32 * GH as f32,
                    GW as f32,
                    GH as f32,
                )),
                dest_size: Some(vec2(size[0], size[1])),
                ..Default::default()
            },
        );
    }
    pub fn set_density(&mut self, density: Density) {
        if self.density != density {
            self.density = density;
            self.chunks.clear();
            self.sprites = make_sprites(&self.environment, density);
        }
    }
    pub fn cached_chunks(&self) -> usize {
        self.chunks.len()
    }
    pub fn prepare(&mut self, world: &World, bounds: [i32; 4]) {
        let [minx, miny, maxx, maxy] = bounds;
        if minx >= maxx || miny >= maxy {
            return;
        }
        let nx = (maxx - 1).div_euclid(CHUNK) - minx.div_euclid(CHUNK) + 1;
        let ny = (maxy - 1).div_euclid(CHUNK) - miny.div_euclid(CHUNK) + 1;
        self.chunks.begin_frame((nx * ny) as usize);
        for cy in miny.div_euclid(CHUNK)..=(maxy - 1).div_euclid(CHUNK) {
            for cx in minx.div_euclid(CHUNK)..=(maxx - 1).div_euclid(CHUNK) {
                self.chunks.ensure((cx, cy), || {
                    make_chunk(world, &self.environment, (cx, cy), self.density)
                });
            }
        }
    }
    pub fn misses(&self) -> u64 {
        self.chunks.misses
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
            let Some(texture) = &chunk[layer as usize] else {
                return;
            };
            draw_texture_ex(
                texture,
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
fn make_sprites(
    environment: &Environment,
    density: Density,
) -> HashMap<(AssetId, u8, Layer), Texture2D> {
    let mut sprites = HashMap::new();
    for p in &environment.placements {
        for layer in [Layer::Body, Layer::Canopy] {
            if (layer == Layer::Canopy && p.id != AssetId::Tree)
                || (layer == Layer::Body
                    && p.id.definition().layer != Layer::Body
                    && p.id != AssetId::Tree)
            {
                continue;
            }
            sprites
                .entry((p.id, p.variant, layer))
                .or_insert_with(|| make_sprite(p, density, layer));
        }
    }
    sprites
}
fn make_sprite(p: &Placement, density: Density, layer: Layer) -> Texture2D {
    let d = p.id.definition();
    let n = density.cells();
    let mut image = Image::gen_image_color(
        (d.size[0] * n * GW as i32) as u16,
        (d.size[1] * n * GH as i32) as u16,
        Color::new(0.0, 0.0, 0.0, 0.0),
    );
    for y in 0..d.size[1] * n {
        for x in 0..d.size[0] * n {
            let Some(glyph) = p.glyph([x, y], density, layer) else {
                continue;
            };
            let rows = bitmap(glyph.symbol);
            for py in 0..GH {
                for px in 0..GW {
                    let ink = rows[py as usize] & (1 << (2 - px)) != 0;
                    let rgb = if ink {
                        glyph.color
                    } else {
                        glyph.color.map(|v| (v as f32 * 0.40) as u8)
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
fn make_atlas() -> Texture2D {
    let mut image = Image::gen_image_color(
        (16 * GW) as u16,
        (8 * GH) as u16,
        Color::new(0.0, 0.0, 0.0, 0.0),
    );
    for ch in 0..128_u8 {
        let rows = bitmap(ch);
        for py in 0..GH {
            for px in 0..GW {
                if rows[py as usize] & (1 << (2 - px)) != 0 {
                    image.set_pixel(
                        (ch % 16) as u32 * GW + px,
                        (ch / 16) as u32 * GH + py,
                        WHITE,
                    );
                }
            }
        }
    }
    let texture = Texture2D::from_image(&image);
    texture.set_filter(FilterMode::Nearest);
    texture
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
) -> [Option<Texture2D>; 2] {
    let n = density.cells();
    let width = CHUNK as u32 * n as u32 * GW;
    let height = CHUNK as u32 * n as u32 * GH;
    let mut images: [Image; 2] = std::array::from_fn(|_| {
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
            let glyphs = [detail.or(Some(sample.ground)), roof];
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
                                .map(|v| (v as f32 * if layer == 1 { 0.72 } else { 0.40 }) as u8)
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
        if image.bytes.as_chunks::<4>().0.iter().all(|p| p[3] == 0) {
            return None;
        }
        let texture = Texture2D::from_image(&image);
        texture.set_filter(FilterMode::Nearest);
        Some(texture)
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
