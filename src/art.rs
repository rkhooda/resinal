//! Deterministic world-space materials. Cosmetic transitions never alter collision.
use crate::{
    environment::hash,
    world::{Terrain, World},
};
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material {
    ForestSoil,
    DryDirt,
    WetMud,
    Grass,
    Moss,
    Gravel,
    Stone,
    ShallowWater,
    DeepWater,
    Wood,
    Wall,
}
pub fn micro_to_tile(p: [i32; 2], density: Density) -> ([i32; 2], [i32; 2]) {
    let n = density.cells();
    (
        [p[0].div_euclid(n), p[1].div_euclid(n)],
        [p[0].rem_euclid(n), p[1].rem_euclid(n)],
    )
}
pub fn neighbors(world: &World, tile: [i32; 2], terrain: Terrain, radius: i32) -> usize {
    let mut count = 0;
    for y in tile[1] - radius..=tile[1] + radius {
        for x in tile[0] - radius..=tile[0] + radius {
            if world.tile(x, y) == Some(terrain) {
                count += 1;
            }
        }
    }
    count
}
/// Smooth low-frequency world-space warp followed by neighbour-informed material choice.
/// Floors/walls are never warped, so cabin structure stays precisely aligned.
pub fn material_at(world: &World, p: [f32; 2]) -> Material {
    let original = world.tile(p[0].floor() as i32, p[1].floor() as i32);
    if original == Some(Terrain::Floor) {
        return Material::Wood;
    }
    if original == Some(Terrain::Wall) {
        return Material::Wall;
    }
    let q = [
        p[0] + 0.23 * (p[1] * 2.2 + p[0] * 0.8).sin(),
        p[1] + 0.23 * (p[0] * 2.1 - p[1] * 0.7).sin(),
    ];
    let tile = [q[0].floor() as i32, q[1].floor() as i32];
    let h = hash(tile[0].div_euclid(3), tile[1].div_euclid(3), 37);
    let water = neighbors(world, tile, Terrain::Water, 1);
    match world.tile(tile[0], tile[1]).unwrap_or(Terrain::Grass) {
        Terrain::Water => {
            if water < 9 || neighbors(world, tile, Terrain::Water, 2) < 23 {
                Material::ShallowWater
            } else {
                Material::DeepWater
            }
        }
        Terrain::Path => {
            if water > 0 {
                Material::WetMud
            } else if h.is_multiple_of(5) {
                Material::Gravel
            } else {
                Material::DryDirt
            }
        }
        Terrain::Rock => {
            let fx = q[0].fract() - 0.5;
            let fy = q[1].fract() - 0.5;
            if (fx / 0.42).powi(2) + (fy / 0.35).powi(2) < 1.0 {
                Material::Stone
            } else {
                Material::Moss
            }
        }
        Terrain::Tree => Material::ForestSoil,
        Terrain::Grass | Terrain::Fence => {
            if water > 0 {
                Material::WetMud
            } else if neighbors(world, tile, Terrain::Rock, 1) > 0 || h % 9 < 2 {
                Material::Moss
            } else if neighbors(world, tile, Terrain::Tree, 2) > 6 {
                Material::ForestSoil
            } else {
                Material::Grass
            }
        }
        Terrain::Floor => Material::Wood,
        Terrain::Wall => Material::Wall,
    }
}
pub fn sample(world: &World, p: [i32; 2], density: Density) -> Sample {
    let n = density.cells();
    let (tile, local) = micro_to_tile(p, density);
    let q = [
        (p[0] as f32 + 0.5) / n as f32,
        (p[1] as f32 + 0.5) / n as f32,
    ];
    // Canonical coordinates keep motifs aligned when inspection density changes.
    let h = hash((q[0] * 8.0) as i32, (q[1] * 8.0) as i32, 3);
    let m = material_at(world, q);
    let (base, ink, chars): ([u8; 3], [u8; 3], &[u8]) = match m {
        Material::ForestSoil => ([30, 30, 20], [72, 67, 43], b"..,`':;"),
        Material::DryDirt => ([68, 54, 36], [126, 105, 72], b"..,..,:'"),
        Material::WetMud => ([39, 42, 32], [82, 88, 66], b".._-,:."),
        Material::Grass => ([27, 40, 24], [72, 100, 48], b".,'`,;/|"),
        Material::Moss => ([31, 43, 27], [86, 110, 54], b".,:;:.,'"),
        Material::Gravel => ([56, 55, 44], [125, 123, 103], b".:+.,:o"),
        Material::Stone => ([61, 67, 60], [125, 136, 119], b".%#:+."),
        Material::ShallowWater => ([31, 62, 60], [76, 113, 99], b".._--~.."),
        Material::DeepWater => ([19, 39, 46], [52, 78, 86], b"..__--.."),
        Material::Wood => (
            [66, 45, 30],
            [121, 87, 51],
            if p[1].rem_euclid(n / 2) == 0 {
                b"--------"
            } else {
                b"..:..,'-"
            },
        ),
        Material::Wall => (
            [69, 46, 29],
            [142, 107, 63],
            if local[0] == 0 || local[0] == n - 1 {
                b"||||"
            } else if p[1] % 3 == 0 {
                b"===="
            } else {
                b"--:--"
            },
        ),
    };
    let mut background = base;
    let mut color = ink;
    // Broad directional streaks and restrained grain, rather than uniform random noise.
    let broad = (q[0] * 1.8 + q[1] * 0.7).sin() * 3.0;
    for c in &mut background {
        *c = (*c as f32 + broad + (h % 5) as f32 - 2.0).clamp(0.0, 255.0) as u8;
    }
    for c in &mut color {
        *c = (*c as i16 + (h % 11) as i16 - 5).clamp(0, 255) as u8;
    }
    let patch = (q[0] * 0.61 + q[1] * 0.31).sin() * (q[1] * 0.47 - q[0] * 0.12).cos();
    if matches!(m, Material::Grass | Material::Moss | Material::ForestSoil) {
        let scale = 0.82 + patch * 0.20;
        for c in &mut color {
            *c = (*c as f32 * scale) as u8;
        }
    }
    let symbol = if m == Material::Grass && patch < -0.15 {
        b"..,'"[(h % 4) as usize]
    } else {
        chars[h as usize % chars.len()]
    };
    let mut object = None;
    if matches!(m, Material::ShallowWater | Material::DeepWater) {
        let depth = water_depth(world, q);
        let shallow = [31.0, 62.0, 60.0];
        let deep = [19.0, 39.0, 46.0];
        for i in 0..3 {
            background[i] = (shallow[i] * (1.0 - depth) + deep[i] * depth + broad) as u8;
        }
        let fx = (local[0] as f32 + 0.5) / n as f32;
        let fy = (local[1] as f32 + 0.5) / n as f32;
        if depth < 0.65
            && hash(tile[0], tile[1], 29).is_multiple_of(5)
            && ((fx - 0.5) / 0.31).powi(2) + ((fy - 0.55) / 0.19).powi(2) < 1.0
            && !(fx > 0.5 && fy < 0.55 && fy > 0.48)
        {
            object = Some(Glyph {
                symbol: if fy < 0.5 { b'=' } else { b'_' },
                color: if fy < 0.5 {
                    [132, 150, 73]
                } else {
                    [67, 101, 53]
                },
            });
        }
    }
    // Shoreline reeds and leaf litter retain stable rooted positions.
    if m == Material::WetMud
        && world.tile(tile[0], tile[1]) != Some(Terrain::Water)
        && h.is_multiple_of(11)
    {
        object = Some(Glyph {
            symbol: b"/|\\"[(h % 3) as usize],
            color: [116, 127, 70],
        });
    }
    Sample {
        background,
        ground: Glyph { symbol, color },
        object,
    }
}
/// Distance to the nearest dry cell edge, rather than a stepped tile count.
pub fn water_depth(world: &World, p: [f32; 2]) -> f32 {
    let tile = [p[0].floor() as i32, p[1].floor() as i32];
    let mut distance = 3.0_f32;
    for y in tile[1] - 3..=tile[1] + 3 {
        for x in tile[0] - 3..=tile[0] + 3 {
            if world.tile(x, y) != Some(Terrain::Water) {
                let dx = ((p[0] - x as f32 - 0.5).abs() - 0.5).max(0.0);
                let dy = ((p[1] - y as f32 - 0.5).abs() - 0.5).max(0.0);
                distance = distance.min(dx.hypot(dy));
            }
        }
    }
    (distance / 3.0).clamp(0.0, 1.0)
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
        let e = crate::environment::Environment::new(&w);
        assert!((0..32).any(|y| (0..24).any(|x| e
            .sample([x, y], Density::Eight, crate::environment::Layer::Canopy)
            .is_some())));
        assert!(World::load(include_str!("../assets/showcase.json")).is_ok());
    }
    #[test]
    fn pond_depth_changes_continuously_across_logical_boundaries() {
        let w = World::load(include_str!("../assets/map.json")).unwrap();
        assert!(water_depth(&w, [29.5, 47.5]) > water_depth(&w, [37.5, 50.5]));
        assert!((water_depth(&w, [35.999, 50.4]) - water_depth(&w, [36.001, 50.4])).abs() < 0.001);
    }
    #[test]
    fn transitions_use_neighbors_and_preserve_structure() {
        let w = World::load(
            r#"{"width":5,"height":3,"spawn":[0.5,1.5],"rows":["ggwww","gdwww","ggwww"]}"#,
        )
        .unwrap();
        assert_eq!(material_at(&w, [1.5, 1.5]), Material::WetMud);
        assert_eq!(material_at(&w, [2.5, 1.5]), Material::ShallowWater);
        assert!(!w.walkable(2, 1));
        let a = material_at(&w, [1.01, 1.1]);
        let b = material_at(&w, [0.99, 1.1]);
        assert_eq!(a, b);
    }
}
