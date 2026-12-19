use crate::{config, world::World};
#[derive(Default, Clone, Copy)]
pub struct Action {
    pub x: f32,
    pub y: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Player {
    pub x: f32,
    pub y: f32,
    pub facing: [f32; 2],
}
pub struct Game {
    pub world: World,
    pub player: Player,
}
impl Game {
    pub fn new(world: World) -> Self {
        let [x, y] = world.spawn;
        Self {
            world,
            player: Player {
                x,
                y,
                facing: [0.0, 1.0],
            },
        }
    }
    pub fn update(&mut self, action: Action, dt: f32) {
        let length = action.x.hypot(action.y);
        if length <= f32::EPSILON || !length.is_finite() {
            return;
        }
        let dx = action.x / length;
        let dy = action.y / length;
        self.player.facing = [dx, dy];
        // Small substeps prevent tunneling through thin barriers during a long frame.
        let dt = dt.clamp(0.0, 0.1);
        let factor = self
            .world
            .tile(self.player.x.floor() as i32, self.player.y.floor() as i32)
            .map_or(1.0, |t| t.speed_factor());
        let distance = config::PLAYER_SPEED * factor * dt;
        let steps = (distance / 0.1).ceil().max(1.0) as usize;
        for _ in 0..steps {
            let nx = self.player.x + dx * distance / steps as f32;
            if self.world.clear(nx, self.player.y, config::PLAYER_RADIUS) {
                self.player.x = nx;
            }
            let ny = self.player.y + dy * distance / steps as f32;
            if self.world.clear(self.player.x, ny, config::PLAYER_RADIUS) {
                self.player.y = ny;
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn game() -> Game {
        Game::new(World::load(r######"{"width":5,"height":5,"spawn":[2.5,2.5],"rows":["#####","#...#","#...#","#...#","#####"]}"######).unwrap())
    }
    #[test]
    fn diagonal_normalized() {
        let mut a = game();
        let mut b = game();
        a.update(Action { x: 1.0, y: 0.0 }, 0.1);
        b.update(Action { x: 1.0, y: 1.0 }, 0.1);
        let da = (a.player.x - 2.5).hypot(a.player.y - 2.5);
        let db = (b.player.x - 2.5).hypot(b.player.y - 2.5);
        assert!((da - db).abs() < 0.0001);
    }
    #[test]
    fn collision_stops_player() {
        let mut g = game();
        for _ in 0..100 {
            g.update(Action { x: 1.0, y: 0.0 }, 0.1);
        }
        assert!(g.player.x <= 4.0 - config::PLAYER_RADIUS);
    }
    #[test]
    fn movement_matches_frame_rates() {
        let mut a = game();
        let mut b = game();
        for _ in 0..4 {
            a.update(Action { x: 1.0, y: 0.0 }, 0.05);
        }
        for _ in 0..20 {
            b.update(Action { x: 1.0, y: 0.0 }, 0.01);
        }
        assert!((a.player.x - b.player.x).abs() < 0.001);
    }
}
