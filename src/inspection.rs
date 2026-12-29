//! Reproducible inspection points in the playable map, also used by connectivity tests.
use crate::world::World;
pub const LOCATIONS: [(&str, [f32; 2]); 5] = [
    ("forest", [44.5, 42.5]),
    ("path", [49.5, 50.5]),
    ("pond", [41.5, 50.5]),
    ("exterior", [65.5, 45.5]),
    ("interior", [65.5, 40.5]),
];
pub fn location(name: &str) -> Option<[f32; 2]> {
    LOCATIONS.iter().find(|(n, _)| *n == name).map(|(_, p)| *p)
}
pub fn connected(world: &World, from: [f32; 2], to: [f32; 2]) -> bool {
    let start = [from[0].floor() as i32, from[1].floor() as i32];
    let goal = [to[0].floor() as i32, to[1].floor() as i32];
    if !world.clear(from[0], from[1], crate::config::PLAYER_RADIUS)
        || !world.clear(to[0], to[1], crate::config::PLAYER_RADIUS)
    {
        return false;
    }
    let mut seen = vec![false; world.width * world.height];
    let mut pending = vec![start];
    while let Some([x, y]) = pending.pop() {
        if !world.walkable(x, y) {
            continue;
        }
        if [x, y] == goal {
            return true;
        }
        let i = y as usize * world.width + x as usize;
        if seen[i] {
            continue;
        }
        seen[i] = true;
        pending.extend([[x - 1, y], [x + 1, y], [x, y - 1], [x, y + 1]]);
    }
    false
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clearing_landmarks_and_both_cabins_remain_accessible() {
        for data in [
            include_str!("../assets/map.json"),
            include_str!("../assets/showcase.json"),
        ] {
            let world = World::load(data).unwrap();
            for (name, p) in LOCATIONS {
                assert!(
                    connected(&world, world.spawn, p),
                    "unreachable {name}: {p:?}"
                );
            }
            assert!(connected(&world, world.spawn, [69.5, 68.5]));
            assert!(connected(&world, world.spawn, [49.5, 4.5]));
            assert!(connected(&world, world.spawn, [48.5, 95.5]));
        }
    }
    #[test]
    fn asset_footprints_are_independent_of_terrain() {
        let world = World::load(include_str!("../assets/map.json")).unwrap();
        for p in &world.assets {
            let [x, y, w, h] = p.id.definition().footprint;
            for yy in p.at[1] + y..p.at[1] + y + h {
                for xx in p.at[0] + x..p.at[0] + x + w {
                    assert!(!world.walkable(xx, yy));
                }
            }
        }
        assert!(world.walkable(65, 42));
        assert!(world.walkable(65, 40));
    }
}
