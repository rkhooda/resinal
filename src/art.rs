//! Deterministic, renderer-independent micro-glyph artwork.
use crate::world::{Terrain, World};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Density {
    Four,
    Eight,
}
impl Density {
    pub fn cells(self) -> i32 {
        match self {
            Self::Four => 4,
            Self::Eight => 8,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glyph {
    pub symbol: u8,
    pub color: [u8; 3],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sample {
    pub background: [u8; 3],
    pub ground: Glyph,
    pub object: Option<Glyph>,
}
/// Converts global micro-cell coordinates, including negative positions, to tile and local coordinates.
pub fn micro_to_tile(p: [i32; 2], density: Density) -> ([i32; 2], [i32; 2]) {
    let n = density.cells();
    (
        [p[0].div_euclid(n), p[1].div_euclid(n)],
        [p[0].rem_euclid(n), p[1].rem_euclid(n)],
    )
}
fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ seed;
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb_352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846c_a68b);
    h ^ (h >> 16)
}
fn glyph(chars: &[u8], color: [u8; 3], h: u32) -> Glyph {
    Glyph {
        symbol: chars[h as usize % chars.len()],
        color,
    }
}
/// Samples original ground and object templates. Nearby terrain is sampled with a small,
/// world-anchored warp to soften material boundaries without changing collision.
pub fn sample(world: &World, p: [i32; 2], density: Density) -> Sample {
    let n = density.cells();
    let (tile, local) = micro_to_tile(p, density);
    let warp = |x, y, seed| (hash(x / 3, y / 3, seed) % 5) as i32 - 2;
    let warped = [
        p[0] + warp(p[0], p[1], 19) * n / 8,
        p[1] + warp(p[0], p[1], 53) * n / 8,
    ];
    let material_tile = micro_to_tile(warped, density).0;
    let material = world
        .tile(material_tile[0], material_tile[1])
        .unwrap_or(Terrain::Grass);
    let original = world.tile(tile[0], tile[1]).unwrap_or(Terrain::Grass);
    let h = hash(p[0], p[1], 3);
    let cluster = hash(p[0].div_euclid(n * 2), p[1].div_euclid(n * 2), 91) % 100;
    let (bg, ground) = match material {
        Terrain::Grass | Terrain::Tree | Terrain::Rock => {
            let lush = cluster < 48;
            (
                [19 + (h % 5) as u8, 30 + (h % 7) as u8, 19 + (h % 4) as u8],
                glyph(
                    if lush { b",;'/\\|:.." } else { b"...,'`/" },
                    if lush { [74, 105, 54] } else { [58, 79, 45] },
                    h,
                ),
            )
        }
        Terrain::Path => (
            [48 + (h % 8) as u8, 39 + (h % 6) as u8, 28 + (h % 4) as u8],
            glyph(b"..,;:'-", [128, 108, 76], h),
        ),
        Terrain::Water => (
            [20 + (h % 4) as u8, 40 + (h % 7) as u8, 43 + (h % 6) as u8],
            glyph(b"..-~__", [72, 112, 111], h),
        ),
        Terrain::Floor => (
            [46 + (h % 4) as u8, 34 + (h % 4) as u8, 25],
            glyph(
                if p[1] % (n * 2) == 0 {
                    b"----="
                } else {
                    b"...'-"
                },
                [110, 82, 55],
                h,
            ),
        ),
        Terrain::Wall => ([38, 29, 22], glyph(b"|#=-", [106, 80, 55], h)),
        Terrain::Fence => ([29, 31, 21], glyph(b".|-", [107, 85, 56], h)),
    };
    // A tree's canopy extends into neighbouring ground cells; its anchor and
    // collision remain at the original logical tile.
    let fx = (local[0] as f32 + 0.5) / n as f32;
    let fy = (local[1] as f32 + 0.5) / n as f32;
    let mut object = None;
    if matches!(original, Terrain::Grass | Terrain::Tree | Terrain::Path) {
        'trees: for ty in tile[1]..=tile[1] + 1 {
            for tx in tile[0] - 1..=tile[0] + 1 {
                if world.tile(tx, ty) != Some(Terrain::Tree) {
                    continue;
                }
                let dx = tile[0] as f32 + fx - (tx as f32 + 0.5);
                let dy = tile[1] as f32 + fy - (ty as f32 + 0.18);
                let canopy = (dx / 0.75).powi(2) + (dy / 0.52).powi(2);
                if canopy < 0.88 + (hash(p[0] / 2, p[1] / 2, 77) % 22) as f32 / 100.0 {
                    let c = if dy < -0.1 {
                        [91, 124, 67]
                    } else if dx > 0.15 {
                        [49, 78, 43]
                    } else {
                        [66, 99, 50]
                    };
                    object = Some(glyph(b"%&*#;:+", c, h));
                    break 'trees;
                }
                if dx.abs() < 0.14 && dy > 0.25 && dy < 0.76 {
                    object = Some(glyph(b"|/\\", [128, 95, 60], h));
                    break 'trees;
                }
            }
        }
    }
    if object.is_none() {
        object = match original {
            Terrain::Rock => {
                let shape = ((fx - 0.5) / 0.43).powi(2) + ((fy - 0.58) / 0.3).powi(2) < 1.0;
                shape.then(|| {
                    glyph(
                        b"%#:.+",
                        if fy < 0.5 {
                            [136, 139, 118]
                        } else {
                            [83, 96, 77]
                        },
                        h,
                    )
                })
            }
            Terrain::Fence => ((fx - 0.5).abs() < 0.14 || (fy - 0.5).abs() < 0.1)
                .then(|| glyph(b"|=-", [142, 111, 70], h)),
            // Small fern motifs appear in clustered pockets of otherwise open grass.
            Terrain::Grass if cluster < 25 && hash(tile[0], tile[1], 131).is_multiple_of(5) => {
                let stem = (fx - 0.5).abs() < 0.09 && fy > 0.2 && fy < 0.9;
                let frond = (fy > 0.25 && fy < 0.72)
                    && ((fx - 0.5).abs() - (0.75 - fy) * 0.35).abs() < 0.09;
                (stem || frond).then(|| glyph(b"/\\|", [99, 128, 70], h))
            }
            _ => None,
        };
    }
    Sample {
        background: bg,
        ground,
        object,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mapping_handles_negative_and_density() {
        assert_eq!(micro_to_tile([-1, 8], Density::Eight), ([-1, 1], [7, 0]));
        assert_eq!(micro_to_tile([5, 3], Density::Four), ([1, 0], [1, 3]));
    }
    #[test]
    fn samples_are_stable_and_objects_are_composed() {
        let w = World::load(include_str!("../assets/map.json")).unwrap();
        for y in 390..410 {
            for x in 390..410 {
                assert_eq!(
                    sample(&w, [x, y], Density::Eight),
                    sample(&w, [x, y], Density::Eight)
                );
            }
        }
        let tree = (0..8)
            .flat_map(|y| (0..8).map(move |x| [x, y]))
            .filter(|p| sample(&w, *p, Density::Eight).object.is_some())
            .count();
        assert!(tree > 8);
        assert!(World::load(include_str!("../assets/showcase.json")).is_ok());
    }
}
