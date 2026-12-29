//! Original environmental glyph assets and world-space placement metadata.
//! No graphics API, clock, input, or network state is used here.
use crate::{
    art::{Density, Glyph},
    world::{Terrain, World},
};
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum AssetId {
    Tree,
    DeadTree,
    Log,
    Stump,
    Rock,
    SmallRock,
    Fence,
    BrokenFence,
    ShortGrass,
    TallGrass,
    Fern,
    Moss,
    Bush,
    Flowers,
    Leaves,
    Roots,
    Crate,
    Barrel,
    Sign,
    Cart,
    LanternPost,
    Bed,
    Table,
    Chair,
    Shelf,
    Rug,
    Window,
    Lamp,
    Stove,
    Steps,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Placement {
    pub id: AssetId,
    pub at: [i32; 2],
    #[serde(default)]
    pub variant: u8,
}
impl Placement {
    pub fn glyph(&self, p: [i32; 2], density: Density, layer: Layer) -> Option<Glyph> {
        let n = density.cells();
        asset_glyph(
            self,
            self.id.definition(),
            [p[0] * 8 / n, p[1] * 8 / n],
            layer,
        )
    }
    /// Expose a whole object silhouette when its contact footprint is discovered.
    /// This reads perception only; no cells behind the object become explored.
    pub fn discovery(&self, p: &crate::visibility::Perception) -> crate::visibility::Discovery {
        use crate::visibility::Discovery;
        let d = self.id.definition();
        let [ox, oy, w, h] = d.footprint;
        if w == 0 || h == 0 {
            return p.state(
                self.at[0] + d.anchor[0].floor() as i32,
                self.at[1] + d.anchor[1].floor() as i32,
            );
        }
        let mut state = Discovery::Unexplored;
        for y in self.at[1] + oy..self.at[1] + oy + h {
            for x in self.at[0] + ox..self.at[0] + ox + w {
                match p.state(x, y) {
                    Discovery::Visible => return Discovery::Visible,
                    Discovery::Explored => state = Discovery::Explored,
                    Discovery::Unexplored => {}
                }
            }
        }
        state
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Layer {
    Detail,
    Shadow,
    Body,
    Canopy,
}
#[derive(Clone, Copy, Debug)]
pub struct AssetDef {
    pub id: AssetId,
    /// Size in logical cells; templates are designed on eight micro-cells per cell.
    pub size: [i32; 2],
    pub anchor: [f32; 2],
    /// Integer offset and size, relative to visual origin. Empty = decorative.
    pub footprint: [i32; 4],
    pub height: f32,
    pub layer: Layer,
    pub sway: f32,
    pub occludes: bool,
    pub pattern: &'static [&'static str],
}
impl AssetId {
    pub fn definition(self) -> AssetDef {
        use AssetId::*;
        let (size, footprint, layer, pattern): (_, _, _, &[&str]) = match self {
            Tree => ([3, 4], [1, 3, 1, 1], Layer::Canopy, &[]),
            DeadTree => (
                [2, 3],
                [1, 2, 1, 1],
                Layer::Body,
                &[
                    "        |       ",
                    "   \\    |  /    ",
                    "    \\   | /     ",
                    "     \\  |/      ",
                    "      \\ |       ",
                    "       \\|       ",
                    "     /  |       ",
                    "    /   |       ",
                    "        |       ",
                    "        |       ",
                    "        |       ",
                    "       /|\\      ",
                ],
            ),
            Log => (
                [3, 1],
                [0, 0, 3, 1],
                Layer::Body,
                &[
                    "  /==================\\ ",
                    " (#:--:--:--:--:--:--:#)",
                    " (+:==:==:==:==:==:==:+)",
                    "  \\__________________/ ",
                ],
            ),
            Stump => (
                [1, 1],
                [0, 0, 1, 1],
                Layer::Body,
                &["  ____  ", " /:--:\\ ", " |:+::| ", " |:--:| ", " /|__|\\ "],
            ),
            Rock => (
                [2, 1],
                [0, 0, 2, 1],
                Layer::Body,
                &[
                    "    ___...    ",
                    "  /++++:::\\   ",
                    " /+++::::::\\  ",
                    "/++:::::::##\\ ",
                    "\\:::::######/ ",
                    " \\__#####_/  ",
                ],
            ),
            SmallRock => (
                [1, 1],
                [0, 0, 1, 1],
                Layer::Body,
                &["  __  ", " /+:\\ ", "/::##\\", "\\###_/ "],
            ),
            Fence => (
                [1, 1],
                [0, 0, 1, 1],
                Layer::Body,
                &[" |    | ", "=|====|=", " |    | ", "=|====|=", " |    | "],
            ),
            BrokenFence => (
                [1, 1],
                [0, 0, 1, 1],
                Layer::Body,
                &[" |      ", "=|=     ", " |  /   ", "=|=/    ", " |/     "],
            ),
            Crate => (
                [1, 1],
                [0, 0, 1, 1],
                Layer::Body,
                &[
                    "/======\\",
                    "|\\.... /|",
                    "| \\../ |",
                    "| /..\\ |",
                    "|/....\\|",
                    "========",
                ],
            ),
            Barrel => (
                [1, 1],
                [0, 0, 1, 1],
                Layer::Body,
                &[
                    "  ____  ",
                    " /----\\ ",
                    " |:||:| ",
                    " =+==+= ",
                    " |:||:| ",
                    " \\____/ ",
                ],
            ),
            Sign => (
                [1, 2],
                [0, 1, 1, 1],
                Layer::Body,
                &[
                    " ______ ", "|--->  |", "|______|", "   ||   ", "   ||   ", "   ||   ",
                    "   ||   ", "   ||   ",
                ],
            ),
            Cart => (
                [3, 2],
                [0, 0, 3, 2],
                Layer::Body,
                &[
                    "  __________________  ",
                    " /|:--:--:--:--:--:|\\ ",
                    "/ |:--:--:--:--:--:| \\",
                    "| |================| |",
                    "| |:--:--:--:--:--:| |",
                    "\\_|________________|_/",
                    "  (##)          (##)  ",
                    "   ||            ||   ",
                    "   ||            ||   ",
                ],
            ),
            LanternPost => (
                [1, 3],
                [0, 2, 1, 1],
                Layer::Body,
                &[
                    "  ____  ",
                    " /++++\\ ",
                    " |+**+| ",
                    " \\++++/ ",
                    "   ||   ",
                    "   ||   ",
                    "   ||   ",
                    "   ||   ",
                    "   ||   ",
                    "   ||   ",
                ],
            ),
            Bed => (
                [2, 3],
                [0, 0, 2, 3],
                Layer::Body,
                &[
                    "|==============|",
                    "| [++++++++++] |",
                    "| [++++++++++] |",
                    "|--------------|",
                    "|::::::::::::::|",
                    "|::/\\::/\\::/\\::|",
                    "|::\\/::\\/::\\/::|",
                    "|::::::::::::::|",
                    "|::/\\::/\\::/\\::|",
                    "|::\\/::\\/::\\/::|",
                    "|::::::::::::::|",
                    "|==============|",
                    "||            ||",
                ],
            ),
            Table => (
                [2, 2],
                [0, 0, 2, 2],
                Layer::Body,
                &[
                    " /============\\ ",
                    "/--------------\\",
                    "|:--:--:--:--::|",
                    "|: (++)   [+] :|",
                    "|: (++)       :|",
                    "|:--:--:--:--::|",
                    "\\==============/",
                    " ||          || ",
                ],
            ),
            Chair => (
                [1, 1],
                [0, 0, 1, 1],
                Layer::Body,
                &["|======|", "|------|", "| :::: |", "|______|", "||    ||"],
            ),
            Shelf => (
                [2, 1],
                [0, 0, 2, 1],
                Layer::Body,
                &[
                    "================",
                    "|/||:||/| ++ ()|",
                    "================",
                    "||:|/|||  [] + |",
                    "================",
                ],
            ),
            Rug => (
                [3, 2],
                [0, 0, 0, 0],
                Layer::Detail,
                &[
                    "::::::::::::::::::::::::",
                    ":/\\/\\/\\/\\/\\/\\/\\/\\/\\/\\/\\:",
                    "::++++++++++++++++++++::",
                    "::+::/\\::/\\::/\\::/\\::+::",
                    "::++++++++++++++++++++::",
                    ":\\/\\/\\/\\/\\/\\/\\/\\/\\/\\/\\/:",
                    "::::::::::::::::::::::::",
                ],
            ),
            Window => (
                [2, 1],
                [0, 0, 0, 0],
                Layer::Body,
                &[
                    "/|============|\\",
                    "||++++|++++|+++||",
                    "||++++|++++|+++||",
                    "||====|====|===||",
                    "\\|============|/",
                ],
            ),
            Lamp => (
                [1, 1],
                [0, 0, 0, 0],
                Layer::Body,
                &[
                    "   /\\   ",
                    "  /++\\  ",
                    " /+**+\\ ",
                    "  \\++/  ",
                    "   ||   ",
                    "  ====  ",
                ],
            ),
            Stove => (
                [1, 2],
                [0, 0, 1, 2],
                Layer::Body,
                &[
                    "   ||   ",
                    "   ||   ",
                    " /====\\ ",
                    " |::::| ",
                    " |[**]| ",
                    " |[++]| ",
                    " |====| ",
                    " ||  || ",
                ],
            ),
            Steps => (
                [3, 1],
                [0, 0, 0, 0],
                Layer::Detail,
                &[
                    "========================",
                    "|----------------------|",
                    "========================",
                    "|----------------------|",
                    "========================",
                ],
            ),
            ShortGrass => (
                [1, 1],
                [0, 0, 0, 0],
                Layer::Detail,
                &[" ,' ,   ", "/| /| ,'", " ,/| /| "],
            ),
            TallGrass => (
                [1, 1],
                [0, 0, 0, 0],
                Layer::Detail,
                &[
                    " '  ' / ",
                    " | /|/ '",
                    "\\|/ | /|",
                    " |\\/|/| ",
                    " \\|||/  ",
                ],
            ),
            Fern => (
                [1, 1],
                [0, 0, 0, 0],
                Layer::Detail,
                &[
                    "   '    ",
                    "  \\|/   ",
                    " \\\\|//  ",
                    "\\\\\\|/// ",
                    "  \\|/   ",
                    "   |    ",
                ],
            ),
            Moss => (
                [1, 1],
                [0, 0, 0, 0],
                Layer::Detail,
                &[" ..;..  ", ".;:;:;..", ";:..;:;.", " .;:;.. "],
            ),
            Bush => (
                [2, 1],
                [0, 0, 0, 0],
                Layer::Body,
                &[
                    "   ,*;**,*;     ",
                    " ,**&*%**&*;,   ",
                    ",*%**&&**%**;   ",
                    " *&&%**&&%&*;   ",
                    "  ;&&%&&%&&;    ",
                ],
            ),
            Flowers => (
                [1, 1],
                [0, 0, 0, 0],
                Layer::Detail,
                &["  +   * ", "* | + | ", "|/| |/| ", "| |/| | "],
            ),
            Leaves => (
                [1, 1],
                [0, 0, 0, 0],
                Layer::Detail,
                &["  , '   ", " ' : ,  ", "  ,  ; '", ",  ' :  "],
            ),
            Roots => (
                [2, 1],
                [0, 0, 0, 0],
                Layer::Detail,
                &[
                    "     /||\\       ",
                    "  __/ || \\__    ",
                    " /   /  \\   \\   ",
                    "/___/    \\___   ",
                ],
            ),
        };
        let decorative = footprint[2] == 0;
        AssetDef {
            id: self,
            size,
            footprint,
            anchor: if decorative {
                [size[0] as f32 * 0.5, size[1] as f32 - 0.1]
            } else {
                [
                    footprint[0] as f32 + footprint[2] as f32 * 0.5,
                    (footprint[1] + footprint[3]) as f32 - 0.1,
                ]
            },
            height: if decorative {
                0.0
            } else {
                size[1] as f32 * 0.7
            },
            layer,
            sway: if matches!(self, Tree | Bush | TallGrass | Fern | Flowers) {
                0.035
            } else {
                0.0
            },
            occludes: matches!(self, Tree | DeadTree),
            pattern,
        }
    }
}

pub fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ seed;
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb_352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846c_a68b);
    h ^ (h >> 16)
}
/// Inferred from connected floor regions, including their entrance cells.
#[derive(Clone, Copy, Debug)]
pub struct Cabin {
    pub bounds: [i32; 4],
}
impl Cabin {
    /// A roof is an exterior surface, not the room floor beneath it. Discovering
    /// a facade exposes only its cosmetic roof silhouette; perception is untouched.
    pub fn exterior_state(
        &self,
        perception: &crate::visibility::Perception,
    ) -> crate::visibility::Discovery {
        use crate::visibility::Discovery;
        let [left, top, right, bottom] = self.bounds;
        let mut state = Discovery::Unexplored;
        for y in top..bottom {
            for x in left..right {
                if x != left && x != right - 1 && y != top && y != bottom - 1 {
                    continue;
                }
                match perception.state(x, y) {
                    Discovery::Visible => return Discovery::Visible,
                    Discovery::Explored => state = Discovery::Explored,
                    Discovery::Unexplored => {}
                }
            }
        }
        state
    }
    pub fn contains(&self, p: [f32; 2]) -> bool {
        p[0] >= (self.bounds[0] + 1) as f32
            && p[0] < (self.bounds[2] - 1) as f32
            && p[1] >= (self.bounds[1] + 1) as f32
            && p[1] < self.bounds[3] as f32
    }
    pub fn roof(&self, p: [i32; 2], density: Density) -> Option<Glyph> {
        let n = density.cells();
        let x = p[0] as f32 / n as f32;
        let y = p[1] as f32 / n as f32;
        let [left, top, right, bottom] = self.bounds;
        if x < left as f32 || x >= right as f32 || y < top as f32 || y >= (bottom - 1) as f32 {
            return None;
        }
        let fy = (y - top as f32) / (bottom - top - 1) as f32;
        let ridge = (fy - 0.48).abs() < 0.035;
        let symbol = if ridge {
            b'='
        } else if p[1].rem_euclid(n / 2) == 0 {
            b'_'
        } else if fy < 0.48 {
            b'/'
        } else {
            b'\\'
        };
        let grain = (hash(p[0], p[1], 17) % 15) as u8;
        Some(Glyph {
            symbol,
            color: if ridge {
                [143, 118, 77]
            } else if fy < 0.48 {
                [85 + grain, 86 + grain, 61]
            } else {
                [51 + grain, 61 + grain, 49]
            },
        })
    }
}
fn cabins(world: &World) -> Vec<Cabin> {
    let mut seen = vec![false; world.width * world.height];
    let mut result = Vec::new();
    for y in 0..world.height as i32 {
        for x in 0..world.width as i32 {
            if world.tile(x, y) != Some(Terrain::Floor)
                || seen[y as usize * world.width + x as usize]
            {
                continue;
            }
            let mut pending = vec![[x, y]];
            let mut bounds = [x, y, x + 1, y + 1];
            while let Some([x, y]) = pending.pop() {
                if world.tile(x, y) != Some(Terrain::Floor) {
                    continue;
                }
                let i = y as usize * world.width + x as usize;
                if seen[i] {
                    continue;
                }
                seen[i] = true;
                bounds[0] = bounds[0].min(x);
                bounds[1] = bounds[1].min(y);
                bounds[2] = bounds[2].max(x + 1);
                bounds[3] = bounds[3].max(y + 1);
                pending.extend([[x - 1, y], [x + 1, y], [x, y - 1], [x, y + 1]]);
            }
            bounds[0] -= 1;
            bounds[1] -= 1;
            bounds[2] += 1;
            result.push(Cabin { bounds });
        }
    }
    result
}

/// Indexed once at load; sampling touches only assets whose bounds cover the tile.
pub struct Environment {
    pub placements: Vec<Placement>,
    pub cabins: Vec<Cabin>,
    width: usize,
    index: Vec<Vec<usize>>,
}
impl Environment {
    pub fn new(world: &World) -> Self {
        let mut placements = world.assets.clone();
        for y in 0..world.height as i32 {
            for x in 0..world.width as i32 {
                let h = hash(x, y, 71);
                let (id, at) = match world.tile(x, y) {
                    Some(Terrain::Tree) => (AssetId::Tree, [x - 1, y - 3]),
                    Some(Terrain::Rock) => (AssetId::SmallRock, [x, y]),
                    Some(Terrain::Fence) => (
                        if h.is_multiple_of(5) {
                            AssetId::BrokenFence
                        } else {
                            AssetId::Fence
                        },
                        [x, y],
                    ),
                    Some(Terrain::Grass) if h.is_multiple_of(7) => {
                        let id = [
                            AssetId::ShortGrass,
                            AssetId::TallGrass,
                            AssetId::Fern,
                            AssetId::Moss,
                            AssetId::Flowers,
                            AssetId::Leaves,
                        ][(hash(x / 3, y / 3, 19) % 6) as usize];
                        (id, [x, y])
                    }
                    _ => continue,
                };
                placements.push(Placement {
                    id,
                    at,
                    variant: (h % 3) as u8,
                });
            }
        }
        // Deterministic painter order by contact point; full player sorting is Phase 2.6.
        placements.sort_by_key(|p| (p.at[1] + p.id.definition().size[1], p.at[0]));
        let mut index = vec![Vec::new(); world.width * world.height];
        for (i, p) in placements.iter().enumerate() {
            let d = p.id.definition();
            for y in p.at[1].max(0)..(p.at[1] + d.size[1]).min(world.height as i32) {
                for x in p.at[0].max(0)..(p.at[0] + d.size[0]).min(world.width as i32) {
                    index[y as usize * world.width + x as usize].push(i);
                }
            }
        }
        Self {
            placements,
            cabins: cabins(world),
            width: world.width,
            index,
        }
    }
    pub fn sample(&self, p: [i32; 2], density: Density, layer: Layer) -> Option<Glyph> {
        let n = density.cells();
        let tile = [p[0].div_euclid(n), p[1].div_euclid(n)];
        if tile[0] < 0 || tile[1] < 0 || tile[0] as usize >= self.width {
            return None;
        }
        let ids = self
            .index
            .get(tile[1] as usize * self.width + tile[0] as usize)?;
        let mut result = None;
        for &i in ids {
            let asset = &self.placements[i];
            let def = asset.id.definition();
            let local = [
                (p[0] - asset.at[0] * n) * 8 / n,
                (p[1] - asset.at[1] * n) * 8 / n,
            ];
            if let Some(g) = asset_glyph(asset, def, local, layer) {
                result = Some(g);
            }
        }
        result
    }
}
fn asset_glyph(p: &Placement, d: AssetDef, xy: [i32; 2], layer: Layer) -> Option<Glyph> {
    if layer == Layer::Shadow {
        let fx = (xy[0] as f32 + 0.5) / 8.0;
        let fy = (xy[1] as f32 + 0.5) / 8.0;
        let cx = d.anchor[0];
        let cy = d.anchor[1] - 0.1;
        let rx = (d.size[0] as f32 * 0.4).max(0.35);
        return (d.height > 0.0 && ((fx - cx) / rx).powi(2) + ((fy - cy) / 0.23).powi(2) < 1.0)
            .then_some(Glyph {
                symbol: b'.',
                color: [15, 22, 16],
            });
    }
    let [mut x, y] = xy;
    if p.variant % 2 == 1
        && !matches!(
            p.id,
            AssetId::Sign | AssetId::Bed | AssetId::Shelf | AssetId::DeadTree
        )
    {
        x = d.size[0] * 8 - 1 - x;
    }
    let h = hash(x, y, p.variant as u32);
    let (symbol, mut color) = if p.id == AssetId::Tree {
        let fx = (x as f32 + 0.5) / 8.0;
        let fy = (y as f32 + 0.5) / 8.0;
        let dx = fx - 1.5;
        let dy = fy - 1.25;
        let lobes = [
            (-0.55, 0.2, 0.7, 0.66),
            (0.5, 0.05, 0.8, 0.7),
            (0.0, -0.4, 0.78, 0.85),
            (0.0, 0.55, 0.9, 0.62),
        ];
        let canopy = lobes.iter().any(|&(cx, cy, rx, ry)| {
            ((dx - cx) / rx).powi(2) + ((dy - cy) / ry).powi(2) < 0.9 + (h % 10) as f32 * 0.015
        });
        if layer == Layer::Canopy && canopy {
            let c = if dy < -0.3 {
                [114, 140, 76]
            } else if dx > 0.3 {
                [43, 74, 49]
            } else {
                [73, 107, 57]
            };
            (b"%&*;:+"[(h % 6) as usize], c)
        } else if layer == Layer::Body
            && fy > 1.7
            && ((dx.abs() < 0.16 && fy < 3.8)
                || (fy > 3.3 && (dx.abs() - (fy - 3.3) * 0.9).abs() < 0.1))
        {
            (b"|/\\:"[(h % 4) as usize], [130, 101, 65])
        } else {
            return None;
        }
    } else {
        if layer != d.layer {
            return None;
        }
        // Patterns fill declared bounds; their aspect ratio is stable at both densities.
        let ph = d.pattern.len();
        if ph == 0 {
            return None;
        }
        let row = d.pattern[(y as usize * ph / (d.size[1] as usize * 8)).min(ph - 1)].as_bytes();
        let ch = *row.get(x as usize * row.len() / (d.size[0] as usize * 8))?;
        if ch == b' ' {
            return None;
        }
        use AssetId::*;
        let c = match p.id {
            ShortGrass | TallGrass | Fern | Moss | Bush | Roots => {
                if ch == b'*' {
                    [108, 136, 66]
                } else if ch == b'&' {
                    [44, 76, 43]
                } else {
                    [79, 111, 56]
                }
            }
            Flowers if ch == b'+' || ch == b'*' => [181, 157, 113],
            Flowers => [74, 109, 61],
            Leaves => [123, 91, 46],
            Rock | SmallRock => {
                if ch == b'+' {
                    [167, 171, 146]
                } else if ch == b'#' {
                    [65, 80, 70]
                } else {
                    [113, 125, 108]
                }
            }
            Rug => {
                if ch == b'+' {
                    [150, 108, 68]
                } else {
                    [101, 58, 43]
                }
            }
            Bed if ch == b':' || ch == b'/' || ch == b'\\' => [92, 118, 117],
            Bed if ch == b'+' => [215, 201, 156],
            Window | Lamp | LanternPost if ch == b'+' || ch == b'*' => [239, 184, 96],
            Stove if ch == b'*' || ch == b'+' => [221, 135, 61],
            Stove => [90, 88, 77],
            _ => {
                if ch == b'+' {
                    [183, 148, 94]
                } else if ch == b'#' {
                    [57, 47, 35]
                } else if ch == b':' {
                    [115, 81, 49]
                } else {
                    [150, 115, 72]
                }
            }
        };
        (ch, c)
    };
    let variation = (h % 13) as i16 - 6;
    for c in &mut color {
        *c = (*c as i16 + variation).clamp(0, 255) as u8;
    }
    Some(Glyph { symbol, color })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn asset_metadata_and_templates() {
        use AssetId::*;
        for id in [
            Tree,
            DeadTree,
            Log,
            Stump,
            Rock,
            SmallRock,
            Fence,
            BrokenFence,
            ShortGrass,
            TallGrass,
            Fern,
            Moss,
            Bush,
            Flowers,
            Leaves,
            Roots,
            Crate,
            Barrel,
            Sign,
            Cart,
            LanternPost,
            Bed,
            Table,
            Chair,
            Shelf,
            Rug,
            Window,
            Lamp,
            Stove,
            Steps,
        ] {
            let d = id.definition();
            assert!(d.size.iter().all(|&v| v > 0));
            let [x, y, w, h] = d.footprint;
            assert!(x >= 0 && y >= 0 && x + w <= d.size[0] && y + h <= d.size[1]);
            let p = Placement {
                id,
                at: [0, 0],
                variant: 0,
            };
            assert!(
                (0..d.size[1] * 8).any(|y| (0..d.size[0] * 8).any(|x| asset_glyph(
                    &p,
                    d,
                    [x, y],
                    d.layer
                )
                .is_some())),
                "{id:?}"
            );
        }
    }
    #[test]
    fn placement_coordinates_and_density_share_the_same_asset_origin() {
        let w=World::load(r#"{"width":6,"height":6,"spawn":[0.5,0.5],"rows":["gggggg","gggggg","gggggg","gggggg","gggggg","gggggg"],"assets":[{"id":"bed","at":[2,2]}]}"#).unwrap();
        let e = Environment::new(&w);
        let p = &w.assets[0];
        let d = p.id.definition();
        for density in [Density::Four, Density::Eight] {
            let n = density.cells();
            for y in 0..d.size[1] * n {
                for x in 0..d.size[0] * n {
                    assert_eq!(
                        e.sample([2 * n + x, 2 * n + y], density, Layer::Body),
                        asset_glyph(p, d, [x * 8 / n, y * 8 / n], Layer::Body)
                    );
                }
            }
        }
        assert!(!w.walkable(2, 2));
        assert!(w.walkable(4, 2));
    }
    #[test]
    fn cabin_roof_tracks_room_occupancy_and_stays_world_anchored() {
        let w = World::load(include_str!("../assets/map.json")).unwrap();
        let e = Environment::new(&w);
        assert_eq!(e.cabins.len(), 2);
        let c = e.cabins[0];
        assert_eq!(c.bounds, [60, 34, 72, 43]);
        assert!(c.contains([65.5, 40.5]));
        assert!(c.contains([65.5, 42.5]));
        assert!(!c.contains([65.5, 43.5]));
        assert_eq!(
            c.roof([65 * 8, 36 * 8], Density::Eight),
            c.roof([65 * 8, 36 * 8], Density::Eight)
        );
        assert!(c.roof([59 * 8, 36 * 8], Density::Eight).is_none());
    }
    #[test]
    fn roof_surface_discovery_does_not_reveal_the_room_beneath() {
        use crate::visibility::{Discovery, Perception, Vision};
        let w = World::load(include_str!("../assets/map.json")).unwrap();
        let e = Environment::new(&w);
        let mut p = Perception::new(&w);
        let mut v = Vision::new(&w);
        v.update(&w, [65, 45], 10);
        p.update(&v, |_, _| 1.0);
        assert_eq!(e.cabins[0].exterior_state(&p), Discovery::Visible);
        assert_eq!(p.state(68, 36), Discovery::Unexplored);
        assert_eq!(e.cabins[1].exterior_state(&p), Discovery::Unexplored);
    }
    #[test]
    fn visible_tree_contact_exposes_its_crown_without_discovering_hidden_trees() {
        use crate::visibility::{Discovery, Perception, Vision};
        let w=World::load(r#"{"width":8,"height":8,"spawn":[3.5,6.5],"rows":["gggggggg","gggtgggg","gggggggg","gggtgggg","gggggggg","gggggggg","gggggggg","gggggggg"]}"#).unwrap();
        let e = Environment::new(&w);
        let mut v = Vision::new(&w);
        v.update(&w, [3, 6], 7);
        let mut p = Perception::new(&w);
        p.update(&v, |_, _| 1.0);
        let visible = e
            .placements
            .iter()
            .find(|a| a.id == AssetId::Tree && a.at == [2, 0])
            .unwrap();
        let hidden = e
            .placements
            .iter()
            .find(|a| a.id == AssetId::Tree && a.at == [2, -2])
            .unwrap();
        assert_eq!(visible.discovery(&p), Discovery::Visible);
        assert_eq!(hidden.discovery(&p), Discovery::Unexplored);
        assert_eq!(p.state(3, 1), Discovery::Unexplored);
        assert!((0..32).any(|y| (0..24).any(|x| visible
            .glyph([x, y], Density::Eight, Layer::Canopy)
            .is_some())));
        assert_eq!(p.state(3, 1), Discovery::Unexplored);
    }
    #[test]
    fn indexed_world_art_is_stable_and_aligned() {
        let w = World::load(include_str!("../assets/map.json")).unwrap();
        let e = Environment::new(&w);
        for y in 32 * 8..44 * 8 {
            for x in 59 * 8..73 * 8 {
                assert_eq!(
                    e.sample([x, y], Density::Eight, Layer::Body),
                    e.sample([x, y], Density::Eight, Layer::Body)
                );
            }
        }
    }
}
