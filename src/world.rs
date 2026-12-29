use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Terrain {
    Grass,
    Path,
    Water,
    Tree,
    Rock,
    Fence,
    Wall,
    Floor,
}

impl Terrain {
    pub fn walkable(self) -> bool {
        matches!(self, Self::Grass | Self::Path | Self::Floor)
    }
    pub fn blocks_vision(self) -> bool {
        matches!(self, Self::Tree | Self::Wall)
    }
    pub fn speed_factor(self) -> f32 {
        if self == Self::Grass {
            0.9
        } else {
            1.0
        }
    }
    fn from_char(c: char) -> Option<Self> {
        Some(match c {
            'g' => Self::Grass,
            'd' => Self::Path,
            'w' => Self::Water,
            't' => Self::Tree,
            'r' => Self::Rock,
            'f' => Self::Fence,
            '#' => Self::Wall,
            '.' => Self::Floor,
            _ => return None,
        })
    }
}

#[derive(Deserialize)]
struct MapFile {
    width: usize,
    height: usize,
    spawn: [f32; 2],
    rows: Vec<String>,
    #[serde(default)]
    assets: Vec<crate::environment::Placement>,
}
#[derive(Debug)]
pub struct World {
    pub width: usize,
    pub height: usize,
    pub spawn: [f32; 2],
    tiles: Vec<Terrain>,
    pub assets: Vec<crate::environment::Placement>,
    blocked: Vec<bool>,
    opaque: Vec<bool>,
}
impl World {
    pub fn load(data: &str) -> Result<Self, String> {
        let map: MapFile = serde_json::from_str(data).map_err(|e| e.to_string())?;
        if map.width == 0
            || map.height == 0
            || map.width > 4096
            || map.height > 4096
            || map.rows.len() != map.height
        {
            return Err("invalid map dimensions".into());
        }
        let mut tiles = Vec::with_capacity(map.width * map.height);
        for row in &map.rows {
            if row.chars().count() != map.width {
                return Err("map row has incorrect width".into());
            }
            for c in row.chars() {
                tiles.push(Terrain::from_char(c).ok_or_else(|| format!("unknown tile: {c}"))?);
            }
        }
        let mut blocked = vec![false; map.width * map.height];
        let mut opaque = blocked.clone();
        for asset in &map.assets {
            let def = asset.id.definition();
            if asset.at[0] < 0
                || asset.at[1] < 0
                || asset.at[0] + def.size[0] > map.width as i32
                || asset.at[1] + def.size[1] > map.height as i32
            {
                return Err("asset outside map bounds".into());
            }
            let [ox, oy, w, h] = def.footprint;
            for y in asset.at[1] + oy..asset.at[1] + oy + h {
                for x in asset.at[0] + ox..asset.at[0] + ox + w {
                    blocked[y as usize * map.width + x as usize] = true;
                    opaque[y as usize * map.width + x as usize] |= def.occludes;
                }
            }
        }
        let world = Self {
            width: map.width,
            height: map.height,
            spawn: map.spawn,
            tiles,
            assets: map.assets,
            blocked,
            opaque,
        };
        if !world.spawn[0].is_finite()
            || !world.spawn[1].is_finite()
            || !world.clear(world.spawn[0], world.spawn[1], crate::config::PLAYER_RADIUS)
        {
            return Err("invalid or blocked spawn".into());
        }
        Ok(world)
    }
    pub fn tile(&self, x: i32, y: i32) -> Option<Terrain> {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            None
        } else {
            Some(self.tiles[y as usize * self.width + x as usize])
        }
    }
    pub fn blocks_vision(&self, x: i32, y: i32) -> bool {
        self.tile(x, y).is_none_or(Terrain::blocks_vision)
            || self
                .opaque
                .get(y as usize * self.width + x as usize)
                .copied()
                .unwrap_or(true)
    }
    pub fn walkable(&self, x: i32, y: i32) -> bool {
        self.tile(x, y).is_some_and(Terrain::walkable)
            && !self.blocked[y as usize * self.width + x as usize]
    }
    pub fn clear(&self, x: f32, y: f32, radius: f32) -> bool {
        let min_x = (x - radius).floor() as i32;
        let max_x = (x + radius).floor() as i32;
        let min_y = (y - radius).floor() as i32;
        let max_y = (y + radius).floor() as i32;
        (min_y..=max_y).all(|ty| (min_x..=max_x).all(|tx| self.walkable(tx, ty)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn map_validates() {
        assert!(World::load(include_str!("../assets/map.json")).is_ok());
        assert!(World::load(r#"{"width":1,"height":1,"spawn":[0.5,0.5],"rows":["?"]}"#).is_err());
        assert!(World::load(r#"{"width":2,"height":1,"spawn":[0.5,0.5],"rows":["g"]}"#).is_err());
    }
    #[test]
    fn validates_assets_and_applies_declared_occlusion() {
        assert!(World::load(r#"{"width":2,"height":1,"spawn":[0.5,0.5],"rows":["gg"],"assets":[{"id":"cart","at":[1,0]}]}"#).is_err());
        assert!(World::load(r#"{"width":2,"height":1,"spawn":[0.5,0.5],"rows":["gg"],"assets":[{"id":"missing","at":[1,0]}]}"#).is_err());
        let w = World::load(include_str!("../assets/map.json")).unwrap();
        assert!(w.blocks_vision(40, 37));
        assert!(!w.walkable(40, 37));
        assert!(!w.blocks_vision(65, 38));
        assert!(w.blocks_vision(-1, -1));
    }
    #[test]
    fn terrain_properties() {
        assert!(Terrain::Grass.walkable());
        assert!(!Terrain::Water.walkable());
        assert!(Terrain::Tree.blocks_vision());
        assert!(!Terrain::Fence.blocks_vision());
    }
    #[test]
    fn blocked_outside_world() {
        let w = World::load(include_str!("../assets/map.json")).unwrap();
        assert!(!w.clear(-0.1, 1.0, 0.2));
    }
}
