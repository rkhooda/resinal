//! Cached per-observer visibility and exploration, independent of the renderer.
use crate::world::{Terrain, World};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Discovery {
    Unexplored,
    Explored,
    Visible,
}
pub struct Vision {
    width: usize,
    height: usize,
    visible: Vec<bool>,
    explored: Vec<bool>,
    last: Option<(i32, i32, i32)>,
    pub calculations: u64,
}
impl Vision {
    pub fn new(world: &World) -> Self {
        let n = world.width * world.height;
        Self {
            width: world.width,
            height: world.height,
            visible: vec![false; n],
            explored: vec![false; n],
            last: None,
            calculations: 0,
        }
    }
    pub fn update(&mut self, world: &World, origin: [i32; 2], radius: i32) {
        let key = (origin[0], origin[1], radius);
        if self.last == Some(key) {
            return;
        }
        self.last = Some(key);
        self.calculations += 1;
        self.visible.fill(false);
        for y in (origin[1] - radius).max(0)..=(origin[1] + radius).min(self.height as i32 - 1) {
            for x in (origin[0] - radius).max(0)..=(origin[0] + radius).min(self.width as i32 - 1) {
                if (x - origin[0]).pow(2) + (y - origin[1]).pow(2) <= radius * radius
                    && line_visible(world, origin, [x, y])
                {
                    let i = y as usize * self.width + x as usize;
                    self.visible[i] = true;
                    self.explored[i] = true;
                }
            }
        }
    }
    pub fn state(&self, x: i32, y: i32) -> Discovery {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            return Discovery::Unexplored;
        }
        let i = y as usize * self.width + x as usize;
        if self.visible[i] {
            Discovery::Visible
        } else if self.explored[i] {
            Discovery::Explored
        } else {
            Discovery::Unexplored
        }
    }
}
/// Connected floor area for an explicitly placed room light. The map is immutable.
pub struct LitRoom {
    width: usize,
    cells: Vec<bool>,
    floor: Vec<[i32; 2]>,
}
impl LitRoom {
    pub fn new(world: &World, source: [i32; 2]) -> Self {
        let mut room = Self {
            width: world.width,
            cells: vec![false; world.width * world.height],
            floor: Vec::new(),
        };
        let mut pending = vec![source];
        while let Some([x, y]) = pending.pop() {
            if world.tile(x, y) != Some(Terrain::Floor) {
                continue;
            }
            let i = y as usize * room.width + x as usize;
            if room.cells[i] {
                continue;
            }
            room.cells[i] = true;
            room.floor.push([x, y]);
            pending.extend([[x - 1, y], [x + 1, y], [x, y - 1], [x, y + 1]]);
        }
        room
    }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= 0
            && y >= 0
            && (x as usize) < self.width
            && self
                .cells
                .get(y as usize * self.width + x as usize)
                .copied()
                .unwrap_or(false)
    }
}
/// An observer's perception combines geometric sight with independently computed light.
/// Exploration is retained when a cell becomes dark or leaves line of sight.
pub struct Perception {
    width: usize,
    height: usize,
    visible: Vec<bool>,
    explored: Vec<bool>,
}
impl Perception {
    pub fn new(world: &World) -> Self {
        let len = world.width * world.height;
        Self {
            width: world.width,
            height: world.height,
            visible: vec![false; len],
            explored: vec![false; len],
        }
    }
    pub fn update(&mut self, geometry: &Vision, light: impl Fn(i32, i32) -> f32) {
        self.visible.fill(false);
        if let Some((ox, oy, radius)) = geometry.last {
            for y in (oy - radius).max(0)..=(oy + radius).min(self.height as i32 - 1) {
                for x in (ox - radius).max(0)..=(ox + radius).min(self.width as i32 - 1) {
                    let i = y as usize * self.width + x as usize;
                    if geometry.visible[i] && light(x, y) >= 0.025 {
                        self.visible[i] = true;
                        self.explored[i] = true;
                    }
                }
            }
        }
    }
    /// Static illumination can reveal floor in the occupied room without changing outdoor sight.
    pub fn reveal_lit_room(
        &mut self,
        room: &LitRoom,
        observer: [i32; 2],
        source_sight: &Vision,
        light: impl Fn(i32, i32) -> f32,
    ) {
        if !room.contains(observer[0], observer[1]) {
            return;
        }
        for &[x, y] in &room.floor {
            if source_sight.state(x, y) == Discovery::Visible && light(x, y) >= 0.025 {
                let i = y as usize * self.width + x as usize;
                self.visible[i] = true;
                self.explored[i] = true;
            }
        }
    }
    pub fn state(&self, x: i32, y: i32) -> Discovery {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            return Discovery::Unexplored;
        }
        let i = y as usize * self.width + x as usize;
        if self.visible[i] {
            Discovery::Visible
        } else if self.explored[i] {
            Discovery::Explored
        } else {
            Discovery::Unexplored
        }
    }
}
/// Integer supercover line of sight. Diagonal passage between two opaque cells is blocked.
pub fn line_visible(world: &World, from: [i32; 2], to: [i32; 2]) -> bool {
    let (mut x, mut y) = (from[0], from[1]);
    let dx = (to[0] - x).abs();
    let dy = (to[1] - y).abs();
    let sx = (to[0] - x).signum();
    let sy = (to[1] - y).signum();
    let (mut ix, mut iy) = (0, 0);
    let blocked = |x, y| world.blocks_vision(x, y);
    while ix < dx || iy < dy {
        let a = (1 + 2 * ix) * dy;
        let b = (1 + 2 * iy) * dx;
        if a == b {
            if blocked(x + sx, y) && blocked(x, y + sy) {
                return false;
            }
            x += sx;
            y += sy;
            ix += 1;
            iy += 1;
        } else if a < b {
            x += sx;
            ix += 1;
        } else {
            y += sy;
            iy += 1;
        }
        if [x, y] == to {
            return true;
        }
        if blocked(x, y) {
            return false;
        }
    }
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    fn world() -> World {
        World::load(r########"{"width":7,"height":7,"spawn":[1.5,1.5],"rows":["#######","#.....#","#..#..#","#..#..#","#..#..#","#.....#","#######"]}"########).unwrap()
    }
    #[test]
    fn walls_block_and_are_visible() {
        let w = world();
        assert!(line_visible(&w, [1, 3], [3, 3]));
        assert!(!line_visible(&w, [1, 3], [4, 3]));
        assert!(line_visible(&w, [1, 1], [4, 1]));
    }
    #[test]
    fn corners_and_symmetry() {
        let w = world();
        for y in 1..6 {
            for x in 1..6 {
                for yy in 1..6 {
                    for xx in 1..6 {
                        if !w.tile(x, y).unwrap().blocks_vision()
                            && !w.tile(xx, yy).unwrap().blocks_vision()
                        {
                            assert_eq!(
                                line_visible(&w, [x, y], [xx, yy]),
                                line_visible(&w, [xx, yy], [x, y])
                            );
                        }
                    }
                }
            }
        }
        assert!(!line_visible(&w, [2, 2], [4, 4]));
    }
    #[test]
    fn exploration_and_cache_are_per_observer() {
        let w = world();
        let mut a = Vision::new(&w);
        let b = Vision::new(&w);
        a.update(&w, [1, 1], 2);
        assert_eq!(a.state(1, 1), Discovery::Visible);
        assert_eq!(b.state(1, 1), Discovery::Unexplored);
        a.update(&w, [1, 1], 2);
        assert_eq!(a.calculations, 1);
        a.update(&w, [5, 5], 2);
        assert_eq!(a.state(1, 1), Discovery::Explored);
    }
    #[test]
    fn lit_room_stays_visible_and_does_not_reveal_other_rooms() {
        let w = World::load(r##########"{"width":9,"height":5,"spawn":[1.5,1.5],"rows":["#########","#...#...#","#...#...#","#...#...#","#########"]}"##########).unwrap();
        let room = LitRoom::new(&w, [1, 1]);
        let mut source = Vision::new(&w);
        source.update(&w, [1, 1], 10);
        let mut geometry = Vision::new(&w);
        let mut p = Perception::new(&w);
        for observer in [[1, 1], [3, 3], [1, 3]] {
            geometry.update(&w, observer, 1);
            p.update(&geometry, |_, _| 1.0);
            p.reveal_lit_room(&room, observer, &source, |_, _| 1.0);
            assert_eq!(p.state(3, 1), Discovery::Visible);
            assert_eq!(p.state(5, 1), Discovery::Unexplored);
        }
        geometry.update(&w, [5, 1], 1);
        p.update(&geometry, |_, _| 1.0);
        p.reveal_lit_room(&room, [5, 1], &source, |_, _| 1.0);
        assert_eq!(p.state(3, 1), Discovery::Explored);
    }
    #[test]
    fn furnished_cabin_floor_stays_lit_at_every_walkable_observer_position() {
        let w = World::load(include_str!("../assets/map.json")).unwrap();
        let room = LitRoom::new(&w, [65, 38]);
        let lamp = crate::lighting::Light {
            id: 2,
            position: [65.5, 38.5],
            radius: 9.0,
            intensity: 0.85,
            enabled: true,
        };
        let mut source = Vision::new(&w);
        source.update(&w, [65, 38], 9);
        let mut geometry = Vision::new(&w);
        let mut p = Perception::new(&w);
        for y in 35..=42 {
            for x in 61..=70 {
                if !room.contains(x, y) || !w.walkable(x, y) {
                    continue;
                }
                geometry.update(&w, [x, y], 2);
                p.update(&geometry, |_, _| 0.0); // Lantern off: only anchored lamp reveals the room.
                p.reveal_lit_room(&room, [x, y], &source, |x, y| {
                    lamp.strength([x as f32 + 0.5, y as f32 + 0.5])
                });
                for yy in 35..42 {
                    for xx in 61..71 {
                        if w.tile(xx, yy) == Some(Terrain::Floor) {
                            assert_eq!(
                                p.state(xx, yy),
                                Discovery::Visible,
                                "observer {x},{y}; floor {xx},{yy}"
                            );
                        }
                    }
                }
                assert_ne!(p.state(69, 65), Discovery::Visible);
            }
        }
    }
    #[test]
    fn perception_requires_light_and_preserves_memory() {
        let w = world();
        let mut geometry = Vision::new(&w);
        let mut perception = Perception::new(&w);
        geometry.update(&w, [1, 1], 6);
        perception.update(&geometry, |_, _| 0.0);
        assert_eq!(perception.state(1, 1), Discovery::Unexplored);
        perception.update(&geometry, |x, y| if (x, y) == (2, 1) { 0.5 } else { 0.0 });
        assert_eq!(perception.state(2, 1), Discovery::Visible);
        assert_eq!(perception.state(1, 1), Discovery::Unexplored);
        perception.update(&geometry, |_, _| 0.0);
        assert_eq!(perception.state(2, 1), Discovery::Explored);
        perception.update(&geometry, |_, _| 1.0);
        assert_eq!(perception.state(4, 3), Discovery::Unexplored);
        assert_eq!(geometry.calculations, 1);
    }
}
