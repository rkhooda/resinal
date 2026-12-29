//! Small atlas-based accents over cached artwork; all positions are world anchored.
use crate::{art_renderer::ArtRenderer, shade};
use macroquad::prelude::*;
use resinal::{
    ambient,
    environment::{hash, AssetId},
    visibility::{Discovery, Perception},
    world::{Terrain, World},
};
pub struct Context {
    pub bounds: [i32; 4],
    pub origin: [f32; 2],
    pub cell: [f32; 2],
    pub time: f64,
    pub rain: bool,
    pub enabled: bool,
    pub full: bool,
    pub lantern: Option<[f32; 2]>,
    pub player: [f32; 2],
    pub moving: bool,
}
pub fn draw(
    art: &ArtRenderer,
    world: &World,
    perception: &Perception,
    c: &Context,
    light: impl Fn(i32, i32) -> f32,
) {
    if !c.enabled {
        return;
    }
    let [minx, miny, maxx, maxy] = c.bounds;
    let mut water_budget = 384;
    let mut ripple_budget = 64;
    let mut grass_budget = 128;
    for y in miny..maxy {
        for x in minx..maxx {
            if !c.full && perception.state(x, y) != Discovery::Visible {
                continue;
            }
            let l = light(x, y);
            let h = hash(x, y, 89);
            let origin = [
                c.origin[0] + x as f32 * c.cell[0],
                c.origin[1] + y as f32 * c.cell[1],
            ];
            let point = [x as f32 + 0.5, y as f32 + 0.5];
            let terrain = world.tile(x, y);
            if terrain == Some(Terrain::Water) && water_budget > 0 {
                let phase = ambient::water_phase(point, c.time);
                let warm = c
                    .lantern
                    .is_some_and(|p| (p[0] - point[0]).hypot(p[1] - point[1]) < 7.0);
                let reflection = (1..=3).any(|dy| {
                    world.tile(x, y - dy) == Some(Terrain::Tree)
                        && (c.full || perception.state(x, y - dy) == Discovery::Visible)
                });
                for i in 0..3 {
                    let fx = 0.12 + i as f32 * 0.27 + phase * 0.025;
                    let fy = 0.20 + ((h / 7 + i * 13) % 55) as f32 / 100.0;
                    let mut color = shade(
                        if warm {
                            Color::from_rgba(164, 128, 76, 255)
                        } else if reflection {
                            Color::from_rgba(60, 91, 57, 255)
                        } else {
                            Color::from_rgba(88, 130, 132, 255)
                        },
                        l,
                        false,
                    );
                    color.a = 0.18 + 0.14 * (phase * 0.5 + 0.5);
                    art.glyph(
                        b'_',
                        [origin[0] + fx * c.cell[0], origin[1] + fy * c.cell[1]],
                        [c.cell[0] * 0.22, c.cell[1] * 0.10],
                        color,
                    );
                }
                water_budget -= 1;
            }
            // Rain rings fade smoothly to zero at both ends of their fixed-position cycle.
            if (c.rain
                || (c.moving && (point[0] - c.player[0]).hypot(point[1] - c.player[1]) < 2.5))
                && matches!(terrain, Some(Terrain::Water | Terrain::Path))
                && h.is_multiple_of(3)
                && ripple_budget > 0
            {
                let (p, r, alpha) = ambient::ripple([x, y], c.time);
                let mut color = shade(Color::from_rgba(125, 151, 140, 255), l, false);
                color.a = alpha * 0.38;
                for (symbol, dx, dy) in [
                    (b'_', -r * 0.5, -r * 0.5),
                    (b'_', -r * 0.5, r * 0.5),
                    (b'(', -r, 0.0),
                    (b')', r, 0.0),
                ] {
                    art.glyph(
                        symbol,
                        [
                            origin[0] + (p[0] + dx) * c.cell[0],
                            origin[1] + (p[1] + dy) * c.cell[1],
                        ],
                        [c.cell[0] * 0.14, c.cell[1] * 0.10],
                        color,
                    );
                }
                ripple_budget -= 1;
            }
            if terrain == Some(Terrain::Grass) && h.is_multiple_of(9) && grass_budget > 0 {
                let sway = ambient::wind(point, c.time) * 0.045
                    + if c.moving && (point[0] - c.player[0]).hypot(point[1] - c.player[1]) < 1.7 {
                        0.035
                    } else {
                        0.0
                    };
                let mut color = shade(Color::from_rgba(109, 134, 67, 255), l, false);
                color.a = 0.44;
                art.glyph(
                    b'\'',
                    [
                        origin[0] + (0.4 + sway) * c.cell[0],
                        origin[1] + 0.35 * c.cell[1],
                    ],
                    [c.cell[0] * 0.13, c.cell[1] * 0.27],
                    color,
                );
                grass_budget -= 1;
            }
        }
    }
    // The light source stays fixed; only a tiny surface highlight varies.
    for p in &world.assets {
        if !matches!(p.id, AssetId::Window | AssetId::Lamp | AssetId::LanternPost) {
            continue;
        }
        let x = p.at[0];
        let y = p.at[1];
        if x < minx
            || x >= maxx
            || y < miny
            || y >= maxy
            || (!c.full && perception.state(x, y) != Discovery::Visible)
        {
            continue;
        }
        let mut color = shade(Color::from_rgba(236, 185, 100, 255), light(x, y), false);
        color.a = 0.10 + 0.035 * (c.time as f32 * 1.3 + x as f32).sin();
        art.glyph(
            b'+',
            [
                c.origin[0] + (x as f32 + 0.42) * c.cell[0],
                c.origin[1] + (y as f32 + 0.3) * c.cell[1],
            ],
            [c.cell[0] * 0.15, c.cell[1] * 0.18],
            color,
        );
    }
}
